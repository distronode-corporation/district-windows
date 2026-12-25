// SPDX-FileCopyrightText: Distronode Corporation
//
// SPDX-License-Identifier: Apache-2.0

//! Windows push (WNS): ringing and messages when the app is closed.
//!
//! The app asks the Windows App SDK for a channel
//! (`PushNotificationManager.CreateChannelAsync`, with the WNS app's service
//! principal as the remote id) and registers its URI with the service beside
//! this desktop's presence: `POST devices/register` with
//! `{token, platform: "windows", kind: "wns"}`
//! ([`Core::register_push_channel`](crate::Core::register_push_channel)), at
//! sign-in and whenever Windows renews the channel. The core's sign-out
//! unregisters every kind this installation holds, the channel's included; its
//! other unregistrations (sleep, quit, "ring on this computer" off) remove the
//! presence alone (`{"kind": "desktop"}`), so a closed app can still be
//! woken. district-core-rust 4.0.0-beta.3 makes that split; a service that
//! does not yet read the `kind` ignores it and removes every kind.
//!
//! The service sends a raw push holding ids only: `{type: "incoming_call",
//! callId, workspaceId}`, `{type: "call_ring_cancelled", callId, workspaceId,
//! reason}` or `{type: "message", messageId, workspaceId}` ([`decode_push`]).
//! Nothing about the caller or the message crosses Microsoft. The core takes
//! the push as the live socket's own event for that id: a call rings (the
//! toast with Answer and Decline, and the ringtone), a ring the service ended
//! stops (the ringtone, the banner's Answer and the toast), a message is read
//! under the app's own bearer and notified. A push that arrives before the
//! session is ready waits for it, for as long as it can still mean something
//! ([`PushMessage::shelf_life`]). Every call's ring waits for itself, a ring's
//! end takes the ring of its own call away, and a message never displaces a
//! call ([`WaitingPushes`]).
//!
//! Until Microsoft maps the package to the WNS app, asking for a channel
//! fails; the app then works exactly as it does without push.

use std::fmt;
use std::time::{Duration, Instant};

use district_api::{ApiClient, ApiError, Endpoint, TokenSource};
use district_core::RING_DEADLINE;
use district_live::{LiveUpdate, WorkspaceUpdate};
use district_model::{
    META_CHANNELS_CAPABILITY, PushRegistrationResponse, TelemetryEnvelope, TelemetryEventType,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use url::Url;

/// The domain every WNS channel URI is on. The service refuses any other, and
/// sends our WNS credential to the URI, so the app never registers one.
const CHANNEL_DOMAIN: &str = "notify.windows.com";

/// How long a message push waits for the session: a notification about a
/// message older than this is noise, and the inbox shows it anyway.
const MESSAGE_SHELF_LIFE: Duration = Duration::from_secs(120);

/// How many pushes about calls wait, and how many ended calls are remembered,
/// at most; the oldest goes first. More than one member is expected to be rung
/// for within [`RING_DEADLINE`].
const CALLS_KEPT: usize = 32;

/// What a push says happened. Ids only.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PushMessage {
    /// A call is ringing for this member.
    IncomingCall {
        /// The call.
        call_id: String,
        /// Its workspace.
        workspace_id: String,
    },
    /// A ring the service started for this member has ended: answered on
    /// some device, timed out, the caller gone or withdrawn. The core stops
    /// it only where it still rings for that call, never a call answered here.
    RingCancelled {
        /// The call.
        call_id: String,
        /// Its workspace.
        workspace_id: String,
        /// Why, as the service wrote it (`answered`, `timeout`, `call_ended`,
        /// `withdrawn`). The core reads a word it does not know, or none, as
        /// `withdrawn`.
        reason: String,
    },
    /// A message arrived.
    Message {
        /// The message.
        message_id: String,
        /// Its workspace.
        workspace_id: String,
    },
}

