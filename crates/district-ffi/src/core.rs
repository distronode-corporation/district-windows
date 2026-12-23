// SPDX-FileCopyrightText: Distronode Corporation
//
// SPDX-License-Identifier: Apache-2.0

//! The [`Core`] object: the model's actor, its snapshot, and the runner built
//! over the core's own adapters.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use district_api::{ApiClient, ApiConfig};
use district_auth::{NativeAuthApi, TokenRefreshCoordinator};
use district_core::{
    CallEngine, Clock, CoreConfig, DesktopPresence, DistrictApi, Effect, EffectRunner, Event,
    LiveHub, LiveStatus, LiveUpdates, Locale, Model, NativeAuth, Notifier, Presence, Restoring,
    RingSurface, SessionState, Settings, TokioClock, UrlOpener,
};
use district_host::{DeviceIdentity, RefreshMarkerFile, SettingsFile};
use district_live::LiveConfig;
use tokio::runtime::Runtime;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::events::UiEvent;

/// Whether District AI for Windows lists and answers Messenger and Instagram
/// threads (app parity 1 and 2): the core's `meta_channels`, and what the
/// presence and the WNS channel declare when they register.
pub(crate) const META_CHANNELS: bool = true;

use crate::guard::{DiscardView, Held};
use crate::host::{HostNotifier, HostOpener, HostRing, NotificationTable, UiHost};
use crate::identity::client_identity;
use crate::link::{LinkKind, link_kind};
use crate::push::{
    ChannelRegistrar, PushMessage, PushRegistration, WaitingPushes, decode_push, register_channel,
};
use crate::screen::{ScreenView, screen_view, session_view};
use crate::shell::{ShellView, shell_for, shell_view};

// Declared here, not in lib.rs: the scenes are this file's backend.
#[cfg(feature = "scripted")]
#[path = "scripted.rs"]
mod scripted;

/// How long the work the model asks for at shutdown (saving the session,
/// unregistering this desktop's presence) may take before the runtime stops
/// anyway. The window is already gone by then, so this is time the user waits
/// for the process to end.
pub const QUIT_BUDGET: Duration = Duration::from_secs(2);

/// How long [`Core::suspend`] waits for the work the model asks for before
/// the machine sleeps (unregistering this desktop's presence, ending a call
/// under way). Windows allows an app about two seconds to handle the
/// notification that the machine is about to sleep, and the app's own
/// handling has to fit inside that too.
pub const SUSPEND_BUDGET: Duration = Duration::from_millis(1500);

/// What the core needs from the app to start.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Record)]
pub struct StartConfig {
    /// Where the app's own files go: the device id, the settings and the
    /// refresh-pending marker. The MSIX package's `LocalState`.
    pub data_dir: String,
    /// The app's version, from its package manifest. It names the app in the
    /// `User-Agent` and on the account screen.
    pub app_version: String,
    /// This computer's name, for the devices list.
    pub device_name: Option<String>,
    /// What keeps this copy's credentials apart from another copy's: the
    /// package family name. Credential Manager is per user, not per package,
    /// so the Store copy and the GitHub copy installed side by side would
    /// otherwise read each other's session.
    pub credential_namespace: String,
    /// The user's languages, most preferred first, as BCP 47 tags: the app's
    /// language override when one is set, then the Windows display languages.
    /// The core writes in the first of them it has
    /// (`district_l10n::Locale::from_tags`): English or Canadian French, and
    /// English when none is either.
    pub languages: Vec<String>,
}

/// Whether a user whose languages are `languages` (as in
/// [`StartConfig::languages`]) gets Canadian French: the rule the core picks
/// its own locale by (`district_l10n::Locale::from_tags`), so the window's own
/// strings follow it and both speak the same language.
#[uniffi::export]
pub fn speaks_french(languages: Vec<String>) -> bool {
    // A scripted scene may name its own language (scripted.rs, LANGUAGE_ARG),
    // which the window follows as the core does.
    #[cfg(feature = "scripted")]
    let languages = scripted::languages(std::env::args()).unwrap_or(languages);
    Locale::from_tags(&languages) == Locale::FrCa
}

/// Why the core could not start.
#[derive(Debug, PartialEq, Eq, thiserror::Error, uniffi::Error)]
pub enum StartError {
    /// [`Core::start`] was called twice.
    #[error("the core has already started")]
    AlreadyStarted,
    /// [`Core::start`] was called after [`Core::shutdown`].
    #[error("the core has shut down")]
    ShutDown,
    /// Something the core runs on could not be set up.
    #[error("{detail}")]
    Setup {
        /// What, for a diagnostic line. Never a credential.
        detail: String,
    },
}

fn setup(what: &str) -> impl FnOnce(String) -> StartError + '_ {
    move |error| StartError::Setup {
        detail: format!("{what}: {error}"),
    }
}

/// The District AI core, as the Windows app holds it: one per process.
///
/// [`start`](Self::start) builds everything and starts the actor;
/// [`send`](Self::send), [`open_link`](Self::open_link),
/// [`suspend`](Self::suspend) and [`resume`](Self::resume) hand it events;
/// [`shell`](Self::shell) and
/// [`screen`](Self::screen) read the latest snapshot; and
/// [`shutdown`](Self::shutdown) gives the model its last word and stops the
/// runtime.
#[derive(uniffi::Object)]
pub struct Core {
    lifecycle: Mutex<Lifecycle>,
    snapshot: Arc<SnapshotCell>,
    /// The notifications shown, for [`activate_notification`](Self::activate_notification).
    notifications: Arc<NotificationTable>,
    /// What registers a WNS channel with the service, once started.
    registrar: Mutex<Option<Arc<dyn ChannelRegistrar>>>,
}

enum Lifecycle {
    Idle,
    Running {
        runtime: Runtime,
        sender: UnboundedSender<Message>,
    },
    Stopped,
}

/// What the actor hears.
pub(crate) enum Message {
    /// An event for the model.
    Event(Box<Event>),
    /// Something the user did: one or more events for the model, delivered in
    /// order before the window is told. Boxed: a form's edit carries the
    /// whole form.
    Ui(Box<UiEvent>),
    /// The machine is about to sleep: tell the model, run what it asks for,
    /// and answer once that has settled or [`SUSPEND_BUDGET`] has passed. The
    /// actor keeps running.
    Suspend(oneshot::Sender<()>),
    /// Run the model's last effects and stop, then answer.
    Shutdown(oneshot::Sender<()>),
    /// A push arrived (crate::push): held until the session can take it.
    Push(PushMessage),
}

impl Message {
    fn event(event: impl Into<Event>) -> Self {
        Self::Event(Box::new(event.into()))
    }
}

/// The latest snapshot, which [`Core::shell`] and [`Core::screen`] read.
pub(crate) struct SnapshotCell(Mutex<Snapshot>);

#[derive(Clone)]
struct Snapshot {
    revision: u64,
    shell: ShellView,
    screen: ScreenView,
}

impl SnapshotCell {
    fn new() -> Self {
        // What the model's own first state looks like, so a window that reads
        // before the actor has run shows "Resuming your session."
        let session = SessionState::Restoring(Restoring {
            problem: None,
            checking: true,
            retry_in: None,
        });
        Self(Mutex::new(Snapshot {
            revision: 0,
            shell: shell_for(
                &session,
                district_call::CALLS_AVAILABLE,
                std::time::SystemTime::now(),
            ),
            screen: session_view(&session, |_| ScreenView::unavailable()),
        }))
    }

    fn lock(&self) -> MutexGuard<'_, Snapshot> {
        // Each field is replaced whole, so a poisoned lock holds a usable value.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Projects `model`, and when anything the window shows changed, bumps the
    /// revision and tells the host. `discard` is the question asked while a
    /// move is held (crate::guard).
    fn publish(&self, model: &Model, discard: Option<DiscardView>, host: &dyn UiHost) {
        let mut shell = shell_view(model);
        shell.discard = discard;
        let screen = screen_view(model);
        let revision = {
            let mut snapshot = self.lock();
            if snapshot.shell == shell && snapshot.screen == screen {
                return;
            }
            snapshot.revision += 1;
            snapshot.shell = shell;
            snapshot.screen = screen;
            snapshot.revision
        };
        // Outside the lock: the host may read the snapshot straight away.
        host.state_changed(revision);
    }
}

/// Runs the model's effects: the core's `EffectRunner`, or a test's fake.
pub(crate) trait Effects: Send + Sync + 'static {
    fn run(&self, effect: Effect) -> impl Future<Output = Option<Event>> + Send;
}

impl<A, U, S, O, C, L, N, P, E, R> Effects for EffectRunner<A, U, S, O, C, L, N, P, E, R>
where
    A: DistrictApi + 'static,
    U: district_core::Auth + 'static,
    S: Settings + 'static,
    O: UrlOpener + 'static,
    C: Clock + 'static,
    L: LiveUpdates + 'static,
    N: Notifier + 'static,
    P: Presence + 'static,
    E: CallEngine + 'static,
    R: RingSurface + 'static,
{
    fn run(&self, effect: Effect) -> impl Future<Output = Option<Event>> + Send {
        EffectRunner::run(self, effect)
    }
}

