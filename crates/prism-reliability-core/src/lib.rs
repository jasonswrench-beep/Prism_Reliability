//! The numerical core of Prism Reliability: agreement between two or more coders.
//!
//! [`analyze`] takes a [`Request`] (coders, units and their ratings) and returns a [`Report`]. Both are plain data that
//! reads and writes as JSON and carries a format number, so the desktop app and any other Prism tool that wants to hand
//! over coded data (PrismStatistics, PrismQDA) use the same door.
//!
//! The nominal coefficients come from `prismqda-stats`, which PrismQDA and PrismStatistics also use. Weighted kappa and
//! Krippendorff's alpha for ordinal, interval and ratio data and for sets of codes are here, with Gwet's coefficients and
//! the intraclass correlations. [`mod@drift`] follows a coefficient along a long project. [`plan`] works out how many units to double-code and draws them.

pub mod alpha;
pub mod apa;
pub mod bootstrap;
pub mod conventions;
pub mod drift;
pub mod gwet;
pub mod icc;
mod input;
pub mod kappa;
pub mod plan;
mod report;
pub mod sets;

pub use input::{categories, has_sets, Measurement, Rating, Request, Settings, Unit, FORMAT};
pub use report::{analyze, CategoryValue, Cause, Coefficient, Disagreement, HighAgreementLowKappa, Interval, Pair, PairValue, Report, Value};
