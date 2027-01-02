# Contributing

Thanks for looking. 1.0.0 is released (see the README's
[Releases](README.md#releases)), and this file grows as each part lands.

New here? Issues labelled [good first issue](https://github.com/distronode-corporation/district-windows/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22) are small, well scoped and need no access beyond this repository.

## Layout

```
crates/district-ffi/          Rust: the boundary the C# app calls (state per screen, events in)
src/DistrictAI.Core/          C#: the generated bindings and the host that feeds the UI thread
src/DistrictAI.Presentation/  C#: the view models, OS-neutral, one folder per area
src/DistrictAI/               C#: the WinUI 3 app (pages, platform services) and its MSIX package
tests/                        C# tests; the core's own tests live with the core
scripts/                      Repository checks
```

`DistrictAI.Presentation` holds what each page shows and what its buttons send, in the
namespace `DistrictAI.ViewModels`: it copies the core's view records into bindable
properties and forwards the user's actions to the core as events. It references
`DistrictAI.Core` and CommunityToolkit.Mvvm and nothing from WinUI or the Windows App SDK,
so it builds and tests on Linux. What only Windows has reaches it through a small seam the
app fills: `ICoreSink` (the core, `CoreHost`), `IBrowser`, `IStartupTask` (start at
sign-in, `StartupRegistration`), `ICrashAnswerStore` and `ICrashReporter` (crash reports,
below) and `TimeProvider` (the call bar's clock). Anything that is
only XAML (an alignment, a brush) stays in the page. `tests/DistrictAI.Presentation.Tests`
tests the view models against the core's generated records directly, with no native
library.

The core itself (the model, the API client, sign-in, live updates and the call engine) is
not in this repository. It is
[district-core-rust](https://github.com/distronode-corporation/district-core-rust), shared
with District AI for Linux, and this repository pins it by tag. A change to what the app
decides belongs there.

## Building

The app builds on Windows only, because the XAML compiler runs only on Windows. CI builds
every pull request on GitHub's Windows runners. The OS-neutral parts (the Rust boundary,
`DistrictAI.Core` and `DistrictAI.Presentation`) also build and test on Linux and macOS.

You need Rust (stable; the floor is `rust-version` in `Cargo.toml`) and the .NET SDK that
`global.json` names.

```
cargo test -p district-ffi                        # the boundary, its snapshot tests included
cargo build -p district-ffi                       # the native library DistrictAI.Core loads
dotnet test tests/DistrictAI.Core.Tests           # the C# library against it
dotnet test tests/DistrictAI.Presentation.Tests   # the view models (no native library)
```

On Windows, the app itself (x64):

```
set AWS_LC_SYS_PREBUILT_NASM=1
cargo build -p district-ffi --release
dotnet build src/DistrictAI -c Release -p:Platform=x64 -p:DistrictFfiProfile=release
```

### Building with calls

On Windows, `district-ffi` links the LiveKit call engine (district-call's `livekit`
feature), and with it libwebrtc: this project's own audio-only build, without the H.264
and H.265 codecs or FFmpeg. `scripts/fetch-libwebrtc.ps1` downloads the release it pins,
checks its SHA-256 and unpacks it; point `LK_CUSTOM_WEBRTC` at the directory it prints
before building, or the SDK downloads LiveKit's own prebuilt, which carries those codecs.

```
$env:LK_CUSTOM_WEBRTC = ./scripts/fetch-libwebrtc.ps1 $env:LOCALAPPDATA\district-libwebrtc
```

libwebrtc is built with the static C runtime, so `.cargo/config.toml` builds Rust with
`+crt-static` on Windows. The library itself is built by
`.github/workflows/libwebrtc-windows.yml` (`scripts/build-libwebrtc.ps1`), by hand, and
published as a release with a build provenance attestation; moving the pin is a pull
request that changes `scripts/fetch-libwebrtc.ps1`.

### Bindings

`src/DistrictAI.Core/Generated/district_ffi.cs` is written by
[uniffi-bindgen-cs](https://github.com/NordSecurity/uniffi-bindgen-cs) from the library's
own metadata, and committed. After changing anything `district-ffi` exports, run
`scripts/generate-bindings.sh` and commit the result; CI regenerates it and fails on any
difference. The generator's version and UniFFI's are pinned to each other exactly.

### Projections

What C# reads (`ShellView`, `ScreenView`) is written in `crates/district-ffi`, matching the
core's enums with no catch-all arm, so a core change that adds a state fails the build here.
`crates/district-ffi/tests/snapshots/` pins the JSON of each; after a deliberate change,
`UPDATE_SNAPSHOTS=1 cargo test -p district-ffi --test projections` writes them again.

### Flavours

The app builds in two flavours from the same sources, as two separate packages:

- **Store** (the default): `src/DistrictAI/Package.appxmanifest`, with the identity Partner
  Center reserved. The Store package and the sideload test build are this flavour.
- **GitHub**: `src/DistrictAI/Package.GitHub.appxmanifest`, built with
  `-p:DistrictFlavour=GitHub`, under its own identity (`Distronode.DistrictAI.GitHub`) and
  its own notification activator class. Its publisher is meant for SignPath Foundation's
  certificate and is provisional until that certificate is issued. Releases carry it
  unsigned, for the code-signing application only.

`scripts/check-flavours.py` keeps the two manifests the same app under two identities: they
must differ in the identity name, the publisher and the activator's COM class, may differ in
the display name, and must agree on everything else, the version included. CI runs it, and
its self-test, on every push and pull request; `windows-app` also builds and packages the
GitHub flavour, unsigned, so a flavour that breaks fails the pull request.

```
python3 scripts/check-flavours.py --self-test
python3 scripts/check-flavours.py
```

A change to `Package.appxmanifest` goes into `Package.GitHub.appxmanifest` in the same pull
request.

### Packages

Every NuGet version is in `Directory.Packages.props`, and each project has a
`packages.lock.json` that restore refuses to change. After changing a version, run
`dotnet restore -p:RestoreLockedMode=false` and commit the lock files with it.

### UI smoke tests

`tests/DistrictAI.UiTests` drives the installed app through UI Automation, with
[FlaUI](https://github.com/FlaUI/FlaUI): it starts the package by its application user
model ID and checks that it reaches the sign-in page, that a `districtai://` link opened
while it runs goes to the one instance, that closing the window hides it to the tray, and
that the tray menu's Quit ends it. Nothing signs in or reaches the service. The project
builds on any OS, but only Windows runs it; elsewhere `dotnet test` passes over it.

CI's `windows-app` job runs it on every push and pull request, against the test MSIX it
has just built, through `scripts/run-ui-tests.ps1`: the script trusts the package's
throwaway certificate for the run, installs the package and its framework dependencies,
runs the tests and always removes the package again. To run them on Windows, download the
`district-ai-test-msix` artifact of a CI run (or package the app yourself, as the job
does), then, in PowerShell 7 as administrator:

```
./scripts/run-ui-tests.ps1 -Packages <the unpacked artifact>
```

It refuses to run while the Store copy of District AI is installed, since both have the
same identity. With a package already installed by hand, `dotnet test
tests/DistrictAI.UiTests` runs the tests against it directly; they skip when it is not
installed.

### Scripted scenes and the area walk

`district-ffi` has a `scripted` feature (`crates/district-ffi/src/scripted.rs`): started
with `--district-scripted-scene=signed-in` on its command line, a build with it runs the
core against the core's own contract fixtures instead of the service, signed in to one
workspace ("Example Dental"), with no network and nothing stored. It exists so that
every page can be rendered and photographed without an account. Without the argument, a
scripted build runs as any other.

The feature never ships. `scripts/check-scripted.py` looks for its marker in a
`district_ffi.dll` or in the packages that hold one; CI runs it on the DLL and the test
MSIX it builds, and `release.yml` on every DLL and package a release carries.

CI's `windows-app` job also builds the DLL with the feature into a separate scripted test
MSIX, never uploaded, and runs the area walk against it (`SceneWalkTests`): every entry
the navigation pane offers is opened, and each page must show its heading, finish loading
and show no failure; a page a button opens (the blocked callers, from Contacts) is
walked too. Each page's client area is saved at 1920x1080 in the
`district-ai-screenshots` artifact, with the whole window once (`00-window.png`).
District HQ by voice is walked too (`SceneWalkTests.Voice.cs`), in English and, with
`--district-scripted-language=fr-CA` beside the scene, in Canadian French: the scene
answers the session with a made-up room (no audio) whose agent listens, speaks and
proposes two changes, and `--district-scripted-scene=signed-in-voice-ends` (a Canadian
workspace) has the agent leave so a call can be placed beside the cards. Each voice
state is saved at 1920x1080 and at 500x700 (`92-hq-voice-statement-fr-500x700.png` and
so on), and in the narrow window every card's Confirm and Cancel must be reachable.
`--district-scripted-scene=signed-in-late-workspaces` loads the workspaces only once the
two-step verification screen has been opened, so `SceneWalkTests.Navigation.cs` can hold
the pane's first entries while the Workspace group joins them. The scenes' own Rust tests (`cargo test -p district-ffi --features scripted
--lib scripted`) check the same thing against the projections first, and that each
fixture still decodes. When an area is built, its effects need answers in `scripted.rs`
if the core sends ones it does not answer yet, and its page's heading a line in
`SceneWalkTests`.

To build and walk it on Windows:

```
cargo build -p district-ffi --release --features scripted
dotnet build src/DistrictAI -c Release -p:Platform=x64 -p:DistrictFfiProfile=release `
  -p:GenerateAppxPackageOnBuild=true -p:AppxPackageDir=<out>\ ...   # signed as CI signs it
./scripts/run-ui-tests.ps1 -Packages <out> -Scripted -Screenshots <folder>
```

### Live walk

`LiveWalkTests` walks the real app, signed in, against a QA workspace on the production
service. It runs only on a throwaway Windows Server VM that the maintainers' harness
makes and deletes, and it skips everywhere else (it needs `DISTRICTAI_UI_LIVE=1`). CI
publishes the UI tests as a self-contained exe (the `district-ai-ui-tests` artifact) and
checks that the live tests skip. It also signs the GitHub flavour with a second throwaway
certificate (`district-ai-github-test-msix`) for the two-copies check. The harness:

- starts `DistrictAI.UiTests.exe -class DistrictAI.UiTests.LiveWalkTests`;
- passes the walk's folder in `DISTRICTAI_LIVE_DIR` and its deadline in
  `DISTRICTAI_LIVE_DEADLINE`;
- writes the QA names to `live-config.json`, so none of them are in this repository;
- answers sign-in through files: the walk writes a request with its PKCE challenge, and
  the harness writes back the `districtai://auth` answer. The walk never sees a password
  and never opens a browser.

Each check is recorded under its checklist id in `live-results.json` as PASS, FAIL,
NOT_AUTOMATED or PROBE. Screenshots go to `screenshots/`. Links are redacted from every
log and detail. A denylist in `Walk.Press` refuses to press anything that sends, buys,
confirms or places a call, unless that one press gives its reason.

## Public hygiene

This repository is public, and `scripts/check-public-hygiene.py` keeps it that way. CI runs
it on every push and pull request; run it yourself before you commit:

```
python3 scripts/check-public-hygiene.py --self-test
python3 scripts/check-public-hygiene.py
```

It refuses em and en dashes (use commas, periods or parentheses), phone numbers other than
the fictional +1 NPA 555-0100 to 555-0199, host names under our domains other than the
public website, and email addresses other than the project's contacts and example.com.

## Store copy

District AI is listed in the Microsoft Store. From 2.0 a person may create an account from
the welcome screen (in the browser) and buy a plan through District AI's own checkout, so
`scripts/check-store-copy.py` keeps that wording to the screens that offer it. It refuses
"buy" and "free trial" everywhere, and "sign up", "create an account", "subscribe" and
"price" (with their other forms) everywhere except the billing, checkout, phone numbers and
welcome screens (`ALLOWED_SCREENS`). It reads the app's XAML text, its C# strings, any
`.resw`, `district-ffi`'s Rust strings (comments are not read) and every string value in
`crates/district-ffi/tests/snapshots/*.json`, the text the core projects for each screen
state. A snapshot value belongs to the screen it is projected for; a source file belongs to
a screen only when `SCREEN_SOURCES` lists it (the screen's own Rust module, view folder and
view model). CI runs it on every push and pull request:

```
python3 scripts/check-store-copy.py --self-test
python3 scripts/check-store-copy.py
```

A string that is genuinely fine goes in its `ALLOW` list by exact `path:line`, with the
reason. The Store listing's purchase disclosure is in `docs/store-listing.md`.

## Crash reports

Crash reports are off until the user says yes. Both sides of the app follow one answer:

- **The Rust side** is the core's `district-crash`: nothing is set up, no panic handler is
  installed and nothing is sent unless it is handed both a DSN and the user's consent (its
  SECURITY.md, "Crash reports", says what a report holds). `crates/district-ffi/src/crash.rs`
  exports it to C# as `DistrictFfi.CrashReportsApply`, `CrashReportsEnabled` and
  `CrashReportsFlush`; the crate reads no DSN of its own. Until the app moves to core 14.1.0
  or later, the crate is the copy in `crates/district-crash`: the core's own at the tag this
  app is pinned to, with the one change its `Cargo.toml` names.
  `scripts/check-district-crash.py` compares the two in CI.
- **The .NET side** is the Sentry .NET SDK (`Sentry` in `Directory.Packages.props`, the app's
  project only), set up by `src/DistrictAI/Platform/CrashReporter.cs` only when the Rust
  side accepted the same DSN with consent, and closed as soon as the answer is no. It
  reports unhandled exceptions with no personal data, no breadcrumbs, no sessions, no list
  of assemblies and nothing written to disk, and every report passes through
  `CrashScrub` (`src/DistrictAI.Core`), which applies the core's rules: the user's name in
  a home directory path is replaced, and the machine's name, the user and any request are
  removed. `tests/DistrictAI.Core.Tests/CrashScrubTests.cs` holds it to the core's cases.

The rest is the app's:

- The DSN is the build's: DistrictAI.csproj stamps `WINDOWS_SENTRY_DSN` and
  `DISTRICT_AI_BUILD` from the build's environment on the assembly. release.yml sets the
  DSN, from the repository secret of that name, only for a `v` tag, and refuses a tag
  without it; a build from source, a fork's build and every other CI run have none, and so
  never send a report, never ask and show no switch. Never commit a DSN.
- The answer is the package's local setting `CrashReports` (`granted` or `denied`). No value
  is no answer: the first time the window shows, the app asks once, with "Don't send" as
  the close button, the default and what closing the question answers, so a user upgrading
  from a version that never asked is asked once as well. The account page has the switch,
  "Send crash reports". `CrashReports` in `DistrictAI.Presentation` holds this logic, and
  its tests are `tests/DistrictAI.Presentation.Tests/CrashReportsTests.cs`.
- At start the stored answer is handed to both sides before anything else (`Denied` while
  there is none), and every change hands the new one at once.
- Reports name the release `com.distronode.DistrictAI@<version>+<build>`: the version is the
  package's (`major.minor.build`, what the account page and the service see), and the build
  is the first twelve characters of the commit (`local` without it).
- Debug files: release.yml builds `district_ffi.dll` with line tables (its PDB stays out of
  the package) and the app's assemblies with embedded portable PDBs (`DebugType=embedded`,
  so the package carries no PDB files and the packaging step needs no `mspdbcmf.exe`). The
  `build` job checks every packaged assembly keeps its CodeView and embedded PDB entries
  and that each package's `district_ffi.dll` is the one the PDB was written for, and keeps
  the eleven files as the `debug-files-windows` artifact. The `sentry` job, after the
  release is public, uploads them to Sentry (organisation `distronode-corporation-eu`,
  project `district-windows`, at `https://de.sentry.io`) with a pinned, checksummed
  `sentry-cli` (`.github/actions/install-sentry-cli`), then creates that release with its
  commits and finalizes it. It needs `SENTRY_AUTH_TOKEN`, a secret of the `release`
  environment. `WINDOWS_SENTRY_DSN` is a repository secret, because the build job runs in
  no environment.

## Releasing

A release is a signed `vX.Y.Z` tag on a commit already on `main`, made by
`.github/workflows/tag.yml`, and `.github/workflows/release.yml` does the rest. `main`
accepts only pull requests whose checks pass, so tag when CI on `main`'s head is green.
Before tagging:

- `Version` in `src/DistrictAI/Package.appxmanifest` (and so in
  `Package.GitHub.appxmanifest`, which `check-flavours.py` holds to it) is `X.Y.Z.0`;
- `CHANGELOG.md` has a `## [X.Y.Z]` section, which becomes the release notes;
- `i18n/fr-CA/signoff.json` records every string catalog's SHA-256 (below).

Then run the tag workflow from main:

```
gh workflow run tag.yml --ref main -f version=X.Y.Z -f summary="the release in a few words" \
  -f commit=<the full 40-character commit you reviewed>
```

`commit` is the commit you reviewed, typed in full, not looked up at run time (for the
release pull request's merge commit, `gh pr view <n> --json mergeCommit`). It must still
be main's head: the workflow refuses before signing anything if main has moved, reads main
again just before pushing and pushes nothing if it moved during the run, and tags
exactly that commit.

It checks the three points above, creates the annotated tag on that commit, signs it with
gitsign (keyless, under the workflow's own GitHub OIDC identity), verifies the signature,
pushes the tag and starts `release.yml` on it. Do not push a `v` tag by hand: release tags
can never be moved or deleted outside admin bypass, and release.yml's guard refuses any
tag tag.yml did not sign (README.md, "Verifying a download", has the check). Its `publish`
job then waits for the maintainer's approval of the pending deployment in the release
environment. To re-run a release, re-run its run, or `gh workflow run release.yml --ref
vX.Y.Z`. The Microsoft Store submission is still its own step, `store.yml`, once the
release is public.

release.yml's first job refuses the tag when tag.yml did not sign it, when the tagged
commit is not on `main` (CI never tested it), when a catalog is not the signed-off one, when the manifest's `Version` does
not match the tag, or when `CHANGELOG.md` has no section for it. It then builds, with no caches, the Store package (an unsigned
`.msixupload`; the Store signs what it ships), a sideload test MSIX signed with a throwaway
certificate, and the GitHub flavour as an unsigned MSIX, checks each package's identity,
version and ReadyToRun code, and runs the Windows App Certification Kit on the test MSIX.
The next job checks the files are exactly the names a release carries and writes
`SHA256SUMS`. Only the last job can write: it waits for the maintainer's approval of the
pending deployment in the release environment, then attests every file's provenance,
verifies the attestations, creates a draft release, checks GitHub holds exactly the
expected files, and only then publishes it. The `.msixupload` is what goes to Partner Center; the README's
[Releases](README.md#releases) says what each file is for.

Pull requests that change the workflow or the packaging run the same build and
certification as a dry run, with nothing attested or released. CI's `windows-app` job runs
the certification kit on every pull request too, through `scripts/run-wack.ps1`.

The French is signed off per release. `i18n/fr-CA/signoff.json` names who signed it off,
the release and commit the catalogs were read at, and the SHA-256 of every catalog
(`crates/district-ffi/l10n/ffi.toml`, `src/DistrictAI/l10n/manifest.toml` and `ui.toml`);
`python3 scripts/check-fr-signoff.py` fails, naming each catalog, when one differs, is
missing or is not listed. The release's first job runs it on a tag, and neither pull
requests nor the dry run do, because catalogs change between releases. A release whose
catalogs changed (French, or English the French follows) needs a maintainer's review of the
French and a new `signoff.json` before it is tagged. CI runs `tools/l10n/frcheck.py all`,
the French rules, on every pull request; an error fails it, a warning does not.

### Testing the sideload package

The test MSIX is signed with a throwaway certificate and depends on the Windows App
Runtime, which a fresh Windows does not have. The certificate is valid for two years and
the signature carries an RFC 3161 timestamp, so the package keeps installing after the
certificate expires. `release.yml` refuses a release whose test package loses either
(`scripts/check-msix-signature.py`, which needs at least 365 days of validity left and an
RFC 3161 timestamp made while the certificate was valid, and which also checks the `.cer`
is the one that signed it). Through 3.4.0 the certificate was valid for one day and the
signature was not timestamped, so each of those test packages stopped installing a day
after its release, with 0x800B0101. From a release, download
`DistrictAI_<v>_x64_sideload-test.msix`, `DistrictAI_<v>_sideload-test.cer` and
`DistrictAI_<v>_x64_sideload-dependencies.zip` into one folder, then run PowerShell as
administrator in that folder:

```
Import-Certificate -FilePath .\DistrictAI_<v>_sideload-test.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
Expand-Archive .\DistrictAI_<v>_x64_sideload-dependencies.zip deps
Get-ChildItem deps -Filter *.msix | ForEach-Object { Add-AppxPackage $_.FullName }
Add-AppxPackage .\DistrictAI_<v>_x64_sideload-test.msix
```

The test build has the Store flavour's identity. The GitHub flavour is a separate package;
once it is signed and installable, install one copy, not both.

## Style

The rules CI enforces, so a pull request that breaks one fails:

- **Rust**: `rustfmt` (`cargo fmt --all --check`, settings in `rustfmt.toml`) and Clippy with
  every warning an error (`cargo clippy --workspace --all-targets --locked -- -D warnings`).
  The workspace forbids `unsafe` code and warns on missing docs, `dbg!`, `todo!` and
  `unimplemented!` (`[workspace.lints]` in `Cargo.toml`), and `scripts/check-unsafe.py`
  fails on the word `unsafe` in hand-written sources.
- **C#**: `dotnet format --verify-no-changes` on the core and view-model projects and their
  tests. Every project builds with nullable reference types on, the latest recommended
  analyzers, and warnings as errors (`Directory.Build.props`).
- **Every file**: `.editorconfig` (UTF-8, LF line endings, a final newline, spaces).
- **Dependencies**: `cargo deny check` (licences, advisories, sources; `deny.toml`), and
  locked NuGet restores (above).

## Tests

- New functionality comes with tests in the same pull request: Rust tests next to the code
  in `crates/`, view-model tests in `tests/DistrictAI.Presentation.Tests`, binding tests in
  `tests/DistrictAI.Core.Tests`, and a built area in the scripted walk (see "Areas").
- A bug fix comes with a test that fails without the fix.
- Line coverage floors, per crate, are in `coverage-floors.toml`, and CI fails a crate under
  its floor. Floors only go up: a change that raises a crate's coverage raises its floor in
  the same change.
- CI runs the Rust tests on Linux and Windows, the .NET tests, and the UI smoke tests and
  scripted walk against the MSIX it has just built, on every push and pull request.

## Dependencies

Rust dependencies are locked in `Cargo.lock` (CI builds with `--locked`); NuGet versions are set
centrally in `Directory.Packages.props` and locked per project in `packages.lock.json`.
Dependabot proposes Cargo, NuGet and GitHub Actions updates weekly, once a release is 7 days old
(a security update skips that wait once a fixed version exists). On every pull request cargo-deny
checks advisories, licences and sources against `deny.toml`, and GitHub's dependency review runs.
Choosing, pinning and tracking a dependency follows the organization's
[dependency policy](https://github.com/distronode-corporation/.github/blob/main/GOVERNANCE.md#dependencies).

## Commits and pull requests

Say why in the commit message, not only what. Keep a pull request to one concern. Every
pull request runs CI, and `main` accepts only pull requests whose checks pass.

Unless you say otherwise, a contribution you submit is licensed under the Apache License
2.0, as section 5 of the [LICENSE](LICENSE) says.

Every commit carries a [Developer Certificate of Origin](https://developercertificate.org/)
sign-off: a `Signed-off-by:` line that matches the commit author's name and email exactly,
apart from letter case. A plain `git commit -s` writes one from your git `user.name` and
`user.email`, so it matches when those are the author's; when they differ, the `dco` check
fails. A commit someone else wrote needs their sign-off, not yours. It certifies that you wrote
the change, or otherwise have the right to submit it under the project's licence. The `dco`
check fails a pull request with a commit that lacks one; to fix your own commits, set
`user.name` and `user.email` to yours and run
`git commit --amend --no-edit --allow-empty -s --reset-author` for the last commit, when it is
the only one without a sign-off, or, when every commit on the branch is yours and none is a
merge, fix them all, where `<base>` is the base commit the failed check prints: run,
if your clone is shallow (`git rev-parse --is-shallow-repository` prints `true`),
`git fetch --unshallow <fork-url> <branch>` with your fork's URL and the pull request's branch,
and go on only once the check above prints `false` (unshallowing from this repository cannot
fetch commits that exist only in your fork), then
`git fetch https://github.com/distronode-corporation/district-windows.git <base>`, then
`git rebase --reapply-cherry-picks --empty=keep --exec 'git commit --amend --no-edit --allow-empty -s --reset-author' <base>`
(it keeps a commit even when its patch is already upstream, resets the author of every commit
it replays, and drops merge commits with any change made inside one), then
`git push --force-with-lease=<branch>:<head> <remote> HEAD:<branch>`, where `<remote>` is your
fork's remote and `<head>` the head commit the failed check prints, so the push replaces only
that commit whatever your local branch is called.
Dependabot's commits in its own
pull requests are exempt, and so is a merge commit that only joins its parents, as GitHub's
"Update branch" makes. The organization's
[CONTRIBUTING.md](https://github.com/distronode-corporation/.github/blob/main/CONTRIBUTING.md#sign-off-developer-certificate-of-origin)
has the details.

How the project is run (who decides, the roles, and how it continues if a maintainer is
unavailable) is in the organization's
[GOVERNANCE.md](https://github.com/distronode-corporation/.github/blob/main/GOVERNANCE.md).

## Areas

From 2.0 the app grows one area at a time (District HQ, analytics, phone numbers, billing,
workflows, booking pages, the help desk, support, meeting rooms, the blocked callers, the
reply box, the workspace settings hub and each of its sections), each built by its own pull
request, and several at once. So that two of them never edit the same file, each area
already has its own files, with a placeholder in each, and a pull request for an area
changes only these:

- `crates/district-ffi/src/<area>.rs`, or `src/settings/<section>.rs` for a settings section
  (`src/settings/mod.rs` is the hub's): its views, its `<Area>Action` and the core events
  each action is, and the projection of its screens;
- `crates/district-ffi/tests/projections/<area>.rs` (or `settings/<section>.rs`), and the
  snapshots its cases write under `tests/snapshots/`;
- `src/DistrictAI/Views/<Area>/**` (a settings section's under `Views/Settings/<Section>/`);
- `src/DistrictAI.Presentation/<Area>/**` and `tests/DistrictAI.Presentation.Tests/<Area>/**`,
  its view models and their tests (a settings section's under `Settings/<Section>/` in
  each).

Until then an area's screens are the "Not in this version yet" page and the navigation pane
does not offer it. It goes live when its pull request sets `BUILT = true` in its module:
the pane then offers it to every role `Capabilities::allows` (district-core's `role.rs`).

Setting `BUILT` puts the area in the scripted walk (see "Scripted scenes and the area
walk"), which every pull request must pass, so building an area also means:

- a level-one heading on its page equal to its pane entry's name, which the walk expects
  (`tests/DistrictAI.UiTests/SceneWalkTests.cs`; only a page whose heading differs goes in
  `_headings`, and a page a button opens rather than a pane entry goes in `_subPages`);
- an answer in `crates/district-ffi/src/scripted.rs` for each effect its screens send
  that the scene does not answer yet, from the core's fixtures. `cargo test -p district-ffi
  --features scripted --lib scripted` fails on a built screen left loading or failed.

These two are shared files an area's pull request does change.

The shared files are the maintainers', and an area's pull request leaves them alone (say in
the pull request if one has to change, and why): `screen.rs`, `events.rs`, `shell.rs`,
`lib.rs`, `views.rs`, `core.rs` and `nav.rs` in `crates/district-ffi/src/`;
`MainWindow.*`, `App.*` and `Program.cs` in `src/DistrictAI/`;
`src/DistrictAI.Core/Generated/district_ffi.cs` (regenerated, never edited);
`Cargo.toml`, `Cargo.lock`, `Directory.Packages.props`; `.github/workflows/ci.yml` and
`release.yml`; `CHANGELOG.md`; and `Package*.appxmanifest`.

An area's own types still reach `district_ffi.cs`, so every area's pull request
regenerates it (`scripts/generate-bindings.sh`). When another lands first, rebase and
regenerate it; never merge it by hand. The snapshots record only which navigation entry is
selected (`nav_selected`), so building an area changes no other area's snapshots; the
pane's entries are pinned by `nav.rs`'s own tests.