/// The raw push's body, as the service writes it. Other keys (`category`)
/// are left alone.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawPush {
    #[serde(rename = "type")]
    kind: String,
    workspace_id: Option<String>,
    call_id: Option<String>,
    message_id: Option<String>,
    reason: Option<String>,
}

/// What the raw push `payload` says, or `None` for anything else: not JSON, a
/// type this build does not know, or an id missing or blank.
#[uniffi::export]
pub fn decode_push(payload: &str) -> Option<PushMessage> {
    let raw: RawPush = serde_json::from_str(payload).ok()?;
    let id = |value: Option<String>| value.filter(|value| !value.trim().is_empty());
    let workspace_id = id(raw.workspace_id)?;
    match raw.kind.as_str() {
        "incoming_call" => Some(PushMessage::IncomingCall {
            call_id: id(raw.call_id)?,
            workspace_id,
        }),
        "call_ring_cancelled" => Some(PushMessage::RingCancelled {
            call_id: id(raw.call_id)?,
            workspace_id,
            reason: raw.reason.unwrap_or_default(),
        }),
        "message" => Some(PushMessage::Message {
            message_id: id(raw.message_id)?,
            workspace_id,
        }),
        _ => None,
    }
}

impl PushMessage {
    /// How long the push may wait for the session before it means nothing: a
    /// ring past the service's window would ring for a call already handed
    /// back to the receptionist.
    pub(crate) fn shelf_life(&self) -> Duration {
        match self {
            Self::IncomingCall { .. } | Self::RingCancelled { .. } => RING_DEADLINE,
            Self::Message { .. } => MESSAGE_SHELF_LIFE,
        }
    }

    /// Whether it may be handed to the model before "ring on this computer"
    /// has been read: everything but a ring, which the core would refuse as
    /// if the setting were off.
    pub(crate) fn needs_ring_setting(&self) -> bool {
        matches!(self, Self::IncomingCall { .. })
    }

    /// The call it is about, or `None` for a message.
    fn call_id(&self) -> Option<&str> {
        match self {
            Self::IncomingCall { call_id, .. } | Self::RingCancelled { call_id, .. } => {
                Some(call_id)
            }
            Self::Message { .. } => None,
        }
    }

    /// The push as the live socket's own event, for the member `user_id`: a
    /// `call_ringing` naming them, a `call_ring_cancelled` with its reason, or
    /// a `message_received` for the message.
    /// The core then rings, or reads and notifies, as it does for the socket,
    /// with every check it makes there (the role, "ring on this computer", a
    /// ring already live).
    pub(crate) fn live_update(self, user_id: &str) -> WorkspaceUpdate {
        let (workspace_id, id, event_type, data) = match self {
            Self::IncomingCall {
                call_id,
                workspace_id,
            } => {
                let data = json!({ "callId": call_id, "userIds": [user_id] });
                (workspace_id, call_id, TelemetryEventType::CallRinging, data)
            }
            Self::RingCancelled {
                call_id,
                workspace_id,
                reason,
            } => {
                let data = json!({ "callId": call_id, "reason": reason });
                (
                    workspace_id,
                    call_id,
                    TelemetryEventType::CallRingCancelled,
                    data,
                )
            }
            Self::Message {
                message_id,
                workspace_id,
            } => {
                let data = json!({ "messageId": message_id });
                (
                    workspace_id,
                    message_id,
                    TelemetryEventType::MessageReceived,
                    data,
                )
            }
        };
        WorkspaceUpdate {
            workspace_id: workspace_id.clone(),
            update: LiveUpdate::Event(TelemetryEnvelope {
                workspace_id,
                // For the message events, the message's id.
                call_id: id,
                event_type,
                data,
                timestamp: String::new(),
            }),
        }
    }
}

/// A push waiting for the session, and when it arrived.
type Waiting = (PushMessage, Instant);

