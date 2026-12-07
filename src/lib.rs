//! SigmaOS repro-status component.
//!
//! Rust implementation of [arch-repro-status](https://github.com/archlinux/arch-repro-status),
//! a CLI for querying SigmaOS package reproducibility status from a
//! [rebuilderd](https://reproducible.mirror.sigmaos.org/) instance.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod archweb;
pub mod error;
pub mod fetch;
pub mod localdb;
pub mod ops;
pub mod package;
pub mod rebuilderd;
pub mod syncdb;

pub use archweb::{ArchwebPackage, SearchResult, ARCHWEB_ENDPOINT};
pub use error::ReproError;
pub use ops::{
    filter_packages, maintainer_packages, print_results, summarize, user_packages, Summary,
};
pub use package::{LogType, Package};
pub use rebuilderd::{RebuilderdPackage, Status};