#[uniffi::export]
impl Core {
    /// A core that has not started. The window can read its snapshot (the
    /// start-up state) before [`start`](Self::start).
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            lifecycle: Mutex::new(Lifecycle::Idle),
            snapshot: Arc::new(SnapshotCell::new()),
            notifications: Arc::new(NotificationTable::default()),
            registrar: Mutex::new(None),
        })
    }

    /// Builds the runtime and every adapter, and starts the model: it drains
    /// the revoke outbox and looks for a stored session.
    pub fn start(&self, config: StartConfig, host: Arc<dyn UiHost>) -> Result<(), StartError> {
        let mut lifecycle = self.lifecycle();
        match *lifecycle {
            Lifecycle::Idle => {}
            Lifecycle::Running { .. } => return Err(StartError::AlreadyStarted),
            Lifecycle::Stopped => return Err(StartError::ShutDown),
        }
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .thread_name("district-core")
            .build()
            .map_err(|error| setup("the runtime could not start")(error.to_string()))?;
        // A scripted build runs the scene its command line names, if any.
        #[cfg(feature = "scripted")]
        if let Some(scene) =
            scripted::scene(std::env::args()).map_err(setup("the scripted scene"))?
        {
            let sender = start_scripted(&runtime, scene, &config, host, &self.snapshot);
            *lifecycle = Lifecycle::Running { runtime, sender };
            return Ok(());
        }
        let sender = match start_real(
            &runtime,
            config,
            host,
            &self.snapshot,
            Arc::clone(&self.notifications),
        ) {
            Ok((sender, registrar)) => {
                *self
                    .registrar
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = Some(registrar);
                sender
            }
            Err(error) => {
                // Not a plain drop, which blocks on the runtime's threads.
                runtime.shutdown_background();
                return Err(error);
            }
        };
        *lifecycle = Lifecycle::Running { runtime, sender };
        Ok(())
    }

    /// Hands the model something the user did: each of its core events, in
    /// order. Ignored before [`start`](Self::start) and after
    /// [`shutdown`](Self::shutdown).
    pub fn send(&self, event: UiEvent) {
        self.deliver(Message::Ui(Box::new(event)));
    }

    /// Hands the model a `districtai:` link Windows activated the app with,
    /// and says what kind it was. A sign-in's answer goes to the sign-in, a
    /// hand-off's to the hand-off (the core checks each against what it is
    /// waiting for); anything else is ignored.
    pub fn open_link(&self, uri: String) -> LinkKind {
        let kind = link_kind(&uri);
        match kind {
            LinkKind::Auth | LinkKind::Handoff => {
                if let Some(event) = Event::from_link(&uri) {
                    self.deliver(Message::event(event));
                }
            }
            LinkKind::Unknown => {}
        }
        kind
    }

    /// A notification the host showed was activated: its toast clicked
    /// (`action_id` `None`), or one of its buttons, named by its
    /// `NotificationActionView::action_id`. The model then opens what the
    /// notification is about, or answers or declines the call it names.
    ///
    /// `open_target` is the toast's `NotificationView::open_target`, as the
    /// toast carried it. It is read only for a click on the body of a toast
    /// this core does not remember (shown before the app last quit, say), so
    /// that the click still opens the thread or call it was about. A button
    /// on such a toast, or a target that does not read back, does nothing
    /// (see `NotificationTable::activate_toast`).
    pub fn activate_notification(
        &self,
        id: String,
        action_id: Option<String>,
        open_target: Option<String>,
    ) {
        if let Some(event) =
            self.notifications
                .activate_toast(&id, action_id.as_deref(), open_target.as_deref())
        {
            self.deliver(Message::event(event));
        }
    }

    /// The machine is about to sleep. Tells the model, which unregisters this
    /// desktop's presence and ends any call or ring, and returns once the work
    /// that asks for has run, or after [`SUSPEND_BUDGET`], whichever is first.
    /// The caller holds the sleep for that long and no longer. Returns at
    /// once before [`start`](Self::start) and after
    /// [`shutdown`](Self::shutdown).
    pub async fn suspend(&self) {
        let (done, settled) = oneshot::channel();
        // Not running, or the actor gone: the message is dropped with `done`,
        // and the wait ends at once.
        self.deliver(Message::Suspend(done));
        settled.await.ok();
    }

    /// Registers the WNS channel `channel_uri` with the service, for the
    /// member signed in (crate::push): at sign-in, and each time Windows
    /// renews the channel. Says how it went, for the app's log; nothing in the
    /// app depends on it. The core's sign-out unregisters it.
    pub async fn register_push_channel(&self, channel_uri: String) -> PushRegistration {
        let registrar = self
            .registrar
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let handle = match &*self.lifecycle() {
            Lifecycle::Running { runtime, .. } => runtime.handle().clone(),
            Lifecycle::Idle | Lifecycle::Stopped => return PushRegistration::NotStarted,
        };
        let Some(registrar) = registrar else {
            return PushRegistration::NotStarted;
        };
        // The client needs the runtime's reactor; the caller's executor is
        // not it.
        handle
            .spawn(async move { register_channel(&*registrar, channel_uri).await })
            .await
            .unwrap_or(PushRegistration::NotStarted)
    }

    /// A raw WNS push arrived, while the app ran or as what launched it.
    /// Returns whether it was one this build reads; a ring or a message is
    /// then handed to the model once the session can take it.
    pub fn push_received(&self, payload: String) -> bool {
        match decode_push(&payload) {
            Some(push) => {
                self.deliver(Message::Push(push));
                true
            }
            None => false,
        }
    }

    /// The machine has woken: the model registers this desktop's presence
    /// again when it should ring. Nothing waits for that. Ignored before
    /// [`start`](Self::start) and after [`shutdown`](Self::shutdown).
    pub fn resume(&self) {
        self.deliver(Message::event(Event::Resumed));
    }

    /// The window's frame, as of [`revision`](Self::revision).
    pub fn shell(&self) -> ShellView {
        self.snapshot.lock().shell.clone()
    }

    /// The screen inside the frame, as of [`revision`](Self::revision).
    pub fn screen(&self) -> ScreenView {
        self.snapshot.lock().screen.clone()
    }

    /// The snapshot's revision: 0 until the model first changes what the
    /// window shows, then one more for each change.
    pub fn revision(&self) -> u64 {
        self.snapshot.lock().revision
    }

    /// Tells the model the app is quitting, gives the work it asks for (saving
    /// the session) up to [`QUIT_BUDGET`], and stops the runtime. Safe to call
    /// more than once, and before [`start`](Self::start).
    pub async fn shutdown(&self) {
        let previous = std::mem::replace(&mut *self.lifecycle(), Lifecycle::Stopped);
        let Lifecycle::Running { runtime, sender } = previous else {
            return;
        };
        let (done, finished) = oneshot::channel();
        // The actor answers after its last effects, or at the budget. Should
        // it have stopped already, the message comes back undelivered, `done`
        // is dropped with it, and the wait ends at once.
        sender.send(Message::Shutdown(done)).ok();
        finished.await.ok();
        // Not `shutdown_timeout`, which blocks: this runs on whatever thread
        // polls the C# task. Anything still running is dropped at its next
        // await.
        runtime.shutdown_background();
    }
}

impl Core {
    fn lifecycle(&self) -> MutexGuard<'_, Lifecycle> {
        // Each arm is replaced whole, so a poisoned lock holds a usable value.
        self.lifecycle
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn deliver(&self, message: Message) {
        if let Lifecycle::Running { sender, .. } = &*self.lifecycle() {
            // A closed channel means the actor has stopped, which only
            // shutdown does; nothing is left to tell.
            sender.send(message).ok();
        }
    }

    /// Starts the actor over `effects` instead of the real runner. For tests.
    #[cfg(test)]
    pub(crate) fn start_with<X: Effects>(
        &self,
        config: CoreConfig,
        effects: X,
        host: Arc<dyn UiHost>,
    ) -> UnboundedSender<Message> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .unwrap();
        let (model, first) = Model::new(config);
        let sender = launch(
            &runtime,
            model,
            first,
            Arc::new(effects),
            host,
            Arc::clone(&self.snapshot),
        );
        *self.lifecycle() = Lifecycle::Running {
            runtime,
            sender: sender.clone(),
        };
        sender
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        // A core dropped without `shutdown` (the process is ending) must not
        // block on its tasks, and must not drop a runtime inside one.
        let lifecycle = std::mem::replace(&mut *self.lifecycle(), Lifecycle::Stopped);
        if let Lifecycle::Running { runtime, .. } = lifecycle {
            runtime.shutdown_background();
        }
    }
}

