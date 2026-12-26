![Prism Reliability: measure agreement between raters.](assets/banner/prism-reliability-banner.png)

# Prism Reliability

Prism Reliability measures how well two or more coders or raters agree. It is in development and has no
installer yet.

## What the core computes

| Coefficient | Data | Coders |
| --- | --- | --- |
| Percent agreement (average over pairs of coders) | Any | Two or more |
| Cohen's kappa | Nominal | Two |
| Weighted kappa, linear and quadratic | Ordinal | Two |
| Scott's pi | Nominal | Two |
| Fleiss' kappa | Nominal | Three or more |
| Krippendorff's alpha | Nominal, ordinal, interval, ratio | Two or more, with missing ratings |
| Gwet's AC1 | Nominal | Two or more, with missing ratings |
| Gwet's AC2, linear and quadratic | Ordinal | Two or more, with missing ratings |
| Intraclass correlation, all six Shrout and Fleiss forms | Interval, ratio | Two or more |

Every coefficient has a bootstrap confidence interval. The two-coder kappas also have an asymptotic one, and the
intraclass correlations an F-based one. A report also holds the reliability of each category against the rest, each pair
of coders' confusion matrix, the units where coders disagree, and a warning when high percent agreement sits beside a low
coefficient, with the likely cause.

## The app

Open a CSV or Excel file with one row per unit and a column for each coder, or one row for each unit and coder. The app
guesses what each column holds, and you can correct it. Results show the main coefficient with its interval, every other
coefficient that suits the data, the reliability of each category, the units where coders disagree, the confusion matrix and an APA-style
paragraph.

On the Disagreements tab a team can record the code it agrees on for each unit, and why. **Save agreed codes** writes a
CSV file with the original ratings untouched and two more columns, `Agreed code` and `Reason for agreed code`. Open that
file to carry on later. Units where every coder gave the same rating have that rating as their agreed code.

**Plan a check** works out how many units two coders should both code for an interval of a chosen width, and draws that
many at random from a list.

`examples/student-comments.csv` is invented data to try it with.

To build it, with Rust and Node installed:

```
npm ci --prefix app/ui
cd app/src-tauri
../ui/node_modules/.bin/tauri build --no-bundle
```

## Using it from another program

Start the app with a file name to open that file. A `.json` file is read as a finished request in the form below, which
is how another program hands over coded data.

`analyze` takes a `Request` and returns a `Report`. Both read and write as JSON and carry a format number, so another
Prism tool can hand over coded data. The smallest request:

```json
{
  "format": 1,
  "measurement": "nominal",
  "coders": ["A", "B"],
  "units": [
    { "id": "1", "ratings": ["praise", "praise"] },
    { "id": "2", "ratings": ["praise", "blame"] },
    { "id": "3", "ratings": [null, "blame"] }
  ]
}
```

## Checking against R

`cargo test --release` compares the core with values from R's irr, irrCAC, psych and vcd packages, saved in
`crates/prism-reliability-core/tests/reference`. The script there makes them again. Comparison is by output only; no code
from those packages is used here.

irr 0.85 gives a slightly different Krippendorff's alpha when three or more coders rate every unit. The script explains
why, and how the comparison allows for it. irr's limits for ICC(2,k) also differ from the Shrout and Fleiss definition,
so those limits are compared with psych's, which follow it.

## License

Apache 2.0. See [LICENSE](LICENSE).