/// The pushes waiting for the session: one for each call, in the order they
/// arrived, and one message, so that neither kind displaces the other. The
/// latest message waits; an earlier one is in the inbox anyway.
///
/// The calls that ended are remembered beside them: Windows does not keep
/// pushes in order, so a ring can arrive after its own end, or again.
#[derive(Debug, Default)]
pub(crate) struct WaitingPushes {
    calls: Vec<Waiting>,
    message: Option<Waiting>,
    /// The calls whose ring ended, and when that was heard.
    ended: Vec<(String, Instant)>,
}

impl WaitingPushes {
    /// Keeps `push`, which arrived at `now`, for the session. A ring for a call
    /// that ended within the last [`RING_DEADLINE`] is not kept, and one pushed
    /// again while it waits keeps its place and its time.
    pub(crate) fn add(&mut self, push: PushMessage, now: Instant) {
        let Some(call_id) = push.call_id().map(str::to_owned) else {
            self.message = Some((push, now));
            return;
        };
        if matches!(push, PushMessage::RingCancelled { .. }) {
            self.call_ended(&call_id, now);
        } else if self.has_ended(&call_id, now) || self.ring_waits(&call_id, now) {
            return;
        }
        self.drop_call(&call_id);
        keep(&mut self.calls, push, now);
    }

    /// Reads `update`, which came over the live connection at `now`: a ring's
    /// end, or the call's, ends the ring push waiting for that call as a pushed
    /// end does. The model gets the event itself.
    pub(crate) fn heard_live(&mut self, update: &LiveUpdate, now: Instant) {
        if let LiveUpdate::Event(envelope) = update
            && matches!(
                envelope.event_type,
                TelemetryEventType::CallRingCancelled | TelemetryEventType::CallEnded
            )
        {
            self.call_ended(&envelope.call_id, now);
            self.drop_call(&envelope.call_id);
        }
    }

    /// Remembers that the call's ring ended.
    fn call_ended(&mut self, call_id: &str, now: Instant) {
        self.ended.retain(|(ended, _)| ended != call_id);
        keep(&mut self.ended, call_id.to_owned(), now);
    }

    fn has_ended(&self, call_id: &str, now: Instant) -> bool {
        self.ended.iter().any(|(ended, heard)| {
            ended == call_id && now.saturating_duration_since(*heard) <= RING_DEADLINE
        })
    }

    /// Whether a ring for the call waits and is not past its shelf life.
    fn ring_waits(&self, call_id: &str, now: Instant) -> bool {
        self.calls.iter().any(|(push, arrived)| {
            push.needs_ring_setting()
                && push.call_id() == Some(call_id)
                && now.saturating_duration_since(*arrived) <= push.shelf_life()
        })
    }

    /// Drops what waits about the call.
    fn drop_call(&mut self, call_id: &str) {
        self.calls
            .retain(|(push, _)| push.call_id() != Some(call_id));
    }

    /// Takes out the pushes that `ready` lets through, the calls first, and
    /// drops those past their shelf life at `now`; the rest go on waiting. Of
    /// two rings the core rings the first it is handed and refuses the other,
    /// so they go in the order they arrived, as over the live connection.
    pub(crate) fn take_ready(
        &mut self,
        now: Instant,
        ready: impl Fn(&PushMessage) -> bool,
    ) -> Vec<PushMessage> {
        let mut taken = Vec::new();
        let mut goes = |(push, arrived): &Waiting| {
            let stale = now.saturating_duration_since(*arrived) > push.shelf_life();
            let ready = !stale && ready(push);
            taken.extend(ready.then(|| push.clone()));
            stale || ready
        };
        self.calls.retain(|waiting| !goes(waiting));
        self.message.take_if(|waiting| goes(waiting));
        taken
    }
}

/// Adds `item`, which arrived at `now`, and drops the oldest past
/// [`CALLS_KEPT`].
fn keep<T>(kept: &mut Vec<(T, Instant)>, item: T, now: Instant) {
    kept.push((item, now));
    kept.drain(..kept.len().saturating_sub(CALLS_KEPT));
}