/// Everything the real app runs on, built inside `runtime`, and the actor
/// started over it.
fn start_real(
    runtime: &Runtime,
    config: StartConfig,
    host: Arc<dyn UiHost>,
    snapshot: &Arc<SnapshotCell>,
    notifications: Arc<NotificationTable>,
) -> Result<(UnboundedSender<Message>, Arc<dyn ChannelRegistrar>), StartError> {
    let data_dir = PathBuf::from(&config.data_dir);
    std::fs::create_dir_all(&data_dir)
        .map_err(|error| setup("the data directory could not be made")(error.to_string()))?;
    let device_id = DeviceIdentity::new(&data_dir)
        .load_or_create()
        .map_err(|error| setup("this installation's id could not be kept")(error.to_string()))?;
    let identity = client_identity(&config.app_version);
    let platform = identity.platform;
    let api_config = ApiConfig::new(identity);
    let settings = SettingsFile::load(&data_dir, platform);
    let config_error =
        |error: district_api::ConfigError| setup("the API client")(error.to_string());

    // The coordinator and the live hub take the runtime they are built in.
    let _entered = runtime.enter();
    let sign_in = NativeAuthApi::new(&api_config).map_err(config_error)?;
    // One coordinator: every client and the sign-in share its refresh lock,
    // which is what keeps a refresh token from being sent twice.
    let coordinator = TokenRefreshCoordinator::new(
        platform_store(&data_dir, &config.credential_namespace),
        sign_in.clone(),
    );
    let client = || ApiClient::new(api_config.clone(), coordinator.clone());
    let api = client().map_err(config_error)?;
    let registrar: Arc<dyn ChannelRegistrar> = Arc::new(client().map_err(config_error)?);
    let presence = DesktopPresence::new(
        Arc::new(client().map_err(config_error)?),
        platform,
        META_CHANNELS,
    );
    // The live updates' credential states its expiry by the service's clock.
    let live_config = LiveConfig {
        clock: Arc::new(coordinator.server_clock()),
        ..LiveConfig::network().map_err(|error| setup("live updates")(error.to_string()))?
    };
    let (live, updates) = LiveHub::new(Arc::new(client().map_err(config_error)?), live_config);
    let auth = NativeAuth::new(
        &api_config,
        sign_in.clone(),
        coordinator.clone(),
        sign_in,
        presence.clone(),
        device_id,
        config.device_name.clone(),
    );
    let (engine, media) = district_call::engine();
    let runner = EffectRunner::new(
        api,
        auth,
        settings,
        HostOpener(Arc::clone(&host)),
        TokioClock,
        live,
        HostNotifier {
            host: Arc::clone(&host),
            table: notifications,
        },
        presence,
        engine,
        HostRing(Arc::clone(&host)),
    );
    let core_config = CoreConfig {
        web_base_url: api_config.base_url.to_string(),
        app_version: config.app_version,
        calls_available: district_call::CALLS_AVAILABLE,
        // District AI for Windows buys in the app: checkout in a view inside
        // the window (district-core's `purchase`, src/billing.rs).
        in_app_purchases: true,
        // District AI for Windows lists and answers Messenger and Instagram
        // threads (app parity 1 and 2), and its presence and WNS registration
        // declare it.
        meta_channels: META_CHANNELS,
        locale: Locale::from_tags(&config.languages),
    };
    let (model, first) = Model::new(core_config);
    let sender = launch(
        runtime,
        model,
        first,
        Arc::new(runner),
        host,
        Arc::clone(snapshot),
    );
    forward(runtime, updates, sender.clone(), Event::Live);
    forward(runtime, media, sender.clone(), Event::Media);
    Ok((sender, registrar))
}

/// A scripted scene (src/scripted.rs): the model over made-up answers, with no
/// network, no credential store and nothing written to the data directory.
#[cfg(feature = "scripted")]
fn start_scripted(
    runtime: &Runtime,
    scene: scripted::Scene,
    config: &StartConfig,
    host: Arc<dyn UiHost>,
    snapshot: &Arc<SnapshotCell>,
) -> UnboundedSender<Message> {
    let languages =
        scripted::languages(std::env::args()).unwrap_or_else(|| config.languages.clone());
    let (model, first) = Model::new(CoreConfig {
        web_base_url: "https://www.distronode.com".to_owned(),
        app_version: config.app_version.clone(),
        calls_available: district_call::CALLS_AVAILABLE,
        in_app_purchases: true,
        meta_channels: META_CHANNELS,
        locale: Locale::from_tags(&languages),
    });
    // The scripted voice room's reports, forwarded as the call engine's are.
    let (media, updates) = unbounded_channel();
    let sender = launch(
        runtime,
        model,
        first,
        Arc::new(scripted::Scripted::new(scene, media)),
        host,
        Arc::clone(snapshot),
    );
    forward(runtime, updates, sender.clone(), Event::Media);
    sender
}

/// The session store: Credential Manager on Windows.
#[cfg(windows)]
fn platform_store(
    data_dir: &Path,
    namespace: &str,
) -> crate::store::CredentialStore<crate::store::WindowsVault> {
    crate::store::CredentialStore::new(
        crate::store::WindowsVault::for_package(namespace),
        RefreshMarkerFile::new(data_dir),
    )
}

/// The session store everywhere else: memory. The Linux build of this crate
/// exists for DistrictAI.Core.Tests, never as an app, so nothing is written
/// to a plain file.
#[cfg(not(windows))]
fn platform_store(
    data_dir: &Path,
    _namespace: &str,
) -> crate::store::CredentialStore<crate::store::MemoryVault> {
    crate::store::CredentialStore::new(
        crate::store::MemoryVault::new(),
        RefreshMarkerFile::new(data_dir),
    )
}

/// Starts the actor that owns `model`, and runs `first`, the model's opening
/// effects. Returns the actor's inbox.
fn launch<X: Effects>(
    runtime: &Runtime,
    model: Model,
    first: Vec<Effect>,
    effects: Arc<X>,
    host: Arc<dyn UiHost>,
    snapshot: Arc<SnapshotCell>,
) -> UnboundedSender<Message> {
    let (sender, inbox) = unbounded_channel();
    let actor = Actor {
        model,
        effects,
        host,
        snapshot,
        sender: sender.clone(),
        held: Held::default(),
        pushed: WaitingPushes::default(),
    };
    runtime.spawn(actor.run(first, inbox));
    sender
}

struct Actor<X> {
    model: Model,
    effects: Arc<X>,
    host: Arc<dyn UiHost>,
    snapshot: Arc<SnapshotCell>,
    sender: UnboundedSender<Message>,
    /// A move away from a settings section with unsaved changes, held while
    /// "Discard your changes?" is asked (crate::guard).
    held: Held,
    /// The pushes waiting for the session.
    pushed: WaitingPushes,
}

impl<X: Effects> Actor<X> {
    fn publish(&self) {
        self.snapshot
            .publish(&self.model, self.held.question(), &*self.host);
    }

    async fn run(mut self, first: Vec<Effect>, mut inbox: UnboundedReceiver<Message>) {
        self.publish();
        self.dispatch(first);
        while let Some(message) = inbox.recv().await {
            match message {
                Message::Event(event) => {
                    if let Event::Live(update) = &*event {
                        self.pushed.heard_live(&update.update, Instant::now());
                    }
                    // An effect's answer never leaves a screen; a
                    // notification's target, arriving here, does, and is held
                    // like the member's own moves.
                    let mut next = Vec::new();
                    for event in self.held.pass(&self.model, vec![*event]) {
                        next.extend(self.model.update(event));
                    }
                    self.publish();
                    self.dispatch(next);
                }
                Message::Ui(action) => {
                    let mut next = Vec::new();
                    let events = match *action {
                        UiEvent::DiscardChanges => self.held.discard(),
                        UiEvent::KeepEditing => {
                            self.held.keep();
                            Vec::new()
                        }
                        action => {
                            let events = action.events_in(&self.model);
                            self.held.pass(&self.model, events)
                        }
                    };
                    for event in events {
                        next.extend(self.model.update(event));
                    }
                    self.publish();
                    self.dispatch(next);
                }
                Message::Suspend(done) => {
                    let next = self.model.update(Event::Suspending);
                    self.publish();
                    // Run as any other effects are, their events fed back, and
                    // watched apart from the actor, which goes on handling
                    // those events (the unregistration's answer among them).
                    let running = self.dispatch(next);
                    tokio::spawn(async move {
                        let all = async {
                            for task in running {
                                task.await.ok();
                            }
                        };
                        tokio::time::timeout(SUSPEND_BUDGET, all).await.ok();
                        // Nobody waiting any more is the sleep gone ahead.
                        done.send(()).ok();
                    });
                }
                Message::Shutdown(done) => {
                    let last = self.model.update(Event::Quitting);
                    self.publish();
                    let running: Vec<_> = last
                        .into_iter()
                        .map(|effect| {
                            let effects = Arc::clone(&self.effects);
                            tokio::spawn(async move { effects.run(effect).await })
                        })
                        .collect();
                    let all = async {
                        for task in running {
                            task.await.ok();
                        }
                    };
                    tokio::time::timeout(QUIT_BUDGET, all).await.ok();
                    done.send(()).ok();
                    return;
                }
                Message::Push(push) => {
                    self.pushed.add(push, Instant::now());
                }
            }
            self.deliver_push(Instant::now());
        }
    }

    /// Hands the model the pushes waiting, once someone is signed in, the live
    /// updates have started and (for a ring) the ring setting is read, each as
    /// the socket's own event; drops one once it is too old to mean anything
    /// at `now` (the actor passes the clock's time; a test passes a later
    /// one).
    fn deliver_push(&mut self, now: Instant) {
        let (user_id, live, ring_setting) = match self.model.session() {
            SessionState::SignedIn(signed_in) => (
                signed_in.identity.user_id.clone(),
                signed_in.live.status != LiveStatus::Off,
                signed_in.presence.ring_here.is_some(),
            ),
            _ => (String::new(), false, false),
        };
        // A ring also waits for "ring on this computer" to have been read:
        // until then the core would refuse it as if the setting were off.
        let ready = self.pushed.take_ready(now, |push| {
            live && (!push.needs_ring_setting() || ring_setting)
        });
        for push in ready {
            let next = self.model.update(Event::Live(push.live_update(&user_id)));
            self.publish();
            self.dispatch(next);
        }
    }

    /// Runs each effect on its own task and feeds its event back, and returns
    /// the tasks, for a caller that waits on them. Effects are independent of
    /// each other; the model's tickets sort out an answer that arrives after
    /// it stopped mattering.
    fn dispatch(&self, effects: Vec<Effect>) -> Vec<JoinHandle<()>> {
        effects
            .into_iter()
            .map(|effect| {
                let runner = Arc::clone(&self.effects);
                let sender = self.sender.clone();
                tokio::spawn(async move {
                    if let Some(event) = runner.run(effect).await {
                        // Closed only once the actor has stopped.
                        sender.send(Message::event(event)).ok();
                    }
                })
            })
            .collect()
    }
}

