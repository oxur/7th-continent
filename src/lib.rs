//! Validate the public reference and, when present, its private illustrated edition.
//!
//! ```no_run
//! use std::path::Path;
//! let summary = seventh_rules::validate_checkout(Path::new("."))?;
//! println!("{summary:?}");
//! # Ok::<(), seventh_rules::ValidationError>(())
//! ```

mod build;
mod data;
mod edition;
pub mod expedition;
pub mod history;
mod links;
mod pdf;
pub mod query;
mod resume;

pub use build::{build_edition, compare_editions};

use std::path::{Path, PathBuf};

/// A failure while reading or validating a checkout.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ValidationError {
    /// A file or directory could not be read.
    #[error("I/O at {path}: {source}")]
    Io {
        /// The affected path.
        path: PathBuf,
        /// The underlying error.
        #[source]
        source: std::io::Error,
    },
    /// A JSON file could not be deserialized to its required schema.
    #[error("JSON at {path}: {source}")]
    Json {
        /// The affected path.
        path: PathBuf,
        /// The underlying parser error.
        #[source]
        source: serde_json::Error,
    },
    /// A public data invariant was violated.
    #[error("invalid data at {path}: {detail}")]
    Invalid {
        /// The affected path.
        path: PathBuf,
        /// The invariant that failed.
        detail: String,
    },
    /// A local Markdown destination or heading could not be resolved.
    #[error("invalid link in {path}: {detail}")]
    Link {
        /// The referring file.
        path: PathBuf,
        /// The destination and failure.
        detail: String,
    },
    /// The present private edition failed an integrity check.
    #[error("invalid local edition at {path}: {detail}")]
    Edition {
        /// The affected path.
        path: PathBuf,
        /// The failed check.
        detail: String,
    },
}

/// Whether the default private edition was found and validated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditionMode {
    /// No default edition exists.
    PublicOnly,
    /// The complete default edition passed validation.
    ValidatedLocal,
}

/// Counts observed while validating a checkout.
#[derive(Debug)]
pub struct ValidationSummary {
    /// Number of topic records.
    pub topics: usize,
    /// Number of semantic icon records.
    pub icons: usize,
    /// Number of action picture records.
    pub actions: usize,
    /// Number of crop records.
    pub crops: usize,
    /// Number of local Markdown destinations checked, including images.
    pub local_links: usize,
    /// State of the default private edition.
    pub edition: EditionMode,
}

pub(crate) fn read(path: &Path) -> Result<Vec<u8>, ValidationError> {
    std::fs::read(path).map_err(|source| ValidationError::Io {
        path: path.to_owned(),
        source,
    })
}

pub(crate) fn invalid(path: &Path, detail: impl Into<String>) -> ValidationError {
    ValidationError::Invalid {
        path: path.to_owned(),
        detail: detail.into(),
    }
}

pub(crate) fn json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, ValidationError> {
    serde_json::from_slice(&read(path)?).map_err(|source| ValidationError::Json {
        path: path.to_owned(),
        source,
    })
}

/// Validate the actual public files and the default private edition if present.
///
/// # Errors
///
/// Returns a path-qualified error for unreadable or malformed data, unresolved
/// local links, or an incomplete or stale private edition.
pub fn validate_checkout(root: &Path) -> Result<ValidationSummary, ValidationError> {
    let root = root.canonicalize().map_err(|source| ValidationError::Io {
        path: root.to_owned(),
        source,
    })?;
    let data = data::load(&root)?;
    query::validate_briefs(&root, &data)?;
    let public_links = links::check_public(&root)?;
    let (edition, private_links) = edition::check(&root, &data)?;
    Ok(ValidationSummary {
        topics: data.topics.len(),
        icons: data.icons.len(),
        actions: data.actions.len(),
        crops: data.crops.len(),
        local_links: public_links + private_links,
        edition,
    })
}
