//! Coded data from CSV and Excel files.
//!
//! [`read`] turns a file into a [`Table`] of text cells, [`suggest`] guesses which columns are which, and [`request`]
//! turns the table into a [`Request`] once the user has settled the [`Mapping`].

mod mapping;
mod table;

pub use mapping::{categories, request, suggest, Layout, Mapping};
pub use table::{read, Table};

pub use prism_reliability_core as core;
