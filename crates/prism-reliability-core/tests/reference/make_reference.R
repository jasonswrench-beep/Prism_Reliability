# Writes the reference values the Rust tests compare against. Output only: no code from these packages is used in
# Prism Reliability. Run it from this folder once under an R with irr and irrCAC, and once under an R with vcd:
#
#   Rscript make_reference.R irr      (irr 0.85, irrCAC 1.4, jsonlite; also makes the data, cases.json)
#   Rscript make_reference.R vcd      (vcd 1.4-14, jsonlite; reads cases.json)
#
# Every resample draw uses a fixed seed. The bootstrap takes a few minutes.
suppressPackageStartupMessages(library(jsonlite))
part <- commandArgs(trailingOnly = TRUE)[1]
save_json <- function(x, file) writeLines(toJSON(x, auto_unbox = TRUE, digits = I(17), na = "null", null = "null", pretty = FALSE), file)

make_cases <- function() {
  set.seed(4711)
  # Coders who copy a true score and slip to another category with probability `slip`.
  code <- function(n, coders, prob, slip, near = FALSE) {
    k <- length(prob); truth <- sample(k, n, TRUE, prob)
    sapply(seq_len(coders), function(j) ifelse(runif(n) < slip[(j - 1) %% length(slip) + 1],
      if (near) pmin(k, pmax(1, truth + sample(c(-1, 1), n, TRUE))) else sample(k, n, TRUE), truth))
  }
  holes <- function(m, share) { m[matrix(runif(length(m)) < share, nrow(m))] <- NA; m }
  gap <- code(50, 2, c(.4, .3, .3), .3, TRUE); gap[gap == 3] <- 4   # category 3 of 4 never used
  score <- function(n, coders, sd) { t <- rnorm(n, 50, 10); round(sapply(seq_len(coders), function(j) t + rnorm(n, 0, sd)), 2) }
  krippendorff <- t(matrix(c(1,1,NA,1, 2,2,3,2, 3,3,3,3, 3,3,3,3, 2,2,2,2, 1,2,3,4, 4,4,4,4, 1,1,2,1, 2,2,2,2, NA,5,5,5, NA,NA,1,1, NA,NA,3,NA), 4))
  case <- function(name, level, k, m, boot = FALSE) list(name = name, level = level, categories = k, boot = boot, ratings = unname(m))
  list(
    case("nominal, two coders, balanced", "nominal", 4, code(80, 2, rep(.25, 4), .2), TRUE),
    case("nominal, two coders, skewed", "nominal", 3, code(120, 2, c(.92, .05, .03), .08), TRUE),
    case("nominal, two coders, missing", "nominal", 3, holes(code(70, 2, c(.5, .3, .2), .2), .15)),
    case("nominal, two coders, small", "nominal", 2, cbind(c(1,2,1,1,2,2), c(1,2,2,1,2,1))),
    case("nominal, five coders, balanced", "nominal", 4, code(60, 5, rep(.25, 4), .25), TRUE),
    case("nominal, four coders, skewed and missing", "nominal", 3, holes(code(90, 4, c(.85, .1, .05), c(.1, .2)), .25), TRUE),
    case("ordinal, two coders, balanced", "ordinal", 5, code(75, 2, rep(.2, 5), .4, TRUE), TRUE),
    case("ordinal, two coders, skewed", "ordinal", 4, code(100, 2, c(.8, .1, .06, .04), .2, TRUE)),
    case("ordinal, two coders, a category nobody used", "ordinal", 4, gap),
    case("ordinal, two coders, small", "ordinal", 3, cbind(c(1,2,3,3,2), c(1,3,3,2,2))),
    case("ordinal, four coders, missing", "ordinal", 5, holes(code(60, 4, rep(.2, 5), .4, TRUE), .3), TRUE),
    case("interval, two coders", "interval", 0, score(50, 2, 4)),
    case("interval, three coders, missing", "interval", 0, holes(score(40, 3, 5), .2), TRUE),
    case("interval, three coders, small", "interval", 0, cbind(c(-2,0,3,5), c(-1,0,3,4), c(-2,1,2,5))),
    case("ratio, three coders, missing", "ratio", 0, holes(abs(score(40, 3, 5)), .2), TRUE),
    case("ratio, two coders, with zeros", "ratio", 0, cbind(c(0,0,1,2,4,5,0), c(0,1,1,2,5,5,0))),
    case("published: Krippendorff, nominal", "nominal", 5, krippendorff),
    case("published: Krippendorff, ordinal", "ordinal", 5, krippendorff),
    case("published: Krippendorff, interval", "interval", 0, krippendorff),
    case("published: Krippendorff, ratio", "ratio", 0, krippendorff)
  )
}

