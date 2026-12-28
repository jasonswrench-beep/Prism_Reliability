//! Coded data from CSV and Excel files.
//!
//! [`read`] turns a file into a [`Table`] of text cells, [`suggest`] guesses which columns are which, and [`request`]
//! turns the table into a [`Request`] once the user has settled the [`Mapping`]. [`resolved`] puts the team's agreed codes beside the originals.
//! [`passage_request`] reads where each coder's passages start and stop instead, as [`Positions`] says.
//! An export of coded segments from PrismQDA is recognized by its columns.

mod mapping;
mod positions;
mod prismqda;
mod resolved;
mod table;

pub use mapping::{categories, coders, joined, request, suggest, Layout, Mapping, Several};
pub use positions::{coders as passage_coders, documents, request as passage_request, suggest as suggest_positions, Columns, Positions};
pub use prismqda::{is_export as is_prismqda, models};
pub use resolved::{resolutions, resolved, Resolution, AGREED, REASON};
pub use table::{read, to_csv, Table};

pub use prism_reliability_core as core;