/// Forwards everything `from` receives to the actor as events, until the
/// actor stops.
fn forward<T: Send + 'static>(
    runtime: &Runtime,
    mut from: UnboundedReceiver<T>,
    to: UnboundedSender<Message>,
    event: fn(T) -> Event,
) {
    runtime.spawn(async move {
        while let Some(item) = from.recv().await {
            if to.send(Message::event(event(item))).is_err() {
                break;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use crate::l10n::{l, s};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Instant;

    use district_api::{ReauthReason, TokenError};
    use district_auth::AccessClaims;
    use district_core::RestoreError;
    use district_live::{LiveUpdate, WorkspaceUpdate};
    use district_model::{TelemetryEnvelope, TelemetryEventType};

    use super::*;
    use crate::host::tests::RecordingHost;
    use crate::screen::SessionScreen;
    use crate::shell::SessionPhase;

    #[test]
    fn the_first_language_the_core_has_decides_french() {
        let tags = |tags: &[&str]| tags.iter().map(|tag| (*tag).to_owned()).collect();
        assert!(speaks_french(tags(&["fr-CA", "en-US"])));
        assert!(speaks_french(tags(&["de-DE", "fr-FR"])));
        assert!(!speaks_french(tags(&["en-US", "fr-CA"])));
        assert!(!speaks_french(tags(&["de-DE"])));
        assert!(!speaks_french(Vec::new()));
    }

    /// Answers the effects of signing in and out the way the real runner
    /// would with no stored session and a browser that opens, and records
    /// every effect it is asked to run.
    #[derive(Default)]
    struct FakeEffects {
        ran: Mutex<Vec<Effect>>,
        /// Whether the start-up check finds a session.
        stored: bool,
        /// The "ring on this computer" setting, as read at sign-in.
        ring_here: bool,
        /// Whether the reading of that setting is left unanswered, for the test
        /// to answer ([`ring_setting_read`]).
        ring_setting_held: bool,
        /// How long unregistering this desktop's presence takes.
        unregister_takes: Duration,
        /// Set once an unregistration has finished.
        unregistered: AtomicBool,
        /// How long saving the session takes, at quitting.
        save_takes: Duration,
        /// Whether the workspace list is answered, with one agency workspace.
        workspace: bool,
        /// Whether an HQ voice credential is issued, and its room joined.
        voice: bool,
        /// How long telling the service an HQ voice session is over takes.
        release_takes: Duration,
    }

    impl Effects for Arc<FakeEffects> {
        fn run(&self, effect: Effect) -> impl Future<Output = Option<Event>> + Send {
            self.ran.lock().unwrap().push(effect.clone());
            async move { self.answer(effect).await }
        }
    }

    impl FakeEffects {
        async fn answer(&self, effect: Effect) -> Option<Event> {
            match effect {
                Effect::RestoreSession { ticket } => Some(Event::SessionRestored {
                    ticket,
                    result: if self.stored {
                        Ok(AccessClaims {
                            user_id: "user-1".to_owned(),
                            device_id: "device-windows-1".to_owned(),
                            expires_at_secs: 4_000_000_000,
                        })
                    } else {
                        Err(RestoreError::Token(TokenError::SignInRequired(
                            ReauthReason::NoSession,
                        )))
                    },
                }),
                Effect::BeginSignIn { ticket } => Some(Event::SignInBrowser {
                    ticket,
                    opened: true,
                }),
                Effect::ReadRingSetting { ticket } => {
                    (!self.ring_setting_held).then_some(Event::RingSettingRead {
                        ticket,
                        ring_here: self.ring_here,
                    })
                }
                Effect::SetPresence { ticket, registered } => {
                    if !registered {
                        tokio::time::sleep(self.unregister_takes).await;
                        self.unregistered.store(true, Ordering::SeqCst);
                    }
                    Some(Event::PresenceSet {
                        ticket,
                        result: Ok(()),
                    })
                }
                Effect::LoadWorkspaces { ticket } if self.workspace => {
                    Some(Event::WorkspacesLoaded {
                        ticket,
                        remembered: None,
                        result: Ok(serde_json::from_value(serde_json::json!({
                            "success": true,
                            "workspaces": [{
                                "id": "ws-1",
                                "name": "Example Dental",
                                "region": "us",
                                "role": "agency",
                                "subscriptionTier": "VoicePro"
                            }],
                            "total": 1,
                            "limit": 100,
                            "offset": 0,
                            "degradedRegions": [],
                            "inactiveCount": 0,
                            "defaultWorkspaceId": "ws-1"
                        }))
                        .expect("a workspace list")),
                    })
                }
                Effect::LoadWorkspaceConfig { ticket, .. } => Some(Event::WorkspaceConfigLoaded {
                    ticket,
                    result: Ok(serde_json::from_value(serde_json::json!({
                        "success": true,
                        "config": {
                            "aiPersona": null,
                            "toolConfig": null,
                            "routingRules": null,
                            "callDirectory": null,
                            "messagingConfig": null,
                            "campaignSettings": null,
                            "creatorCellNumber": null,
                            "plan": null,
                            "subscriptionTier": null,
                            "updatedAt": null
                        }
                    }))
                    .expect("a workspace config")),
                }),
                Effect::SaveSession => {
                    tokio::time::sleep(self.save_takes).await;
                    None
                }
                Effect::ReadPurchaseSetting { ticket } => Some(Event::PurchaseSettingRead {
                    ticket,
                    setting: Some(district_core::PurchaseSetting::SignInEveryTime),
                }),
                Effect::RequestHqVoice { ticket, .. } => self.voice.then(|| Event::HqVoiceIssued {
                    ticket,
                    result: Ok(serde_json::from_value(serde_json::json!({
                        "success": true,
                        "token": "voice-token",
                        "url": "wss://voice.example.com",
                        "roomName": format!("{}ws-1_test", district_model::HQ_ROOM_PREFIX),
                        "processingRegion": "us",
                        "micMode": district_model::HQ_VOICE_MIC_OPEN,
                        "sessionId": "voice-session",
                        "e2ee": { "key": "voice-passphrase" },
                    }))
                    .expect("a voice credential")),
                }),
                Effect::ConnectMedia { session, .. } => {
                    self.voice
                        .then_some(Event::Media(district_core::MediaUpdate {
                            session,
                            event: district_core::MediaEvent::Connected,
                        }))
                }
                Effect::EndHqVoice { .. } | Effect::DiscardHqVoice { .. } => {
                    tokio::time::sleep(self.release_takes).await;
                    None
                }
                _ => None,
            }
        }

        /// How many times the presence was registered.
        fn registrations(&self) -> usize {
            self.ran
                .lock()
                .unwrap()
                .iter()
                .filter(|effect| {
                    matches!(
                        effect,
                        Effect::SetPresence {
                            registered: true,
                            ..
                        }
                    )
                })
                .count()
        }

        fn ran(&self, matches: impl Fn(&Effect) -> bool) -> bool {
            self.ran.lock().unwrap().iter().any(matches)
        }
    }

    fn config() -> CoreConfig {
        CoreConfig {
            web_base_url: "https://www.distronode.com".to_owned(),
            app_version: "0.1.0".to_owned(),
            calls_available: false,
            in_app_purchases: true,
            meta_channels: true,
            locale: district_core::Locale::En,
        }
    }

    /// A build that can take calls: the only kind that registers a presence.
    fn calls_config() -> CoreConfig {
        CoreConfig {
            calls_available: true,
            ..config()
        }
    }

    /// Fails the test if `suspend` waits for anything: nothing is running for
    /// it to wait on.
    async fn suspends_at_once(core: &Core) {
        tokio::time::timeout(Duration::from_millis(250), core.suspend())
            .await
            .expect("suspend returns at once when nothing runs");
    }

    /// Signed in, with "ring on this computer" on, a build with calls, and an
    /// unregistration that takes `unregister_takes`: started, and registered.
    async fn registered(unregister_takes: Duration) -> (Arc<Core>, Arc<FakeEffects>) {
        let core = Core::new();
        let effects = Arc::new(FakeEffects {
            stored: true,
            ring_here: true,
            unregister_takes,
            ..FakeEffects::default()
        });
        core.start_with(
            calls_config(),
            Arc::clone(&effects),
            Arc::new(RecordingHost::default()),
        );
        eventually("registered", || effects.registrations() == 1).await;
        (core, effects)
    }

    /// Waits, for real, until `done` holds; the actor runs on its own runtime.
    /// Waits for `done`, polling every 10 ms, for 30 s at most: a slow
    /// runner (Windows CI) gets there late, never wrongly, and a passing test
    /// leaves at once.
    async fn eventually(what: &str, done: impl Fn() -> bool) {
        for _ in 0..3000 {
            if done() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(done(), "timed out waiting for {what}");
    }

    fn phase(core: &Core) -> SessionPhase {
        core.shell().phase
    }

    /// The sign-in page showing, or `None` while signed in.
    fn session_screen(core: &Core) -> Option<SessionScreen> {
        match core.screen() {
            ScreenView::Session { view } => Some(view),
            _ => None,
        }
    }

    #[tokio::test]
    async fn before_starting_the_window_reads_the_start_up_state() {
        let core = Core::new();
        assert_eq!(core.revision(), 0);
        assert_eq!(phase(&core), SessionPhase::Restoring);
        let view = session_screen(&core).expect("the start-up state is a session screen");
        assert_eq!(view.body, "Resuming your session.");
        assert!(view.busy);
        // Nothing to deliver to, and nothing breaks.
        core.send(UiEvent::SignIn);
        suspends_at_once(&core).await;
        core.resume();
        assert_eq!(
            core.open_link("districtai://auth?code=c".to_owned()),
            LinkKind::Auth
        );
        core.shutdown().await;
        let refused = core.start(
            StartConfig {
                data_dir: String::new(),
                app_version: "0.1.0".to_owned(),
                device_name: None,
                credential_namespace: "DistrictAI.Tests_0".to_owned(),
                languages: vec!["en-US".to_owned()],
            },
            Arc::new(RecordingHost::default()),
        );
        assert_eq!(refused, Err(StartError::ShutDown));
    }

    #[tokio::test]
    async fn the_actor_runs_the_model_and_tells_the_host_each_revision() {
        let core = Core::new();
        let host = Arc::new(RecordingHost::default());
        let effects = Arc::new(FakeEffects::default());
        core.start_with(config(), Arc::clone(&effects), host.clone());

        eventually("signed out", || phase(&core) == SessionPhase::SignedOut).await;
        let view = session_screen(&core).expect("signed out is a session screen");
        assert_eq!(view.title, s::screen_welcome_title(l()));
        assert!(view.sign_in);
        assert!(effects.ran(|effect| matches!(effect, Effect::DrainRevokeOutbox)));
        eventually("the host told", || {
            host.revision.load(Ordering::SeqCst) == core.revision()
        })
        .await;

        core.send(UiEvent::SignIn);
        eventually(
            "waiting for the browser",
            || matches!(core.screen(), ScreenView::Session { view } if view.cancel),
        )
        .await;
        assert_eq!(phase(&core), SessionPhase::SigningIn);

        // The browser's answer goes to the sign-in, and only that link does.
        let answer = "districtai://auth?code=c&state=s".to_owned();
        assert_eq!(core.open_link(answer.clone()), LinkKind::Auth);
        eventually("the exchange", || {
            effects.ran(|effect| match effect {
                Effect::CompleteSignIn { callback, .. } => *callback == answer,
                _ => false,
            })
        })
        .await;
        assert_eq!(
            core.open_link("districtai://handoff?n=1".to_owned()),
            LinkKind::Handoff
        );
        assert_eq!(
            core.open_link("https://example.com".to_owned()),
            LinkKind::Unknown
        );
        // A link the address parser reads past leading space is still the
        // sign-in's kind, but the core takes only one that starts with the
        // scheme, so nothing more is exchanged.
        let exchanges = || {
            effects
                .ran
                .lock()
                .unwrap()
                .iter()
                .filter(|effect| matches!(effect, Effect::CompleteSignIn { .. }))
                .count()
        };
        let before = exchanges();
        assert_eq!(
            core.open_link(" districtai://auth?code=d&state=s".to_owned()),
            LinkKind::Auth
        );
        core.send(UiEvent::Refresh);
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(exchanges(), before);

        // An event that changes nothing on screen is not a new revision.
        let before = core.revision();
        core.resume();
        core.send(UiEvent::Refresh);
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(core.revision(), before);

        // Signed out, the model asks for nothing before the machine sleeps.
        suspends_at_once(&core).await;

        core.shutdown().await;
        core.shutdown().await;
        core.send(UiEvent::SignIn);
        suspends_at_once(&core).await;
        core.resume();
        assert_eq!(core.revision(), before);
    }

    /// Before the machine sleeps, the presence is unregistered, and `suspend`
    /// returns only once that has run. Awake again, it is registered again.
    #[tokio::test]
    async fn suspending_waits_for_the_unregistration_and_resuming_registers_again() {
        let takes = Duration::from_millis(300);
        let (core, effects) = registered(takes).await;

        let started = Instant::now();
        core.suspend().await;
        assert!(effects.unregistered.load(Ordering::SeqCst));
        assert!(started.elapsed() >= takes);
        assert!(started.elapsed() < SUSPEND_BUDGET);

        core.resume();
        eventually("registered again", || effects.registrations() == 2).await;
        core.shutdown().await;
    }

    /// An unregistration that never finishes holds the sleep for
    /// [`SUSPEND_BUDGET`] and no longer.
    #[tokio::test]
    async fn a_suspend_that_hangs_returns_at_the_budget() {
        let (core, effects) = registered(Duration::from_secs(3600)).await;

        let started = Instant::now();
        core.suspend().await;
        let waited = started.elapsed();
        assert!(waited >= SUSPEND_BUDGET, "{waited:?}");
        assert!(
            waited < SUSPEND_BUDGET + Duration::from_secs(1),
            "{waited:?}"
        );
        assert!(!effects.unregistered.load(Ordering::SeqCst));
        assert!(effects.ran(|effect| matches!(
            effect,
            Effect::SetPresence {
                registered: false,
                ..
            }
        )));
        // Asleep, nothing is left to unregister at quitting, so this does not
        // wait on the hung one.
        core.shutdown().await;
    }

    /// Signed in, quitting saves the session (should a refresh have left it
    /// unsaved) before the runtime stops.
    #[tokio::test]
    async fn shutting_down_signed_in_runs_the_last_effects() {
        let core = Core::new();
        let effects = Arc::new(FakeEffects {
            stored: true,
            ..FakeEffects::default()
        });
        core.start_with(
            config(),
            Arc::clone(&effects),
            Arc::new(RecordingHost::default()),
        );
        eventually("signed in", || phase(&core) == SessionPhase::SignedIn).await;
        assert_eq!(session_screen(&core), None);
        core.shutdown().await;
        assert!(effects.ran(|effect| matches!(effect, Effect::SaveSession)));
    }

    /// The work Quitting asks for (saving the session, and from
    /// district-core-rust 2.0.0 a reply still waiting to be saved) gets
    /// [`QUIT_BUDGET`] and no longer: quitting waits for it, and returns at
    /// the budget when it hangs.
    #[tokio::test]
    async fn shutting_down_waits_for_the_last_effects_up_to_the_budget() {
        let core = Core::new();
        let effects = Arc::new(FakeEffects {
            stored: true,
            save_takes: Duration::from_secs(30),
            ..FakeEffects::default()
        });
        core.start_with(
            config(),
            Arc::clone(&effects),
            Arc::new(RecordingHost::default()),
        );
        eventually("signed in", || phase(&core) == SessionPhase::SignedIn).await;
        let started = std::time::Instant::now();
        core.shutdown().await;
        let waited = started.elapsed();
        assert!(effects.ran(|effect| matches!(effect, Effect::SaveSession)));
        assert!(waited >= QUIT_BUDGET, "{waited:?}");
        assert!(waited < QUIT_BUDGET + Duration::from_secs(1), "{waited:?}");
    }

    /// Quitting during an HQ voice session whose room was joined tells the
    /// service it ended (district-core-rust 11.0.0), within [`QUIT_BUDGET`]:
    /// the end is sent with the rest of the last effects, at once, and a
    /// service that never answers holds the quit for the budget and no longer.
    #[tokio::test]
    async fn quitting_during_hq_voice_ends_it_within_the_budget() {
        let core = Core::new();
        let effects = Arc::new(FakeEffects {
            stored: true,
            workspace: true,
            voice: true,
            release_takes: Duration::from_secs(3600),
            ..FakeEffects::default()
        });
        core.start_with(
            calls_config(),
            Arc::clone(&effects),
            Arc::new(RecordingHost::default()),
        );
        eventually("a workspace open", || !core.shell().nav.groups.is_empty()).await;
        core.send(UiEvent::Navigate {
            destination: crate::nav::NavDestination::Hq,
        });
        core.send(UiEvent::Hq {
            action: crate::hq::HqAction::StartVoice,
        });
        core.send(UiEvent::Hq {
            action: crate::hq::HqAction::AcceptVoiceDisclosure,
        });
        eventually("the room joined", || {
            effects.ran(|effect| matches!(effect, Effect::ConnectMedia { .. }))
        })
        .await;
        // The engine's report of the join is the effect's own answer, so it
        // has reached the model once the next message has.
        core.send(UiEvent::Refresh);
        tokio::time::sleep(Duration::from_millis(50)).await;

        let started = std::time::Instant::now();
        core.shutdown().await;
        let waited = started.elapsed();
        assert!(effects.ran(|effect| match effect {
            Effect::EndHqVoice { workspace_id, .. } => workspace_id == "ws-1",
            _ => false,
        }));
        assert!(!effects.ran(|effect| matches!(effect, Effect::DiscardHqVoice { .. })));
        assert!(effects.ran(|effect| matches!(effect, Effect::DisconnectMedia { .. })));
        assert!(waited >= QUIT_BUDGET, "{waited:?}");
        assert!(waited < QUIT_BUDGET + Duration::from_secs(1), "{waited:?}");
    }

    /// Signed in to one agency workspace, on its persona section, read.
    async fn on_persona() -> (Arc<Core>, Arc<FakeEffects>) {
        let core = Core::new();
        let effects = Arc::new(FakeEffects {
            stored: true,
            workspace: true,
            ..FakeEffects::default()
        });
        core.start_with(
            config(),
            Arc::clone(&effects),
            Arc::new(RecordingHost::default()),
        );
        eventually("a workspace open", || !core.shell().nav.groups.is_empty()).await;
        core.send(UiEvent::Settings {
            action: crate::settings::SettingsAction::OpenSection {
                section: crate::settings::SettingsSection::Persona,
            },
        });
        eventually("the persona read", || {
            effects.ran(|effect| matches!(effect, Effect::LoadWorkspaceConfig { .. }))
        })
        .await;
        (core, effects)
    }

    /// Whether the actor's model is on the persona section: its page, under
    /// the hub's highlight.
    fn on_settings_section(core: &Core) -> bool {
        matches!(core.screen(), ScreenView::Persona { .. })
            && core
                .shell()
                .nav
                .groups
                .iter()
                .flat_map(|group| group.entries.iter())
                .any(|entry| entry.selected && entry.destination == crate::NavDestination::Settings)
    }

    /// Whether the persona section's form is read and its name reads `name`.
    fn persona_ready(core: &Core, name: &str) -> bool {
        match core.screen() {
            ScreenView::Persona { view } => {
                (view.status == crate::settings::SectionStatus::Ready) & (view.name == name)
            }
            _ => false,
        }
    }

    /// The actor holds a move away from a section with unsaved changes and
    /// asks; Keep editing drops it, Discard hands it to the core. A move with
    /// nothing unsaved is never held.
    #[tokio::test]
    async fn a_move_away_from_unsaved_changes_is_held_until_answered() {
        let (core, _effects) = on_persona().await;
        assert!(on_settings_section(&core));
        // Nothing changed: Back goes at once, to the hub.
        core.send(UiEvent::Back);
        eventually("the hub", || {
            matches!(core.screen(), ScreenView::WorkspaceSettings { .. })
        })
        .await;
        assert_eq!(core.shell().discard, None);

        // Back to the section, with an edit not saved.
        core.send(UiEvent::Settings {
            action: crate::settings::SettingsAction::OpenSection {
                section: crate::settings::SettingsSection::Persona,
            },
        });
        eventually("the section", || on_settings_section(&core)).await;
        // The section reads the settings row again on opening, and an edit is
        // taken only once that read has landed: wait for the form, or the
        // edit can arrive first and be dropped (it was, on Windows CI).
        eventually("the form read", || persona_ready(&core, "")).await;
        core.deliver(Message::event(Event::Persona(
            district_core::PersonaEvent::EditText {
                field: district_core::PersonaText::Name,
                value: "Grace".to_owned(),
            },
        )));
        eventually("the edit taken", || persona_ready(&core, "Grace")).await;
        for leave in [
            UiEvent::Back,
            UiEvent::Refresh,
            UiEvent::Navigate {
                destination: crate::NavDestination::Overview,
            },
        ] {
            core.send(leave);
            eventually("the question", || core.shell().discard.is_some()).await;
            assert_eq!(core.shell().discard, Some(crate::guard::DiscardView::new()));
            assert!(on_settings_section(&core), "held, not moved");
            core.send(UiEvent::KeepEditing);
            eventually("the question gone", || core.shell().discard.is_none()).await;
            assert!(on_settings_section(&core), "kept");
        }

        // A notification's target arrives as an event, and is held too.
        core.deliver(Message::event(Event::OpenNotification(
            district_core::NotificationTarget::Message {
                workspace_id: "ws-1".to_owned(),
                message_id: "m-1".to_owned(),
            },
        )));
        eventually("the question", || core.shell().discard.is_some()).await;
        assert!(on_settings_section(&core), "held, not moved");
        core.send(UiEvent::KeepEditing);
        eventually("the question gone", || core.shell().discard.is_none()).await;

        core.send(UiEvent::Navigate {
            destination: crate::NavDestination::Overview,
        });
        eventually("the question", || core.shell().discard.is_some()).await;
        core.send(UiEvent::DiscardChanges);
        eventually("the overview", || {
            matches!(core.screen(), ScreenView::Overview { .. })
        })
        .await;
        assert_eq!(core.shell().discard, None);
        // Answering again with nothing held does nothing.
        core.send(UiEvent::DiscardChanges);
        core.send(UiEvent::KeepEditing);
        core.shutdown().await;
    }

    /// A report's three events reach the model, and a dismissal its two; with
    /// no workspace open the core refuses both, so nothing is under way.
    #[tokio::test]
    async fn a_report_and_its_dismissal_reach_the_model() {
        let core = Core::new();
        let host = Arc::new(RecordingHost::default());
        let effects = Arc::new(FakeEffects {
            stored: true,
            ..FakeEffects::default()
        });
        core.start_with(config(), Arc::clone(&effects), host);
        eventually("signed in", || phase(&core) == SessionPhase::SignedIn).await;
        core.send(UiEvent::Report {
            target: crate::views::ReportTarget::Call {
                call_id: "call-1".to_owned(),
            },
            note: String::new(),
        });
        core.send(UiEvent::DismissReport);
        core.send(UiEvent::OpenTab {
            tab: crate::shell::TabView::Account,
        });
        eventually("the account screen", || {
            matches!(core.screen(), ScreenView::Account { .. })
        })
        .await;
        assert_eq!(core.shell().report, None);
        assert!(!effects.ran(|effect| matches!(effect, Effect::CreateSupportRequest { .. })));
        core.shutdown().await;
    }

    /// A ring pushed while the app starts waits for the session, and then
    /// rings as the socket's own `call_ringing` would; a payload this build
    /// does not read is refused.
    #[tokio::test]
    async fn a_pushed_ring_rings_once_the_session_is_ready() {
        let core = Core::new();
        let host = Arc::new(RecordingHost::default());
        let effects = Arc::new(FakeEffects {
            stored: true,
            ring_here: true,
            workspace: true,
            ..FakeEffects::default()
        });
        core.start_with(calls_config(), Arc::clone(&effects), host);
        assert!(!core.push_received("{}".to_owned()));
        assert!(core.push_received(
            r#"{"type":"incoming_call","callId":"call-9","workspaceId":"ws-1"}"#.to_owned()
        ));
        eventually("the pushed call rings", || core.shell().ring.is_some()).await;
        core.shutdown().await;
    }

    /// A message pushed while a ring waits for the session does not take the
    /// ring's place: the call rings, and the message is notified too.
    #[tokio::test]
    async fn a_message_pushed_after_a_ring_does_not_silence_the_call() {
        let core = Core::new();
        let effects = Arc::new(FakeEffects {
            stored: true,
            ring_here: true,
            workspace: true,
            ..FakeEffects::default()
        });
        core.start_with(
            calls_config(),
            Arc::clone(&effects),
            Arc::new(RecordingHost::default()),
        );
        for push in [
            r#"{"type":"incoming_call","callId":"call-9","workspaceId":"ws-1"}"#,
            r#"{"type":"message","messageId":"msg-1","workspaceId":"ws-1"}"#,
        ] {
            assert!(core.push_received(push.to_owned()));
        }
        eventually("the pushed message is notified", || {
            effects.ran(
                |effect| matches!(effect, Effect::Notify(shown) if shown.id == "message:msg-1"),
            )
        })
        .await;
        eventually("the pushed call rings", || {
            core.shell().ring.is_some_and(|ring| ring.sounding)
        })
        .await;
        core.shutdown().await;
    }

    /// Signed in with the live updates started, and "ring on this computer"
    /// still being read, so that a pushed ring waits.
    async fn waiting_for_the_ring_setting() -> (Arc<Core>, Arc<FakeEffects>) {
        let core = Core::new();
        let effects = Arc::new(FakeEffects {
            stored: true,
            ring_setting_held: true,
            workspace: true,
            ..FakeEffects::default()
        });
        core.start_with(
            calls_config(),
            Arc::clone(&effects),
            Arc::new(RecordingHost::default()),
        );
        // A message is notified once the live updates have started.
        message_notified(&core, &effects, "msg-1").await;
        (core, effects)
    }

    /// Pushes the message `id` and waits until it is notified. The actor takes
    /// everything in order, so what was sent before it has been read by then.
    async fn message_notified(core: &Core, effects: &FakeEffects, id: &str) {
        push(core, "message", "messageId", id);
        let shown = format!("message:{id}");
        eventually("the pushed message is notified", || {
            effects.ran(
                |effect| matches!(effect, Effect::Notify(notification) if notification.id == shown),
            )
        })
        .await;
    }

    /// Answers the reading of "ring on this computer": it is on.
    fn ring_setting_read(core: &Core, effects: &FakeEffects) {
        let ticket = last(effects, |effect| match effect {
            Effect::ReadRingSetting { ticket } => Some(*ticket),
            _ => None,
        });
        core.deliver(Message::event(Event::RingSettingRead {
            ticket,
            ring_here: true,
        }));
    }

    /// What `find` finds in the last effect it finds anything in.
    fn last<T>(effects: &FakeEffects, find: impl Fn(&Effect) -> Option<T>) -> T {
        let ran = effects.ran.lock().unwrap();
        ran.iter().rev().find_map(find).expect("the effect ran")
    }

    /// A push of `kind` about `id` in `ws-1`, as WNS brings it.
    fn push(core: &Core, kind: &str, key: &str, id: &str) {
        assert!(core.push_received(format!(
            r#"{{"type":"{kind}","{key}":"{id}","workspaceId":"ws-1"}}"#
        )));
    }

    /// The call that rings, once one does.
    async fn rung(core: &Core) -> String {
        eventually("a call rings", || {
            core.shell().ring.is_some_and(|ring| ring.sounding)
        })
        .await;
        core.shell().ring.unwrap().call_id
    }

    /// Two calls pushed while the app starts both wait. The first to arrive
    /// rings, as over the live connection, and when one of them ends before
    /// that, the other rings.
    #[tokio::test]
    async fn two_waiting_calls_each_keep_their_ring() {
        for (ended, rings) in [
            (None, "call-9"),
            (Some("call-9"), "call-10"),
            (Some("call-10"), "call-9"),
        ] {
            let (core, effects) = waiting_for_the_ring_setting().await;
            for call_id in ["call-9", "call-10"] {
                push(&core, "incoming_call", "callId", call_id);
            }
            for call_id in ended.iter().copied() {
                push(&core, "call_ring_cancelled", "callId", call_id);
            }
            ring_setting_read(&core, &effects);
            assert_eq!(rung(&core).await, rings, "{ended:?}");
            core.shutdown().await;
        }
    }

    /// A ring pushed again after its call's end does not ring, whether it
    /// waited for the session or rang here before.
    #[tokio::test]
    async fn a_ring_pushed_again_after_its_end_does_not_ring() {
        // Another call rings in its place, so once that one does the repeat
        // has been read.
        let (core, effects) = waiting_for_the_ring_setting().await;
        push(&core, "incoming_call", "callId", "call-10");
        push(&core, "incoming_call", "callId", "call-9");
        push(&core, "call_ring_cancelled", "callId", "call-9");
        push(&core, "incoming_call", "callId", "call-9");
        ring_setting_read(&core, &effects);
        assert_eq!(rung(&core).await, "call-10");
        core.shutdown().await;

        let (core, _effects) = ringing().await;
        push(&core, "call_ring_cancelled", "callId", "call-9");
        push(&core, "incoming_call", "callId", "call-9");
        push(&core, "incoming_call", "callId", "call-10");
        eventually("another call rings", || {
            core.shell()
                .ring
                .is_some_and(|ring| (ring.call_id == "call-10") & ring.sounding)
        })
        .await;
        core.shutdown().await;
    }

    /// The end of a ring, or of the call, that comes over the live connection
    /// takes the waiting ring push away, and one pushed again after it.
    #[tokio::test]
    async fn an_end_over_the_live_connection_clears_the_waiting_ring() {
        for event_type in [
            TelemetryEventType::CallRingCancelled,
            TelemetryEventType::CallEnded,
        ] {
            let (core, effects) = waiting_for_the_ring_setting().await;
            push(&core, "incoming_call", "callId", "call-9");
            core.deliver(Message::event(Event::Live(WorkspaceUpdate {
                workspace_id: "ws-1".to_owned(),
                update: LiveUpdate::Event(TelemetryEnvelope {
                    workspace_id: "ws-1".to_owned(),
                    call_id: "call-9".to_owned(),
                    event_type: event_type.clone(),
                    data: serde_json::json!({}),
                    timestamp: String::new(),
                }),
            })));
            push(&core, "incoming_call", "callId", "call-9");
            ring_setting_read(&core, &effects);
            message_notified(&core, &effects, "msg-2").await;
            assert_eq!(core.shell().ring, None, "{event_type:?}");
            core.shutdown().await;
        }
    }

    /// A ring's end pushed (the service's `call_ring_cancelled`, by WNS) stops
    /// the ring it names as the socket's own event would: the ringtone, the
    /// toast and the banner's Answer, which says the call was answered on
    /// another device. The same end again changes nothing.
    #[tokio::test]
    async fn a_pushed_rings_end_stops_the_ring() {
        use district_core::IncomingRing;

        let core = Core::new();
        let host = Arc::new(RecordingHost::default());
        let effects = Arc::new(FakeEffects {
            stored: true,
            ring_here: true,
            workspace: true,
            ..FakeEffects::default()
        });
        core.start_with(calls_config(), Arc::clone(&effects), host);
        assert!(core.push_received(
            r#"{"type":"incoming_call","callId":"call-9","workspaceId":"ws-1"}"#.to_owned()
        ));
        eventually("the pushed call rings", || {
            core.shell().ring.is_some_and(|ring| ring.sounding)
        })
        .await;
        let end = r#"{"type":"call_ring_cancelled","callId":"call-9","workspaceId":"ws-1","reason":"answered"}"#;
        assert!(core.push_received(end.to_owned()));
        eventually("the ring stopped", || {
            core.shell().ring.is_some_and(|ring| !ring.live)
        })
        .await;
        let ring = core.shell().ring.unwrap();
        assert_eq!(ring.caller, IncomingRing::ANSWERED_ELSEWHERE_TITLE);
        assert_eq!(
            ring.detail.as_deref(),
            Some(IncomingRing::ANSWERED_ELSEWHERE)
        );
        assert!(!ring.show_answer);
        assert!(!ring.can_answer);
        assert!(!ring.sounding);
        let stopped = |effect: &Effect| {
            // `|`, not `||`: both sides are read, so neither is a branch of the test.
            matches!(effect, Effect::StopRingtone)
                | (*effect
                    == Effect::WithdrawNotification {
                        id: "call:call-9".to_owned(),
                    })
        };
        eventually("the ringtone stopped and the toast withdrawn", || {
            silenced(&effects)
        })
        .await;
        let before = effects.ran.lock().unwrap().len();

        // The same end again, then another call's ring: the actor takes them
        // in order, so once the second call rings the repeat has been read.
        assert!(core.push_received(end.to_owned()));
        assert!(core.push_received(
            r#"{"type":"incoming_call","callId":"call-10","workspaceId":"ws-1"}"#.to_owned()
        ));
        eventually("the next call rings", || {
            core.shell()
                .ring
                .is_some_and(|ring| (ring.call_id == "call-10") & ring.sounding)
        })
        .await;
        let ran = effects.ran.lock().unwrap()[before..].to_vec();
        assert!(!ran.iter().any(stopped), "{ran:?}");
        core.shutdown().await;
    }

    /// Signed in, with "ring on this computer" on, and the pushed call
    /// `call-9` of `ws-1` ringing here.
    async fn ringing() -> (Arc<Core>, Arc<FakeEffects>) {
        let core = Core::new();
        let effects = Arc::new(FakeEffects {
            stored: true,
            ring_here: true,
            workspace: true,
            ..FakeEffects::default()
        });
        core.start_with(
            calls_config(),
            Arc::clone(&effects),
            Arc::new(RecordingHost::default()),
        );
        assert!(core.push_received(
            r#"{"type":"incoming_call","callId":"call-9","workspaceId":"ws-1"}"#.to_owned()
        ));
        eventually("the pushed call rings", || {
            core.shell().ring.is_some_and(|ring| ring.sounding)
        })
        .await;
        (core, effects)
    }

    /// The service's end of `call-9`'s ring, for `reason`, as WNS pushes it.
    fn rings_end(reason: &str) -> String {
        format!(
            r#"{{"type":"call_ring_cancelled","callId":"call-9","workspaceId":"ws-1","reason":"{reason}"}}"#
        )
    }

    /// How many declines were sent.
    fn declines(effects: &FakeEffects) -> usize {
        effects
            .ran
            .lock()
            .unwrap()
            .iter()
            .filter(|effect| matches!(effect, Effect::DeclineCall { .. }))
            .count()
    }

    /// Whether a missed call was notified.
    fn missed(effect: &Effect) -> bool {
        matches!(
            effect,
            Effect::Notify(notification)
                if notification.title == district_core::Notification::MISSED_TITLE
        )
    }

    /// Whether the ring of `call-9` was silenced: its ringtone stopped and its
    /// toast taken away.
    fn silenced(effects: &FakeEffects) -> bool {
        let ran = effects.ran.lock().unwrap();
        // `&`, not `&&`: both are read, so the test adds no branch of its own.
        ran.iter()
            .any(|effect| matches!(effect, Effect::StopRingtone))
            & ran.iter().any(|effect| {
                *effect
                    == Effect::WithdrawNotification {
                        id: "call:call-9".to_owned(),
                    }
            })
    }

    /// The member's press of Decline is sent to the service once, naming the
    /// call and its workspace, and the ring stops and is put away here. A
    /// second press, on a ring already gone, sends nothing more.
    #[tokio::test]
    async fn a_press_of_decline_tells_the_service_once() {
        let (core, effects) = ringing().await;
        core.send(UiEvent::Decline {
            call_id: "call-9".to_owned(),
        });
        eventually("the decline sent", || {
            effects.ran(|effect| {
                *effect
                    == Effect::DeclineCall {
                        workspace_id: "ws-1".to_owned(),
                        call_id: "call-9".to_owned(),
                    }
            })
        })
        .await;
        assert_eq!(core.shell().ring, None);
        eventually("the ring silenced", || silenced(&effects)).await;

        // The second press, then another call's ring: the actor takes them in
        // order, so once the second call rings the press has been read.
        core.send(UiEvent::Decline {
            call_id: "call-9".to_owned(),
        });
        assert!(core.push_received(
            r#"{"type":"incoming_call","callId":"call-10","workspaceId":"ws-1"}"#.to_owned()
        ));
        eventually("the next call rings", || {
            core.shell()
                .ring
                .is_some_and(|ring| (ring.call_id == "call-10") & ring.sounding)
        })
        .await;
        core.shutdown().await;
        assert_eq!(declines(&effects), 1);
        assert!(!effects.ran(missed));
    }

    /// Only a person's decision is sent. A ring the service ends at its
    /// deadline or withdraws is a missed call here and sends no decline, and
    /// nor does a ring dropped because the computer sleeps or the app quits.
    #[tokio::test]
    async fn a_ring_that_ends_by_itself_sends_no_decline() {
        use district_core::IncomingRing;

        for reason in ["timeout", "withdrawn"] {
            let (core, effects) = ringing().await;
            assert!(core.push_received(rings_end(reason)));
            eventually("the ring missed", || {
                core.shell().ring.is_some_and(|ring| !ring.live)
            })
            .await;
            assert_eq!(
                core.shell().ring.unwrap().detail.as_deref(),
                Some(IncomingRing::MISSED),
                "{reason}"
            );
            eventually("the missed call notified", || effects.ran(missed)).await;
            core.shutdown().await;
            assert_eq!(declines(&effects), 0, "{reason}");
        }

        let (core, effects) = ringing().await;
        core.suspend().await;
        assert_eq!(core.shell().ring, None);
        assert!(silenced(&effects));
        core.shutdown().await;
        assert_eq!(declines(&effects), 0, "a sleep");

        let (core, effects) = ringing().await;
        core.shutdown().await;
        assert!(silenced(&effects));
        assert_eq!(declines(&effects), 0, "a quit");
    }

    /// A ring every member rung declined (the service's `declined`, this
    /// member among them, on another device) is silenced and put away as a
    /// press of Decline here is: no missed call, and nothing sent back.
    #[tokio::test]
    async fn a_ring_declined_everywhere_goes_with_no_missed_call() {
        let (core, effects) = ringing().await;
        assert!(core.push_received(rings_end("declined")));
        eventually("the ring put away", || core.shell().ring.is_none()).await;
        eventually("the ring silenced", || silenced(&effects)).await;
        core.shutdown().await;
        assert!(!effects.ran(missed));
        assert_eq!(declines(&effects), 0);
    }

    /// Manage billing's hand-off, as Windows routes it: the start page the
    /// core opens in the checkout view answers with `districtai://handoff`,
    /// which the view (or protocol activation, from the system browser)
    /// hands to [`Core::open_link`]. The core asks for the billing link bound
    /// to that answer's nonce, at once; a link that does not answer this
    /// hand-off, or protocol activation's form of the right one with a `/`
    /// path, is held to the same check.
    #[tokio::test]
    async fn a_hand_off_answer_reaches_the_core_and_binds_the_link() {
        use district_core::EmbeddedView;

        let core = Core::new();
        let effects = Arc::new(FakeEffects {
            stored: true,
            workspace: true,
            ..FakeEffects::default()
        });
        core.start_with(
            config(),
            Arc::clone(&effects),
            Arc::new(RecordingHost::default()),
        );
        let start = |effect: &Effect| match effect {
            Effect::OpenEmbedded {
                url,
                view: EmbeddedView::NewPrivate,
            } => Some(url.expose().to_owned()),
            _ => None,
        };
        eventually("signed in", || phase(&core) == SessionPhase::SignedIn).await;
        // Manage billing is offered once the workspace list and the purchases
        // setting are read; a press before then does nothing. Each press that
        // is taken opens a fresh start page, so the last one opened is the
        // hand-off waited for.
        let mut opened = false;
        for _ in 0..100 {
            core.send(UiEvent::Billing {
                action: crate::billing::BillingAction::ManageInApp,
            });
            tokio::time::sleep(Duration::from_millis(20)).await;
            if effects.ran(|effect| start(effect).is_some()) {
                opened = true;
                break;
            }
        }
        assert!(opened, "the start page never opened in the checkout view");
        let page = effects
            .ran
            .lock()
            .unwrap()
            .iter()
            .rev()
            .find_map(start)
            .unwrap();
        assert!(page.starts_with("https://www.distronode.com/dashboard/handoff/start?state="));
        let state = page.split_once("state=").unwrap().1.to_owned();
        let minted = || {
            effects
                .ran
                .lock()
                .unwrap()
                .iter()
                .filter_map(|effect| match effect {
                    Effect::RequestBillingHandOff { nonce, .. } => Some(nonce.as_str().to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };

        // Another hand-off's answer is refused, and cancels nothing.
        let nonce = "n".repeat(district_auth::HAND_OFF_NONCE_LEN);
        let stray = format!(
            "districtai://handoff?state={}&nonce={nonce}",
            "s".repeat(32)
        );
        assert_eq!(core.open_link(stray), LinkKind::Handoff);
        // This one's, as protocol activation writes it (System.Uri's
        // AbsoluteUri adds the `/`).
        let answer = format!("districtai://handoff/?state={state}&nonce={nonce}");
        assert_eq!(core.open_link(answer), LinkKind::Handoff);
        eventually("the link is asked for", || !minted().is_empty()).await;
        assert_eq!(minted(), vec![nonce]);
        core.shutdown().await;
    }

    /// A push still waiting once it is older than its shelf life is dropped,
    /// and one inside it is kept waiting for the session.
    #[test]
    fn a_push_past_its_shelf_life_is_dropped() {
        let (sender, _inbox) = unbounded_channel();
        let (model, _) = Model::new(config());
        let mut actor = Actor {
            model,
            effects: Arc::new(Arc::new(FakeEffects::default())),
            host: Arc::new(RecordingHost::default()),
            snapshot: Arc::new(SnapshotCell::new()),
            sender,
            held: Held::default(),
            pushed: WaitingPushes::default(),
        };
        let push = crate::push::decode_push(
            r#"{"type":"incoming_call","callId":"call-9","workspaceId":"ws-1"}"#,
        )
        .expect("a ring");
        let arrived = Instant::now();
        let shelf = push.shelf_life();
        actor.pushed.add(push.clone(), arrived);
        actor.deliver_push(arrived + shelf);
        assert_eq!(
            actor.pushed.take_ready(arrived, |_| true),
            std::slice::from_ref(&push),
            "inside its shelf life, it waits"
        );
        actor.pushed.add(push, arrived);
        actor.deliver_push(arrived + shelf + Duration::from_secs(1));
        assert_eq!(
            actor.pushed.take_ready(arrived, |_| true),
            [],
            "past it, it is dropped"
        );
    }

    /// A channel cannot be registered before the core runs, nor by a core
    /// started without the service's client (as the tests and a scripted
    /// scene start it).
    #[tokio::test]
    async fn a_channel_needs_a_running_core() {
        let core = Core::new();
        assert_eq!(
            core.register_push_channel("https://a.notify.windows.com/w/".to_owned())
                .await,
            PushRegistration::NotStarted
        );
        core.start_with(
            config(),
            Arc::new(FakeEffects::default()),
            Arc::new(RecordingHost::default()),
        );
        assert_eq!(
            core.register_push_channel("https://a.notify.windows.com/w/".to_owned())
                .await,
            PushRegistration::NotStarted
        );
        core.shutdown().await;
    }

    #[tokio::test]
    async fn forwarding_stops_when_the_actor_has() {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(1)
            .enable_all()
            .build()
            .unwrap();
        let (source, from) = unbounded_channel();
        let (to, mut inbox) = unbounded_channel();
        forward(&runtime, from, to, Event::WindowVisible);
        source.send(false).unwrap();
        let first = inbox.recv().await;
        let event = match first {
            Some(Message::Event(event)) => event,
            _ => panic!("not an event"),
        };
        assert_eq!(*event, Event::WindowVisible(false));
        drop(inbox);
        source.send(true).unwrap();
        eventually("the forwarder to stop", || source.is_closed()).await;
        runtime.shutdown_background();
    }

    #[tokio::test]
    async fn a_core_dropped_while_running_stops_without_blocking() {
        let core = Core::new();
        core.start_with(
            config(),
            Arc::new(FakeEffects::default()),
            Arc::new(RecordingHost::default()),
        );
        drop(core);
    }

    /// A toast clicked, or one of its buttons, reaches the model as the event
    /// the core's notification names; one this core never showed does not.
    #[test]
    fn activating_a_notification_sends_its_event() {
        let core = Core::new();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let (sender, mut inbox) = unbounded_channel();
        *core.lifecycle() = Lifecycle::Running { runtime, sender };
        core.notifications
            .shown(&crate::host::tests::ringing("call-1"));

        core.activate_notification("call:call-1".to_owned(), Some("answer".to_owned()), None);
        core.activate_notification("call:unknown".to_owned(), None, None);
        core.activate_notification("call:call-1".to_owned(), None, None);
        // A toast an earlier process showed: its body opens what it carries,
        // its buttons do nothing, and a garbled target does nothing.
        core.activate_notification(
            "call:call-0".to_owned(),
            Some("answer".to_owned()),
            Some("1|incoming-call|ws-1|call-0".to_owned()),
        );
        core.activate_notification(
            "message:m-0".to_owned(),
            None,
            Some("1|nonsense".to_owned()),
        );
        core.activate_notification(
            "message:m-0".to_owned(),
            None,
            Some("1|message|ws-2|m-0".to_owned()),
        );
        let mut events = Vec::new();
        while let Ok(Message::Event(event)) = inbox.try_recv() {
            events.push(*event);
        }
        assert_eq!(
            events,
            [
                Event::Ring(district_core::RingEvent::Answer {
                    call_id: "call-1".to_owned(),
                }),
                Event::OpenNotification(district_core::NotificationTarget::IncomingCall {
                    workspace_id: "ws-1".to_owned(),
                    call_id: "call-1".to_owned(),
                }),
                Event::OpenNotification(district_core::NotificationTarget::Message {
                    workspace_id: "ws-2".to_owned(),
                    message_id: "m-0".to_owned(),
                }),
            ]
        );
    }

    /// The real runner, offline: with nothing in the store, the start-up check
    /// signs out without a request, so this runs anywhere.
    #[tokio::test]
    async fn the_real_core_starts_signs_out_and_shuts_down() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("LocalState");
        let core = Core::new();
        let host = Arc::new(RecordingHost::default());
        let config = StartConfig {
            data_dir: data.to_string_lossy().into_owned(),
            app_version: "0.1.0".to_owned(),
            device_name: Some("Test PC".to_owned()),
            credential_namespace: "DistrictAI.Tests_0".to_owned(),
            languages: vec!["en-US".to_owned()],
        };
        core.start(config.clone(), host.clone()).unwrap();
        assert_eq!(
            core.start(config, host.clone()),
            Err(StartError::AlreadyStarted)
        );
        eventually("signed out", || phase(&core) == SessionPhase::SignedOut).await;
        assert!(data.join(district_host::DEVICE_ID_FILE).is_file());
        // Signed out, the service is not asked: there is no bearer to ask with.
        assert!(matches!(
            core.register_push_channel("https://a.notify.windows.com/w/".to_owned())
                .await,
            PushRegistration::Failed { .. }
        ));
        core.shutdown().await;
    }

    #[tokio::test]
    async fn a_data_directory_that_cannot_be_made_is_a_setup_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a-file");
        std::fs::write(&file, "").unwrap();
        let error = Core::new()
            .start(
                StartConfig {
                    data_dir: file.join("below").to_string_lossy().into_owned(),
                    app_version: "0.1.0".to_owned(),
                    device_name: None,
                    credential_namespace: "DistrictAI.Tests_0".to_owned(),
                    languages: vec!["en-US".to_owned()],
                },
                Arc::new(RecordingHost::default()),
            )
            .unwrap_err();
        let detail = match &error {
            StartError::Setup { detail } => detail,
            _ => panic!("{error:?}"),
        };
        assert!(detail.starts_with("the data directory"), "{error:?}");
    }
}
