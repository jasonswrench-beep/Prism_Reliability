//! The numerical core of Prism Reliability: agreement between two or more coders.
//!
//! [`analyze`] takes a [`Request`] (coders, units and their ratings) and returns a [`Report`]. Both are plain data that
//! reads and writes as JSON and carries a format number, so the desktop app and any other Prism tool that wants to hand
//! over coded data (PrismStatistics, PrismQDA) use the same door.
//!
//! The correlations, distributions and random draws come from `prismqda-stats`, which PrismQDA and PrismStatistics also
//! use, so one seed gives the same resamples in each. [`mod@drift`] follows a coefficient along a long project.
//! [`passages`] compares where coders start and stop a passage. [`plan`] works out how many units to double-code and draws
//! them.

pub mod alpha;
pub mod apa;
pub mod bootstrap;
pub mod conventions;
pub mod drift;
pub mod gwet;
pub mod icc;
mod input;
pub mod kappa;
pub mod passages;
pub mod plan;
pub mod pi;
mod report;
pub mod sets;

pub use input::{categories, has_sets, Measurement, Rating, Request, Settings, Unit, FORMAT};
pub use report::{analyze, Against, Test, CategoryValue, Cause, Coefficient, Disagreement, HighAgreementLowKappa, Interval, Pair, PairValue, Report, Value};
