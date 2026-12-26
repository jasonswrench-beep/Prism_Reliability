//! Coded data from CSV and Excel files.
//!
//! [`read`] turns a file into a [`Table`] of text cells, [`suggest`] guesses which columns are which, and [`request`]
//! turns the table into a [`Request`] once the user has settled the [`Mapping`]. [`resolved`] puts the team's agreed codes beside the originals.

mod mapping;
mod resolved;
mod table;

pub use mapping::{categories, request, suggest, Layout, Mapping};
pub use resolved::{resolutions, resolved, Resolution, AGREED, REASON};
pub use table::{read, to_csv, Table};

pub use prism_reliability_core as core;
