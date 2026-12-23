//! An unexpected persistence failure. Expected outcomes, such as "not found", have their own
//! variants in each context's error type.

#[derive(Debug, thiserror::Error)]
#[error("storage failure: {0}")]
pub struct StorageError(Box<dyn std::error::Error + Send + Sync>);

impl StorageError {
    pub fn new(cause: impl Into<Box<dyn std::error::Error + Send + Sync>>) -> Self {
        Self(cause.into())
    }
}
