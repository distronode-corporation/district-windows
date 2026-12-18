# Architecture

District AI for Windows is a WinUI 3 app over a Rust core. The solution
(`DistrictAI.slnx`, x64) has three source projects and three test projects, and
the Cargo workspace has one crate.

## Layers

```
DistrictAI                 WinUI 3 app (net10.0-windows10.0.26100.0, WinExe)
  |  references                          |
  v                                      |  references (App builds CoreHost)
DistrictAI.Presentation    view models   |  (net10.0, OS-neutral)
  |  references                          |
  v                                      v
DistrictAI.Core            C# host over the FFI (net10.0, OS-neutral)
  |  P/Invoke (UniFFI bindings)
  v
crates/district-ffi        Rust cdylib: district_ffi.dll / libdistrict_ffi.so
  |  Cargo git dependencies
  v
district-core-rust         shared Rust core (district-core, -api, -auth, ...)
```

Each layer calls only the layers below it: the app references both Presentation and Core (`App` constructs `CoreHost` and wires it to the view models), and Presentation references Core. Only the top layer is Windows-specific.

## Projects

| Project | Path | What it holds |
| --- | --- | --- |
| `DistrictAI` | `src/DistrictAI/` | `App`, `MainWindow` and its partial files, the pages (`Views/`), and `Platform/`: tray icon, WNS push, clipboard (including copies of secrets), file picker, calls, checkout, crash reporting (Sentry). Packaged as MSIX (`Package.appxmanifest`, plus `Package.GitHub.appxmanifest` for the GitHub flavour). |
| `DistrictAI.Presentation` | `src/DistrictAI.Presentation/` | One view model per page, grouped by area (Calls, Scheduling, Settings, ...). Uses CommunityToolkit.Mvvm. Reaches Windows only through small interfaces the app implements (`ICoreSink`, `IBrowser`, `IStartupTask`) and `TimeProvider`. |
| `DistrictAI.Core` | `src/DistrictAI.Core/` | `CoreHost` (owns the FFI `Core` object and dispatches its updates to the UI thread), crash scrubbing, power transitions, UI faults, and the generated bindings in `Generated/district_ffi.cs`. |
| `district-ffi` | `crates/district-ffi/` | The boundary the C# side calls: one `Core` object, a view of each screen, and the Windows session store (Credential Manager). Built as `cdylib` (for C#) and `lib` (for its own tests). The `scripted` feature is for test builds only. |
| `DistrictAI.Core.Tests` | `tests/DistrictAI.Core.Tests/` | xUnit v3 tests of `DistrictAI.Core` against the real native library. Run on Linux and Windows. |
| `DistrictAI.Presentation.Tests` | `tests/DistrictAI.Presentation.Tests/` | xUnit v3 tests of the view models, with fakes for the core. Run on Linux and Windows. |
| `DistrictAI.UiTests` | `tests/DistrictAI.UiTests/` | FlaUI smoke tests and scene walks against the installed MSIX. Windows only. |

## Generated code

- `src/DistrictAI.Core/Generated/district_ffi.cs`: from `district-ffi` by
  uniffi-bindgen-cs (`scripts/generate-bindings.sh`; CI's `bindings` job fails
  if the committed file differs).
- Strings: `scripts/gen-l10n.py` generates code from the catalogs in
  `crates/*/l10n/*.toml` and `src/*/l10n/*.toml` with the vendored
  `tools/l10n/l10n.py`. The French sign-off record is `i18n/fr-CA/signoff.json`.

## Build-wide settings

`Directory.Build.props` applies to every C# project: warnings as errors,
nullable on, analyzers at `latest-recommended`, `Deterministic`, and
`ContinuousIntegrationBuild` when `CI=true`. `Directory.Packages.props` pins
every package version centrally, and each project restores from its committed
`packages.lock.json` in locked mode.

## External interfaces

Everything the app exchanges with anything outside its own process, and where each is
defined. The service-facing ones come from District AI core for Rust, whose ARCHITECTURE.md
("External interfaces") describes them: the District AI HTTP API at
`https://www.distronode.com`, the live telemetry WebSocket, sign-in through the browser, the
LiveKit call media and the crash reports, which are off until the user allows them. The FFI
between `DistrictAI.Core` and `crates/district-ffi` (UniFFI bindings over a C ABI) is inside
the process, not an external interface.

- **Protocol activation**: the `districtai` protocol (`windows.protocol` in
  `src/DistrictAI/Package.appxmanifest`, and in `Package.GitHub.appxmanifest` for the GitHub
  build), for `districtai://auth` (the browser sign-in's return) and `districtai://handoff`.
- **One process per package and user** (`Program.cs`): a second launch (the protocol link, the Start
  menu, a notification's button) hands its activation to the first through the Windows App
  SDK's `AppInstance` redirection and exits.
- **Notifications**: Windows app notifications, activated through the COM server the
  manifest declares (`windows.toastNotificationActivation`); a notification's arguments carry
  ids only.
- **Push** (the Microsoft Store build): Windows push notifications (WNS), whose channel URI is
  registered with the service so a call can ring and a message notify while the app is
  closed (`Platform/WnsPush.cs`, `crates/district-ffi/src/push.rs`). A push carries its event
  type, ids and, for a cancelled ring, the reason; never a caller or message content.
- **Start at login**: the `DistrictAIStartup` startup task, off until the user turns it on.
- **Credentials and files**: the refresh token in Windows Credential Manager
  (`crates/district-ffi/src/store/windows.rs`), and `district-host`'s settings, device id and
  refresh marker in the package's `LocalState` folder.
- **Devices**: the microphone (`DeviceCapability`), for calls.
- **Checkout** (`Platform/Checkout/CheckoutHost.cs`): the service's checkout and billing
  pages, run by Stripe, in a WebView2 window with a fresh, empty profile of its own that is
  deleted afterwards when nothing holds it any more (a profile still held, or left behind by a
  crash, is tried again when the next checkout opens); any other page opens in the user's
  browser.
- **Files and the clipboard**: the Windows file chooser (`Platform/FilePicker.cs`) for an
  attachment or a logo, reading only the files picked; and the clipboard
  (`Platform/ClipboardService.cs`) when the user copies a link, an id or a secret, a secret
  kept out of the clipboard's history and cloud sync.
- **Crash reports from the .NET side** (`Platform/CrashReporter.cs`): the Sentry .NET SDK,
  for unhandled .NET exceptions, set up only when the core's `district-crash`
  (`crates/district-ffi/src/crash.rs`) accepted the same DSN with the user's consent, so it
  is off until the user allows crash reports.
