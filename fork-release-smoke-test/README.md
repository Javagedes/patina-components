# Fork Release Smoke Test

Disposable fixture for testing release automation on the fork. Never publish this crate to a registry.

## Changelog

### 0.2.0

- Verified independent crate version updates without staging unrelated workspace manifests.
- Verified PR-authored release notes synchronize into the README while preserving prior releases.
- Fork-only smoke test; registry publication remains a dry run.

### 0.1.0

- Added the initial fork-only test fixture.
