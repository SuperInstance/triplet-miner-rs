//! Triplet mining for contrastive/metric learning — pure Rust.
//!
//! Provides a triplet type, mining strategies over word-overlap (Jaccard)
//! similarity, quality filtering, vector distances and evaluation metrics.

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

pub mod distance;
pub mod evaluation;
pub mod filters;
pub mod strategies;
pub mod triplet;

pub use filters::QualityFilter;
pub use strategies::{
    compute_similarity, select_negatives, select_negatives_seeded, MiningStrategy,
};
pub use triplet::Triplet;