/// Whether `uri` is a WNS channel: https, on `notify.windows.com` or under it.
pub(crate) fn is_channel_uri(uri: &str) -> bool {
    let Ok(url) = Url::parse(uri) else {
        return false;
    };
    url.scheme() == "https"
        && url.host_str().is_some_and(|host| {
            host == CHANNEL_DOMAIN || host.ends_with(&format!(".{CHANNEL_DOMAIN}"))
        })
}

/// The body of `POST devices/register` for the channel. The installation is
/// the bearer's, never the body's.
#[derive(Clone, PartialEq, Eq, Serialize)]
pub(crate) struct WnsRegistration {
    token: String,
    platform: &'static str,
    kind: &'static str,
    /// What this build can open: Messenger and Instagram threads, so the
    /// service pushes those messages to it too. The same as the core's
    /// `meta_channels` ([`META_CHANNELS`](crate::core::META_CHANNELS)) and the
    /// presence's declaration; the service replaces the list at every
    /// registration.
    capabilities: [&'static str; 1],
}

// The channel declares Messenger and Instagram because the app renders them:
// the core's flag and this declaration are one decision.
const _: () = assert!(crate::core::META_CHANNELS);

impl WnsRegistration {
    pub(crate) fn new(channel_uri: String) -> Self {
        Self {
            token: channel_uri,
            platform: "windows",
            kind: "wns",
            capabilities: [META_CHANNELS_CAPABILITY],
        }
    }
}

/// The channel URI addresses this installation, so `Debug` leaves it out.
impl fmt::Debug for WnsRegistration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WnsRegistration")
            .field("token", &"<redacted>")
            .field("platform", &self.platform)
            .field("kind", &self.kind)
            .field("capabilities", &self.capabilities)
            .finish()
    }
}

/// How registering the channel went. The app logs anything but `Registered`
/// and carries on: push is an addition, never a condition.
#[derive(Clone, Debug, PartialEq, Eq, uniffi::Enum)]
pub enum PushRegistration {
    /// The service took it.
    Registered,
    /// Not a WNS channel URI: nothing was sent.
    NotAChannel,
    /// The core is not running, or no one is signed in.
    NotStarted,
    /// The service refused it, or could not be reached.
    Failed {
        /// Why, for the log. Never the channel URI.
        reason: String,
    },
}

/// Registers a channel with the service.
#[async_trait::async_trait]
pub(crate) trait ChannelRegistrar: Send + Sync + 'static {
    async fn register(&self, registration: &WnsRegistration) -> Result<(), ApiError>;
}

#[async_trait::async_trait]
impl<S: TokenSource + Send + Sync + 'static> ChannelRegistrar for ApiClient<S> {
    async fn register(&self, registration: &WnsRegistration) -> Result<(), ApiError> {
        let answer: PushRegistrationResponse = self
            .request(Endpoint::PushRegister)
            .json(registration)
            .send()
            .await?;
        if answer.success {
            Ok(())
        } else {
            Err(ApiError::Unconfirmed {
                endpoint: Endpoint::PushRegister,
            })
        }
    }
}

