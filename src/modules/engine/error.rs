//! Typed job errors.
//!
//! Each error carries a short message for the window and raw details for the
//! detail button. Tool output goes into the details, never into the message.

/// A failed job.
#[derive(Debug, Clone, thiserror::Error)]
#[error("{message}")]
pub struct JobError {
    /// One sentence for the user.
    pub message: String,
    /// Raw tool output for a bug report.
    pub details: String,
}

impl JobError {
    pub fn new(message: impl Into<String>, details: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            details: details.into(),
        }
    }

    pub fn simple(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            details: String::new(),
        }
    }
}