if (part == "irr") {
  suppressPackageStartupMessages({ library(irr); library(irrCAC) })
  cases <- make_cases()
  save_json(cases, "cases.json")
  # irr 0.85 weights each unit's pairs by 1 / (ratings - 1), as Krippendorff defines alpha, only when some rating is
  # missing. With three or more coders and none missing it leaves the weight out, which overcounts the pairable values
  # (kripp.alpha()$nmatchval) and moves alpha slightly. One extra unit rated by a single coder is not pairable, so it
  # cannot change alpha, and it puts irr on the path that follows the definition.
  alpha <- function(m, level) kripp.alpha(cbind(t(m), c(m[!is.na(m)][1], rep(NA, ncol(m) - 1))), level)$value
  estimates <- function(x) {
    m <- x$ratings; full <- m[complete.cases(m), , drop = FALSE]; two <- ncol(m) == 2
    out <- list(percent_agreement = pa.coeff.raw(m)$est$pa, krippendorff_alpha = alpha(m, x$level))
    # A second package, which rounds to five places, for the nominal alpha.
    if (x$level == "nominal") stopifnot(abs(krippen.alpha.raw(m)$est$coeff.val - out$krippendorff_alpha) < 6e-6)
    if (x$level == "nominal" && two) {
      out$cohen_kappa <- kappa2(full)$value
      # Scott's pi generalized to missing ratings, from its observed and chance agreement (the package rounds the value).
      # It returns NaN when a unit has no rating at all, so those units, which carry no information, are dropped first.
      s <- fleiss.kappa.raw(m[rowSums(!is.na(m)) > 0, ])$est; out$scott_pi <- (s$pa - s$pe) / (1 - s$pe)
    }
    if (x$level == "nominal" && !two) out$fleiss_kappa <- kappam.fleiss(full)$value
    out
  }
  boot <- function(x) {
    set.seed(99); m <- x$ratings; n <- nrow(m); full <- function(b) b[complete.cases(b), , drop = FALSE]
    draws <- replicate(10000, {
      b <- m[sample(n, n, TRUE), , drop = FALSE]
      c(alpha = alpha(b, x$level),
        kappa = if (x$level != "nominal") NA else if (ncol(m) == 2) kappa2(full(b))$value else kappam.fleiss(full(b))$value)
    })
    one <- function(v) { v <- v[is.finite(v)]; q <- unname(quantile(v, c(.025, .975))); list(low = q[1], high = q[2], sd = sd(v)) }
    out <- list(krippendorff_alpha = one(draws["alpha", ]))
    if (x$level == "nominal") out[[if (ncol(m) == 2) "cohen_kappa" else "fleiss_kappa"]] <- one(draws["kappa", ])
    out
  }
  save_json(list(versions = list(R = R.version.string, irr = as.character(packageVersion("irr")), irrCAC = as.character(packageVersion("irrCAC"))),
    cases = lapply(cases, function(x) list(name = x$name, estimates = estimates(x), bootstrap = if (x$boot) boot(x) else NULL))), "irr.json")
} else {
  suppressPackageStartupMessages(library(vcd))
  cases <- Filter(function(x) ncol(x$ratings) == 2 && x$categories > 0, fromJSON("cases.json", simplifyDataFrame = FALSE))
  one <- function(x) {
    k <- x$categories; tab <- table(factor(x$ratings[, 1], 1:k), factor(x$ratings[, 2], 1:k))
    linear <- Kappa(tab, weights = "Equal-Spacing"); quadratic <- Kappa(tab, weights = "Fleiss-Cohen")
    get <- function(v) list(value = unname(v["value"]), se = unname(v["ASE"]))
    list(name = x$name, cohen_kappa = get(linear$Unweighted), kappa_linear = get(linear$Weighted), kappa_quadratic = get(quadratic$Weighted))
  }
  save_json(list(versions = list(R = R.version.string, vcd = as.character(packageVersion("vcd"))), cases = lapply(cases, one)), "vcd.json")
}
