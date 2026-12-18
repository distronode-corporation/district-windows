<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/distronode-logo-dark.png">
  <source media="(prefers-color-scheme: light)" srcset=".github/assets/distronode-logo-light.png">
  <img alt="Distronode" src=".github/assets/distronode-logo-light.png" width="220">
</picture>

# District AI for Windows

[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/15875/badge)](https://www.bestpractices.dev/projects/15875)
[![OpenSSF Baseline](https://www.bestpractices.dev/projects/15875/baseline)](https://www.bestpractices.dev/projects/15875)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/distronode-corporation/district-windows/badge)](https://scorecard.dev/viewer/?uri=github.com/distronode-corporation/district-windows)
[![Latest release](https://img.shields.io/github/v/release/distronode-corporation/district-windows?label=release)](https://github.com/distronode-corporation/district-windows/releases/latest)
[![License: Apache-2.0](https://img.shields.io/github/license/distronode-corporation/district-windows)](LICENSE)
[![CI](https://github.com/distronode-corporation/district-windows/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/distronode-corporation/district-windows/actions/workflows/ci.yml)

The native Windows app for [District AI](https://www.distronode.com/district-ai), the AI voice
receptionist from [Distronode](https://distronode.com) that answers a business's phone calls.

![The District AI window on Windows, showing the Overview of a fictional dental practice](docs/images/window.png)

**Quick start:** install it from the Microsoft Store, open **District AI** from the Start menu,
and sign in in your browser, or create an account in the app:

```
winget install --id 9P9F0NNFJ3CP --source msstore
```

<a href="https://apps.microsoft.com/detail/9P9F0NNFJ3CP"><img alt="Get it from Microsoft" src="https://get.microsoft.com/images/en-us%20dark.svg" height="48"></a>

It is a WinUI 3 app written in C#, and everything it decides (signing in, what each screen
shows, live updates, calls) comes from the same Rust core as
[District AI for Linux](https://github.com/distronode-corporation/district-linux). Each
release on [GitHub Releases](https://github.com/distronode-corporation/district-windows/releases)
also carries the Store package and a test build for sideloading, for testing (see
[Releases](#releases)).

**Links:** [Distronode](https://distronode.com) ·
[project page](https://www.distronode.com/open-source/district-windows) ·
[Distronode on GitHub](https://github.com/distronode-corporation) ·
[CHANGELOG](CHANGELOG.md) · [ROADMAP](ROADMAP.md) ·
[GitLab mirror](https://gitlab.com/distronode-corporation/district-windows) (read only; issues
and pull requests live on GitHub)

<p>
  <img alt="District HQ by voice, with two proposed changes waiting for Confirm or Cancel" src="docs/images/district-hq-voice.png" width="49%">
  <img alt="Analytics: calls per day, the call funnel, caller sentiment and the month's usage" src="docs/images/analytics.png" width="49%">
</p>

*The real app, from the scripted scenes CI photographs: every name and number is a fixture.*

<p>
  <img alt="The calls list in version 1.1.0" src="docs/images/calls-1.1.0.png" width="49%">
  <img alt="The Account screen in version 1.1.0, with Ring on this computer turned on" src="docs/images/account-1.1.0.png" width="49%">
</p>

*Two of the 1.1.0 Microsoft Store screenshots, from the same scripted scenes. The app has
grown since: the navigation pane now holds the whole workspace, as in the window above.*

## What it is for

The app is a desktop window onto a District AI workspace: the inbox, calls and their
transcripts, contacts, District HQ, analytics and the workspace's settings. Calls can ring
on the desktop and be answered there while the app runs, as on the Linux and Mac apps. It
mirrors the destinations of the Android app.

Signing in needs a District AI account, and this is the one District AI app where you can
create an account and buy a plan from the app itself. The app is open source; the District
AI service it talks to is not.

**Without an account with us.** We want the District AI apps to work without an account
with us too. We have not worked out what that looks like or whether it can work, and the
answer depends on what people would use them with, so we are asking before we build
anything:
[tell us what you would connect them to](https://github.com/distronode-corporation/.github/discussions/1).

## Platform

| | |
|---|---|
| Windows | Windows 10 version 2004 or later, and Windows 11, on x64. Windows 11 on ARM runs the x64 build |
| Distribution | The [Microsoft Store](https://apps.microsoft.com/detail/9P9F0NNFJ3CP) (`winget install --id 9P9F0NNFJ3CP --source msstore`); [GitHub Releases](https://github.com/distronode-corporation/district-windows/releases) for the Store package and a sideload test build, for testing |
| Language | English and Canadian French (fr-CA). The app speaks French when the first English or French language in your Windows display languages is French, in any region (fr-CA, fr-FR, fr-BE, fr-CH), and English otherwise |

## Releases

Each release on
[GitHub Releases](https://github.com/distronode-corporation/district-windows/releases) is
built by `.github/workflows/release.yml` from a tagged commit on `main`, and carries:

| File | What it is for |
|---|---|
| `DistrictAI_<version>_x64.msixupload` | The Store package, unsigned, as it goes to Partner Center. The Store signs what it ships; you cannot install this file yourself |
| `DistrictAI_<version>_x64_sideload-test.msix` | A test build for sideloading, signed with a throwaway certificate made for that release. From 3.5.0 the certificate is valid for two years and the signature is timestamped, so the build keeps installing after the certificate expires. The test builds of 3.4.0 and earlier had a certificate valid for one day and no timestamp, and no longer install (0x800B0101) |
| `DistrictAI_<version>_sideload-test.cer` | The public half of that certificate, which Windows must trust before it installs the test build |
| `DistrictAI_<version>_x64_sideload-dependencies.zip` | The framework packages the test build needs (the Windows App Runtime, x64 and x86), which a fresh Windows does not have. Releases from 3.0.1 carry both architectures |
| `DistrictAI_<version>_x64_github-unsigned.msix` | The GitHub flavour of the app, unsigned, for the SignPath Foundation code-signing application. An unsigned package does not install normally, so it is not for testers. Releases after 1.0.0 carry it |
| `DistrictAI_<version>_wack-report.xml` | The Windows App Certification Kit's report on the package |
| `district-windows-<version>-source.zip` | The source at the tagged commit |
| `SHA256SUMS` | The SHA-256 of each file above |
| `district-ai-windows_<version>.intoto.jsonl` | The signed provenance attestation over those files |

### Installing the sideload test build

The test build is for testing; to use District AI, install it from the Microsoft Store.
The test build has the same identity as the Store copy, so remove the Store copy first.
Download the `.msix`, the `.cer` and the dependencies `.zip` of one release into a
folder, open PowerShell as administrator in that folder, and run (with `<v>` the version,
for example `1.1.0`):

```
Import-Certificate -FilePath .\DistrictAI_<v>_sideload-test.cer -CertStoreLocation Cert:\LocalMachine\TrustedPeople
Expand-Archive .\DistrictAI_<v>_x64_sideload-dependencies.zip deps
Get-ChildItem deps -Filter *.msix | ForEach-Object { Add-AppxPackage $_.FullName }
Add-AppxPackage .\DistrictAI_<v>_x64_sideload-test.msix
```

The first line makes this computer trust packages signed with that release's test
certificate. To undo it, uninstall the app and delete the certificate from Local Machine,
Trusted People (`certlm.msc`).

### Verifying a download

`SHA256SUMS` names every file of the release. In the folder you downloaded into (with
`--ignore-missing` if you took only some of the files):

```
sha256sum -c SHA256SUMS
```

Each file (but the provenance bundle, which holds the attestations) also has a signed
provenance attestation, which shows it was built by this
repository's release workflow. With the [GitHub CLI](https://cli.github.com):

```
gh attestation verify <file> --repo distronode-corporation/district-windows --signer-workflow distronode-corporation/district-windows/.github/workflows/release.yml
```

The attestation is also attached to the release as `district-ai-windows_<version>.intoto.jsonl`,
so you can check a download against that file rather than GitHub's attestation store by
adding `--bundle district-ai-windows_<version>.intoto.jsonl`.

From the next release on, the release tag is an annotated tag signed with
[gitsign](https://github.com/sigstore/gitsign): keyless Sigstore signing by this
repository's tag workflow on the main commit a maintainer names, under its GitHub OIDC
identity, with the signature recorded in Sigstore's public transparency log. There is no long-lived signing key. Tags up to and
including v3.5.0 were made before this and are not signed. With gitsign installed, in a
clone with the tags fetched:

```
gitsign verify-tag vX.Y.Z \
  --certificate-identity https://github.com/distronode-corporation/district-windows/.github/workflows/tag.yml@refs/heads/main \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com
```

It succeeds only when the signature is valid, is in the transparency log, and was made by
that workflow file running on main of this repository. release.yml's guard, as on main,
refuses a tag that fails it, and its publish waits for the maintainer's approval in the
release environment.

## Uninstall

Sign out first (on the Account screen), so the service revokes this computer's session and
the app removes its sign-in from Windows Credential Manager. Then uninstall it from Settings,
Apps, Installed apps, or with:

```
winget uninstall --id 9P9F0NNFJ3CP --source msstore
```

Windows removes the app's package data with it. If you installed the sideload test build,
also delete its certificate from Local Machine, Trusted People (`certlm.msc`), as in
[Installing the sideload test build](#installing-the-sideload-test-build).

## How it is built

| Layer | What |
|---|---|
| Window and controls | WinUI 3 on the Windows App SDK, C# on .NET 10 |
| Everything the app decides | The shared Rust core (model, API client, sign-in, live updates, call engine), called from C# through bindings generated with [UniFFI](https://github.com/mozilla/uniffi-rs) and [uniffi-bindgen-cs](https://github.com/NordSecurity/uniffi-bindgen-cs) |
| Calls | The core's call engine on the LiveKit Rust SDK, linked against an audio-only build of libwebrtc (no H.264, H.265 or FFmpeg) |

The C# side renders state and forwards what you do. It does not decide anything, which is
what keeps the Windows and Linux apps behaving the same.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Questions and ideas go to
[Discussions](https://github.com/distronode-corporation/district-windows/discussions), bugs
to [Issues](https://github.com/distronode-corporation/district-windows/issues), and security
reports to [SECURITY.md](SECURITY.md), never a public issue.

## Licence and trademarks

The code is licensed under the [Apache License 2.0](LICENSE); see [NOTICE](NOTICE).

The licence covers the code, not the names. "District AI", "Distronode" and the app's icon
are trademarks of Distronode Corporation. A fork that you distribute must use its own name,
its own icon and its own package identity.
