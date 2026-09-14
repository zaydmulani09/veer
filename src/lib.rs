//! # veer
//!
//! A semantic diff engine for LLM and agent execution traces — find exactly
//! where two runs veer apart.
//!
//! This module tree is built up over the following commits; see [`model`] for
//! the normalized trace representation that everything else operates on.

#![forbid(unsafe_code)]

pub mod align;
pub mod config;
pub mod error;
pub mod import;
pub mod model;
pub mod normalize;
pub mod report;
pub mod similarity;

pub use error::{Error, Result};
pub use model::{Step, StepKind, Trace};
