# Review instructions

Failure in district-windows means the refresh token leaves Windows Credential Manager or reaches a file or log, or the access token outlives its ten minutes. That's always Important.

- A claim about behavior needs a file and a line as evidence.
- If a bug is part of a pattern, say so, so every case gets fixed.
- When token storage (`crates/district-ffi/src/store/`) or sign-in (`src/DistrictAI.Presentation/SignInViewModel.cs`) changes, check that nothing persists the access token.
- Read SECURITY.md before judging anything security-shaped; it states what this repo protects.
- Skip lockfiles, generated code (`src/DistrictAI.Core/Generated/`, `src/DistrictAI.Presentation/L10n/Strings.g.cs`, `crates/district-ffi/src/generated/`), and anything CI already checks.
- Style and naming are a Nit. Report five of those at most.
