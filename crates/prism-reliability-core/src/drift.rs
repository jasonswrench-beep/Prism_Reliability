//! Agreement over a long project: one coefficient over a window of units that moves along in the order they were given.

use serde::{Deserialize, Serialize};

use crate::{analyze, categories, Coefficient, Measurement, Request, Settings};

/// Fewer units than this say almost nothing about agreement.
pub const SMALLEST_WINDOW: usize = 10;
/// About how many windows are computed at most, evenly spread.
const MOST_WINDOWS: usize = 200;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Window {
    /// The first and last unit in it, by their places in the request.
    pub from: usize,
    pub to: usize,
    /// `None` where the coefficient is undefined for these units.
    pub value: Option<f64>,
}

/// `size` counts units with at least two ratings; the others say nothing about agreement and are passed over.
pub fn drift(r: &Request, coefficient: Coefficient, size: usize) -> Result<Vec<Window>, String> {
    if size < SMALLEST_WINDOW {
        return Err(format!("A window needs at least {SMALLEST_WINDOW} units."));
    }
    let compared: Vec<usize> = (0..r.units.len()).filter(|&i| r.units[i].ratings.iter().flatten().count() >= 2).collect();
    if compared.len() <= size {
        return Err(format!("A window of {size} units needs more than {size} units with at least two ratings, and this data has {}. Choose a smaller window.", compared.len()));
    }
    // The whole scheme stays in every window, since some coefficients count the categories a window does not use.
    let scheme = match r.measurement {
        Measurement::Nominal | Measurement::Ordinal => r.categories.clone().or_else(|| Some(categories(r))),
        _ => None,
    };
    let last = compared.len() - size;
    let step = last.div_ceil(MOST_WINDOWS);
    (0..last)
        .step_by(step)
        .chain([last])
        .map(|start| {
            let places = &compared[start..start + size];
            let units = places.iter().map(|&i| r.units[i].clone()).collect();
            let part = analyze(&Request { units, categories: scheme.clone(), settings: Settings { replications: 0, ..r.settings.clone() }, ..r.clone() })?;
            let v = part.values.iter().find(|v| v.coefficient == coefficient).ok_or("That coefficient does not suit this data.")?;
            Ok(Window { from: places[0], to: places[size - 1], value: v.value })
        })
        .collect()
}
