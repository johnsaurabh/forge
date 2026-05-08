//! Project-wide error types and the `Result` alias used throughout forge.

/// Convenience alias so every module can write `Result<T>` without importing anyhow directly.
pub type Result<T> = anyhow::Result<T>;
