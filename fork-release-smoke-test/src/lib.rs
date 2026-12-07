//! Disposable fixture for fork-only release automation tests.

/// Returns the test fixture's identifier.
pub fn identifier() -> &'static str {
    "fork-release-smoke-test"
}
