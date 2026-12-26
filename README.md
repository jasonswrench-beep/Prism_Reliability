![Prism Reliability: measure agreement between raters.](assets/banner/prism-reliability-banner.png)

# Prism Reliability

Prism Reliability measures how well two or more coders or raters agree. It is in development: the calculation core is
here, and the desktop app is not built yet.

## What the core computes

| Coefficient | Data | Coders |
| --- | --- | --- |
| Percent agreement (average over pairs of coders) | Any | Two or more |
| Cohen's kappa | Nominal | Two |
| Weighted kappa, linear and quadratic | Ordinal | Two |
| Scott's pi | Nominal | Two |
| Fleiss' kappa | Nominal | Three or more |
| Krippendorff's alpha | Nominal, ordinal, interval, ratio | Two or more, with missing ratings |

Every coefficient has a bootstrap confidence interval, and the two-coder kappas also have an asymptotic one. A report
also holds each pair of coders' confusion matrix, the units where coders disagree, and a warning when high percent
agreement sits beside a low coefficient, with the likely cause.

## Using it from another program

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

`cargo test --release` compares the core with values from R's irr, irrCAC and vcd packages, saved in
`crates/prism-reliability-core/tests/reference`. The script there makes them again. Comparison is by output only; no code
from those packages is used here.

irr 0.85 gives a slightly different Krippendorff's alpha when three or more coders rate every unit. The script explains
why, and how the comparison allows for it.

## License

Apache 2.0. See [LICENSE](LICENSE).