/// Registers `channel_uri` through `registrar`, after checking it is one.
pub(crate) async fn register_channel(
    registrar: &dyn ChannelRegistrar,
    channel_uri: String,
) -> PushRegistration {
    if !is_channel_uri(&channel_uri) {
        return PushRegistration::NotAChannel;
    }
    match registrar.register(&WnsRegistration::new(channel_uri)).await {
        Ok(()) => PushRegistration::Registered,
        Err(error) => PushRegistration::Failed {
            reason: error.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn a_rings_end_decodes_with_its_reason() {
        assert_eq!(
            decode_push(
                r#"{"type":"call_ring_cancelled","workspaceId":"ws-1","callId":"call-1","reason":"answered"}"#
            ),
            Some(PushMessage::RingCancelled {
                call_id: "call-1".to_owned(),
                workspace_id: "ws-1".to_owned(),
                reason: "answered".to_owned(),
            })
        );
        // No reason is the core's `withdrawn`; it is still a ring's end.
        assert_eq!(
            decode_push(r#"{"type":"call_ring_cancelled","workspaceId":"ws-1","callId":"call-1"}"#),
            Some(PushMessage::RingCancelled {
                call_id: "call-1".to_owned(),
                workspace_id: "ws-1".to_owned(),
                reason: String::new(),
            })
        );
        for payload in [
            r#"{"type":"call_ring_cancelled","workspaceId":"ws-1","reason":"answered"}"#,
            r#"{"type":"call_ring_cancelled","callId":"call-1","reason":"answered"}"#,
            r#"{"type":"call_ring_cancelled","callId":"","workspaceId":"ws-1"}"#,
        ] {
            assert_eq!(decode_push(payload), None, "{payload}");
        }
    }

    #[test]
    fn a_rings_end_is_the_sockets_own_event() {
        let cancelled = PushMessage::RingCancelled {
            call_id: "call-1".to_owned(),
            workspace_id: "ws-1".to_owned(),
            reason: "timeout".to_owned(),
        };
        assert_eq!(cancelled.shelf_life(), RING_DEADLINE);
        assert!(!cancelled.needs_ring_setting());
        let update = cancelled.live_update("user-1");
        assert_eq!(update.workspace_id, "ws-1");
        let envelope = match update.update {
            LiveUpdate::Event(envelope) => envelope,
            _ => panic!("not an event"),
        };
        assert_eq!(envelope.event_type, TelemetryEventType::CallRingCancelled);
        assert_eq!(envelope.call_id, "call-1");
        assert_eq!(envelope.workspace_id, "ws-1");
        assert_eq!(
            envelope.ring_cancel_reason(),
            Some(district_model::RingCancelReason::Timeout)
        );
    }

    /// Every reason the service sends reaches the core as itself, `declined`
    /// (every member rung declined) included, so a ring declined everywhere
    /// is put away with no missed call; one this build does not know is the
    /// core's `Withdrawn`.
    #[test]
    fn a_rings_end_carries_its_reason_declined_included() {
        use district_model::RingCancelReason;

        for (reason, read) in [
            ("answered", RingCancelReason::Answered),
            ("timeout", RingCancelReason::Timeout),
            ("call_ended", RingCancelReason::CallEnded),
            ("declined", RingCancelReason::Declined),
            ("withdrawn", RingCancelReason::Withdrawn),
            ("parked", RingCancelReason::Withdrawn),
        ] {
            let payload = format!(
                r#"{{"type":"call_ring_cancelled","callId":"call-1","workspaceId":"ws-1","reason":"{reason}"}}"#
            );
            let message = decode_push(&payload).expect("a ring's end");
            let envelope = match message.live_update("user-1").update {
                LiveUpdate::Event(envelope) => envelope,
                _ => panic!("not an event"),
            };
            assert_eq!(envelope.ring_cancel_reason(), Some(read), "{reason}");
        }
    }

    fn ring(call_id: &str) -> PushMessage {
        PushMessage::IncomingCall {
            call_id: call_id.to_owned(),
            workspace_id: "ws-1".to_owned(),
        }
    }

    fn end(call_id: &str) -> PushMessage {
        PushMessage::RingCancelled {
            call_id: call_id.to_owned(),
            workspace_id: "ws-1".to_owned(),
            reason: "answered".to_owned(),
        }
    }

    /// The rings handed over at `now`, in order.
    fn rings(waiting: &mut WaitingPushes, now: Instant) -> Vec<PushMessage> {
        let mut taken = waiting.take_ready(now, |_| true);
        taken.retain(PushMessage::needs_ring_setting);
        taken
    }

    /// Each call's ring waits for itself, the first to arrive first; an end
    /// takes away the ring of its own call alone, whichever of the two came
    /// first and whatever else came between them.
    #[test]
    fn a_rings_end_takes_its_own_waiting_ring_away_and_no_other() {
        let now = Instant::now();
        for (pushes, left) in [
            (vec![ring("1"), ring("2")], vec![ring("1"), ring("2")]),
            (vec![ring("1"), ring("2"), end("2")], vec![ring("1")]),
            (vec![ring("1"), ring("2"), end("1")], vec![ring("2")]),
            (
                vec![ring("1"), ring("2"), ring("1")],
                vec![ring("1"), ring("2")],
            ),
            (vec![ring("1"), end("1")], vec![]),
            (vec![end("1"), ring("1")], vec![]),
            (vec![ring("1"), end("1"), ring("1")], vec![]),
            (vec![end("1"), ring("2"), ring("1")], vec![ring("2")]),
        ] {
            let mut waiting = WaitingPushes::default();
            for push in &pushes {
                waiting.add(push.clone(), now);
            }
            assert_eq!(rings(&mut waiting, now), left, "{pushes:?}");
        }
    }

    /// Over the live connection, the end of the ring or of the call takes the
    /// waiting ring away; anything else heard about that call leaves it.
    #[test]
    fn only_an_end_heard_live_takes_the_waiting_ring_away() {
        for (event_type, left) in [
            (TelemetryEventType::CallStarted, vec![ring("1")]),
            (TelemetryEventType::CallRingCancelled, vec![]),
            (TelemetryEventType::CallEnded, vec![]),
        ] {
            let now = Instant::now();
            let mut waiting = WaitingPushes::default();
            waiting.add(ring("1"), now);
            let mut update = end("1").live_update("user-1").update;
            match &mut update {
                LiveUpdate::Event(envelope) => envelope.event_type = event_type,
                _ => panic!("not an event"),
            }
            waiting.heard_live(&update, now);
            assert_eq!(rings(&mut waiting, now), left);
        }
        // The connection's own news names no call.
        for update in [LiveUpdate::Connected, LiveUpdate::Discarded] {
            let now = Instant::now();
            let mut waiting = WaitingPushes::default();
            waiting.add(ring("1"), now);
            waiting.heard_live(&update, now);
            assert_eq!(rings(&mut waiting, now), [ring("1")]);
        }
    }

    /// A ring pushed again while it waits is the same ring, and does not make
    /// the wait longer. Once that wait is over, a ring for the call is new.
    #[test]
    fn a_ring_pushed_again_waits_no_longer() {
        let first = Instant::now();
        let again = first + Duration::from_secs(10);
        let over = first + RING_DEADLINE + Duration::from_secs(1);
        let mut waiting = WaitingPushes::default();
        waiting.add(ring("1"), first);
        waiting.add(ring("1"), again);
        assert_eq!(rings(&mut waiting, over), []);

        waiting.add(ring("1"), first);
        waiting.add(ring("1"), over);
        assert_eq!(rings(&mut waiting, over), [ring("1")]);
    }

    /// An ended call's ring is refused after its end was handed over too, and
    /// no longer once the ring deadline has passed since.
    #[test]
    fn an_ended_call_is_remembered_until_the_ring_deadline() {
        let ended = Instant::now();
        let mut waiting = WaitingPushes::default();
        waiting.add(end("1"), ended);
        assert_eq!(waiting.take_ready(ended, |_| true), [end("1")]);
        let deadline = ended + RING_DEADLINE;
        waiting.add(ring("1"), deadline);
        assert_eq!(rings(&mut waiting, deadline), []);
        let later = deadline + Duration::from_secs(1);
        waiting.add(ring("1"), later);
        assert_eq!(rings(&mut waiting, later), [ring("1")]);
    }

    /// Neither the pushes waiting nor the ended calls grow without end: the
    /// oldest go.
    #[test]
    fn only_so_many_calls_are_kept() {
        let now = Instant::now();
        let mut waiting = WaitingPushes::default();
        for call in 0..CALLS_KEPT + 5 {
            waiting.add(ring(&format!("ringing-{call}")), now);
        }
        assert_eq!(waiting.calls.len(), CALLS_KEPT);
        assert_eq!(rings(&mut waiting, now)[0], ring("ringing-5"));
        for call in 0..CALLS_KEPT + 5 {
            waiting.add(end(&format!("ended-{call}")), now);
        }
        assert_eq!(waiting.ended.len(), CALLS_KEPT);
        assert!(!waiting.has_ended("ended-4", now));
        assert!(waiting.has_ended("ended-5", now));
        // The same end again takes no second place.
        waiting.add(end("ended-5"), now);
        assert_eq!(waiting.ended.len(), CALLS_KEPT);
        assert!(waiting.has_ended("ended-6", now));
    }

    /// A call and a message wait side by side, in whichever order they came,
    /// and each goes when it is ready or drops at the end of its own shelf
    /// life.
    #[test]
    fn a_call_and_a_message_wait_side_by_side() {
        let ring = PushMessage::IncomingCall {
            call_id: "call-1".to_owned(),
            workspace_id: "ws-1".to_owned(),
        };
        let message = |id: &str| PushMessage::Message {
            message_id: id.to_owned(),
            workspace_id: "ws-1".to_owned(),
        };
        let then = Instant::now();
        for pushes in [
            [ring.clone(), message("msg-1")],
            [message("msg-1"), ring.clone()],
        ] {
            let mut waiting = WaitingPushes::default();
            for push in pushes {
                waiting.add(push, then);
            }
            assert_eq!(waiting.take_ready(then, |_| false), []);
            assert_eq!(
                waiting.take_ready(then, |_| true),
                [ring.clone(), message("msg-1")]
            );
            assert_eq!(waiting.take_ready(then, |_| true), []);
        }

        // The message goes while the ring still waits for its setting, and
        // the latest message is the one kept.
        let mut waiting = WaitingPushes::default();
        waiting.add(ring.clone(), then);
        waiting.add(message("msg-1"), then);
        waiting.add(message("msg-2"), then);
        assert_eq!(
            waiting.take_ready(then, |push| !push.needs_ring_setting()),
            [message("msg-2")]
        );
        assert_eq!(
            waiting.take_ready(then, |_| true),
            std::slice::from_ref(&ring)
        );

        // A ring past its window goes, and the message beside it stays.
        waiting.add(ring, then);
        waiting.add(message("msg-3"), then);
        let late = then + RING_DEADLINE + Duration::from_secs(1);
        assert_eq!(waiting.take_ready(late, |_| true), [message("msg-3")]);
    }

    #[test]
    fn a_call_and_a_message_decode_and_nothing_else_does() {
        assert_eq!(
            decode_push(
                r#"{"type":"incoming_call","category":"call","callId":"call-1","workspaceId":"ws-1"}"#
            ),
            Some(PushMessage::IncomingCall {
                call_id: "call-1".to_owned(),
                workspace_id: "ws-1".to_owned(),
            })
        );
        assert_eq!(
            decode_push(r#"{"type":"message","messageId":"msg-1","workspaceId":"ws-1"}"#),
            Some(PushMessage::Message {
                message_id: "msg-1".to_owned(),
                workspace_id: "ws-1".to_owned(),
            })
        );
        for payload in [
            "",
            "not json",
            r#"{"type":"voicemail","workspaceId":"ws-1"}"#,
            r#"{"type":"incoming_call","callId":"call-1"}"#,
            r#"{"type":"incoming_call","callId":" ","workspaceId":"ws-1"}"#,
            r#"{"type":"message","workspaceId":"ws-1"}"#,
        ] {
            assert_eq!(decode_push(payload), None, "{payload}");
        }
    }

    #[test]
    fn a_push_is_the_sockets_own_event() {
        let ring = PushMessage::IncomingCall {
            call_id: "call-1".to_owned(),
            workspace_id: "ws-1".to_owned(),
        };
        assert_eq!(ring.shelf_life(), RING_DEADLINE);
        let update = ring.live_update("user-1");
        assert_eq!(update.workspace_id, "ws-1");
        let envelope = match update.update {
            LiveUpdate::Event(envelope) => envelope,
            _ => panic!("not an event"),
        };
        assert_eq!(envelope.event_type, TelemetryEventType::CallRinging);
        assert_eq!(envelope.call_id, "call-1");
        assert_eq!(envelope.data["userIds"], json!(["user-1"]));

        let message = PushMessage::Message {
            message_id: "msg-1".to_owned(),
            workspace_id: "ws-2".to_owned(),
        };
        assert_eq!(message.shelf_life(), MESSAGE_SHELF_LIFE);
        let envelope = match message.live_update("user-1").update {
            LiveUpdate::Event(envelope) => envelope,
            _ => panic!("not an event"),
        };
        assert_eq!(envelope.event_type, TelemetryEventType::MessageReceived);
        assert_eq!(envelope.call_id, "msg-1");
        assert_eq!(envelope.workspace_id, "ws-2");
    }

    #[test]
    fn only_a_wns_channel_is_a_channel() {
        assert!(is_channel_uri(
            "https://wns2-by3p.notify.windows.com/w/?token=AwYAAAB"
        ));
        assert!(is_channel_uri("https://notify.windows.com/w/"));
        for uri in [
            "http://wns2-by3p.notify.windows.com/w/",
            "https://notify.windows.com.example.com/w/",
            "https://evilnotify.windows.com/w/",
            "https://example.com/w/",
            "not a uri",
        ] {
            assert!(!is_channel_uri(uri), "{uri}");
        }
    }

    #[test]
    fn the_registration_never_shows_its_channel() {
        let registration =
            WnsRegistration::new("https://a.notify.windows.com/w/?token=secret".to_owned());
        assert!(!format!("{registration:?}").contains("secret"));
        assert_eq!(
            serde_json::to_value(&registration).unwrap(),
            json!({
                "token": "https://a.notify.windows.com/w/?token=secret",
                "platform": "windows",
                "kind": "wns",
                "capabilities": ["metaChannels"]
            })
        );
        assert!(format!("{registration:?}").contains("metaChannels"));
    }

    /// Records what it was asked to register and answers `answer`.
    struct Fake {
        sent: Mutex<Vec<WnsRegistration>>,
        refuse: bool,
    }

    #[async_trait::async_trait]
    impl ChannelRegistrar for Fake {
        async fn register(&self, registration: &WnsRegistration) -> Result<(), ApiError> {
            self.sent.lock().unwrap().push(registration.clone());
            if self.refuse {
                Err(ApiError::Unconfirmed {
                    endpoint: Endpoint::PushRegister,
                })
            } else {
                Ok(())
            }
        }
    }

    #[tokio::test]
    async fn a_channel_is_registered_once_checked() {
        let fake = Fake {
            sent: Mutex::new(Vec::new()),
            refuse: false,
        };
        assert_eq!(
            register_channel(&fake, "https://example.com/w/".to_owned()).await,
            PushRegistration::NotAChannel
        );
        assert!(fake.sent.lock().unwrap().is_empty());
        assert_eq!(
            register_channel(&fake, "https://a.notify.windows.com/w/".to_owned()).await,
            PushRegistration::Registered
        );
        assert_eq!(fake.sent.lock().unwrap().len(), 1);

        let refusing = Fake {
            sent: Mutex::new(Vec::new()),
            refuse: true,
        };
        assert!(matches!(
            register_channel(&refusing, "https://a.notify.windows.com/w/".to_owned()).await,
            PushRegistration::Failed { .. }
        ));
    }
}
