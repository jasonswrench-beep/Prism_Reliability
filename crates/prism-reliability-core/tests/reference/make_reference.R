# Writes the reference values the Rust tests compare against. Output only: no code from these packages is used in
# Prism Reliability. Run it from this folder once under an R with irr and irrCAC, and once under an R with vcd. The
# third part needs irrCAC again:
#
#   Rscript make_reference.R irr      (irr 0.85, irrCAC 1.4, jsonlite; also makes the data, cases.json)
#   Rscript make_reference.R vcd      (vcd 1.4-14, psych, jsonlite; reads cases.json and irr.json)
#   Rscript make_reference.R more     (irrCAC, jsonlite; reads cases.json; makes sets.json and more.json)
#   Rscript make_reference.R minimum  (irr, jsonlite; reads cases.json and vcd.json; makes minimum.json)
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
    case("published: Krippendorff, ratio", "ratio", 0, krippendorff),
    case("published: Shrout and Fleiss", "interval", 0, rbind(c(9,2,5,8), c(6,1,3,2), c(8,4,6,8), c(7,1,2,6), c(10,5,6,9), c(6,2,4,7)))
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
  # The package rounds the coefficient but not the two agreements it is made of. Every category of the scheme is named,
  # used or not, because their number matters.
  gwet <- function(m, k, weights) {
    e <- gwet.ac1.raw(m[rowSums(!is.na(m)) > 0, , drop = FALSE], weights = weights, categ.labels = 1:k)$est
    (e$pa - e$pe) / (1 - e$pe)
  }
  forms <- list(icc11 = c("oneway", "agreement", "single"), icc21 = c("twoway", "agreement", "single"), icc31 = c("twoway", "consistency", "single"),
    icc1k = c("oneway", "agreement", "average"), icc2k = c("twoway", "agreement", "average"), icc3k = c("twoway", "consistency", "average"))
  iccs <- function(m) lapply(forms, function(f) { i <- icc(m, model = f[1], type = f[2], unit = f[3]); list(value = i$value, low = i$lbound, high = i$ubound) })
  # Each category against all the others: alpha, and the share of its coincidences that match.
  by_category <- function(x) {
    m <- x$ratings
    cm <- kripp.alpha(cbind(t(m), c(m[!is.na(m)][1], rep(NA, ncol(m) - 1))), "nominal"); used <- sort(unique(m[!is.na(m)]))
    lapply(seq_along(used), function(i) list(category = used[i], alpha = alpha((m == used[i]) + 0, "nominal"), specific = cm$cm[i, i] / sum(cm$cm[i, ])))
  }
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
    if (x$level == "nominal") out$gwet_ac1 <- gwet(m, x$categories, "unweighted")
    if (x$level == "ordinal") { out$gwet_ac2_linear <- gwet(m, x$categories, "linear"); out$gwet_ac2_quadratic <- gwet(m, x$categories, "quadratic") }
    if (x$level == "nominal" && !two) out$fleiss_kappa <- kappam.fleiss(full)$value
    out
  }
  boot <- function(x) {
    set.seed(99); m <- x$ratings; n <- nrow(m); full <- function(b) b[complete.cases(b), , drop = FALSE]
    draws <- replicate(10000, {
      b <- m[sample(n, n, TRUE), , drop = FALSE]
      c(alpha = alpha(b, x$level),
        kappa = if (x$level != "nominal") NA else if (ncol(m) == 2) kappa2(full(b))$value else kappam.fleiss(full(b))$value,
        gwet = switch(x$level, nominal = gwet(b, x$categories, "unweighted"), ordinal = gwet(b, x$categories, "quadratic"), NA),
        icc = if (x$categories == 0) icc(full(b), model = "twoway", type = "agreement", unit = "single")$value else NA)
    })
    one <- function(v) { v <- v[is.finite(v)]; q <- unname(quantile(v, c(.025, .975))); list(low = q[1], high = q[2], sd = sd(v)) }
    out <- list(krippendorff_alpha = one(draws["alpha", ]))
    if (x$level == "nominal") out[[if (ncol(m) == 2) "cohen_kappa" else "fleiss_kappa"]] <- one(draws["kappa", ])
    if (x$categories > 0) out[[if (x$level == "nominal") "gwet_ac1" else "gwet_ac2_quadratic"]] <- one(draws["gwet", ])
    else out$icc21 <- one(draws["icc", ])
    out
  }
  save_json(list(versions = list(R = R.version.string, irr = as.character(packageVersion("irr")), irrCAC = as.character(packageVersion("irrCAC"))),
    cases = lapply(cases, function(x) list(name = x$name, estimates = estimates(x), icc = if (x$categories == 0) iccs(x$ratings) else NULL,
      by_category = if (x$categories > 0) by_category(x) else NULL, bootstrap = if (x$boot) boot(x) else NULL))), "irr.json")
} else if (part == "more") {
  suppressPackageStartupMessages(library(irrCAC))
  ci <- function(v) { q <- unname(quantile(v, c(.025, .975), na.rm = TRUE)); list(low = q[1], high = q[2], sd = sd(v, na.rm = TRUE)) }
  # Correlations between two coders.
  correlations <- list()
  for (x in fromJSON("cases.json", simplifyDataFrame = FALSE)) if (ncol(x$ratings) == 2 && x$level != "nominal") {
    m <- x$ratings; r <- list(name = x$name, spearman = cor(m[, 1], m[, 2], method = "spearman"))
    if (x$level != "ordinal") { p <- cor.test(m[, 1], m[, 2]); r$pearson <- unname(p$estimate); r$low <- p$conf.int[1]; r$high <- p$conf.int[2] }
    if (nrow(m) >= 50) {
      set.seed(99)
      draws <- replicate(10000, { b <- m[sample(nrow(m), nrow(m), TRUE), ]; c(cor(b[, 1], b[, 2], method = "spearman"), cor(b[, 1], b[, 2])) })
      r$boot_spearman <- ci(draws[1, ]); if (x$level != "ordinal") r$boot_pearson <- ci(draws[2, ])
    }
    correlations[[length(correlations) + 1]] <- r
  }
  # Units that carry several of k codes. Each rating is a string of the codes given, "" for none and NA for no rating.
  # Each different set is a category, and alpha uses one minus the distance between two sets as its weight.
  coded <- function(n, coders, k, more, slip, gone, none = FALSE) {
    truth <- matrix(runif(n * k) < more, n); truth[cbind(1:n, sample(k, n, TRUE))] <- TRUE
    sapply(seq_len(coders), function(j) apply(xor(truth, matrix(runif(n * k) < slip, n)), 1, function(s) {
      if (runif(1) < gone || (!none && !any(s))) NA else paste(letters[which(s)], collapse = "") }))
  }
  parts <- function(s) strsplit(s, "")[[1]]
  jaccard <- function(a, b) if (length(union(a, b)) == 0) 0 else 1 - length(intersect(a, b)) / length(union(a, b))
  masi <- function(a, b) 1 - (1 - jaccard(a, b)) * (if (setequal(a, b)) 1 else if (all(a %in% b) || all(b %in% a)) 2 / 3 else 1 / 3)
  alpha <- function(m, distance) {
    sets <- sort(unique(m[!is.na(m)])); w <- 1 - outer(seq_along(sets), seq_along(sets), Vectorize(function(i, j) distance(parts(sets[i]), parts(sets[j]))))
    function(rows) {
      b <- matrix(match(m[rows, ], sets), ncol = ncol(m)); used <- sort(unique(b[!is.na(b)]))
      e <- krippen.alpha.raw(matrix(match(b, used), ncol = ncol(m)), weights = w[used, used])$est; (e$pa - e$pe) / (1 - e$pe)
    }
  }
  set.seed(2718)
  sets <- list(list(name = "two coders", boot = TRUE, ratings = coded(60, 2, 4, .25, .1, 0)), list(name = "three coders, missing", boot = TRUE, ratings = coded(50, 3, 5, .2, .08, .2)),
    list(name = "two coders, small", boot = FALSE, ratings = coded(8, 2, 3, .3, .2, 0)), list(name = "three coders, some units with no code", boot = FALSE, ratings = coded(40, 3, 4, .1, .15, .1, TRUE)))
  save_json(sets, "sets.json")
  results <- lapply(sets, function(x) {
    m <- x$ratings; all <- seq_len(nrow(m)); by <- list(alpha_masi = alpha(m, masi), alpha_jaccard = alpha(m, jaccard))
    codes <- sort(unique(unlist(lapply(m[!is.na(m)], parts)))); same <- function(a, b) as.numeric(!setequal(a, b))
    one <- lapply(codes, function(k) { p <- matrix(ifelse(is.na(m), NA, ifelse(grepl(k, m), "x", "y")), ncol = ncol(m)); alpha(p, same)(all) })
    boot <- if (x$boot) { set.seed(99); draws <- replicate(2000, { b <- sample(nrow(m), nrow(m), TRUE); sapply(by, function(f) f(b)) }); list(alpha_masi = ci(draws[1, ]), alpha_jaccard = ci(draws[2, ])) }
    list(name = x$name, estimates = lapply(by, function(f) f(all)), codes = codes, alphas = one, boot = boot)
  })
  save_json(list(versions = list(R = R.version.string, irrCAC = as.character(packageVersion("irrCAC"))), correlations = correlations, sets = results), "more.json")
} else if (part == "minimum") {
  # Tests that agreement is above a minimum: irr's F tests with r0, the z test from vcd's standard errors, and the share
  # of bootstrap resamples below the minimum.
  suppressPackageStartupMessages(library(irr))
  minima <- c(.4, .6, .7, .9)
  cases <- fromJSON("cases.json", simplifyDataFrame = FALSE)
  forms <- list(icc11 = c("oneway", "agreement", "single"), icc21 = c("twoway", "agreement", "single"), icc31 = c("twoway", "consistency", "single"),
    icc1k = c("oneway", "agreement", "average"), icc2k = c("twoway", "agreement", "average"), icc3k = c("twoway", "consistency", "average"))
  tests <- list(); add <- function(...) tests[[length(tests) + 1]] <<- list(...)
  for (x in cases) if (x$categories == 0) for (m in minima) for (f in names(forms)) {
    i <- icc(x$ratings, model = forms[[f]][1], type = forms[[f]][2], unit = forms[[f]][3], r0 = m)
    add(name = x$name, coefficient = f, minimum = m, statistic = i$Fvalue, df1 = i$df1, df2 = i$df2, p = i$p.value)
  }
  for (x in fromJSON("vcd.json", simplifyDataFrame = FALSE)$cases) for (m in minima) for (f in c("cohen_kappa", "kappa_linear", "kappa_quadratic")) {
    z <- (x[[f]]$value - m) / x[[f]]$se
    add(name = x$name, coefficient = f, minimum = m, statistic = z, p = pnorm(z, lower.tail = FALSE))
  }
  shares <- list()
  for (x in Filter(function(x) x$boot, cases)) {
    set.seed(99); m <- x$ratings; n <- nrow(m)
    draws <- replicate(10000, {
      b <- m[sample(n, n, TRUE), , drop = FALSE]
      c(kripp.alpha(cbind(t(b), c(b[!is.na(b)][1], rep(NA, ncol(b) - 1))), x$level)$value, if (x$level == "nominal" && ncol(m) > 2) kappam.fleiss(b[complete.cases(b), ])$value else NA)
    })
    for (k in 1:2) if (!all(is.na(draws[k, ]))) for (q in minima) shares[[length(shares) + 1]] <- list(name = x$name, coefficient = c("krippendorff_alpha", "fleiss_kappa")[k], minimum = q, share = mean(draws[k, ] < q, na.rm = TRUE))
  }
  save_json(list(versions = list(R = R.version.string, irr = as.character(packageVersion("irr"))), tests = tests, shares = shares), "minimum.json")
} else {
  suppressPackageStartupMessages({ library(vcd); library(psych) })
  cases_all <- fromJSON("cases.json", simplifyDataFrame = FALSE)
  cases <- Filter(function(x) ncol(x$ratings) == 2 && x$categories > 0, cases_all)
  one <- function(x) {
    k <- x$categories; tab <- table(factor(x$ratings[, 1], 1:k), factor(x$ratings[, 2], 1:k))
    linear <- Kappa(tab, weights = "Equal-Spacing"); quadratic <- Kappa(tab, weights = "Fleiss-Cohen")
    get <- function(v) list(value = unname(v["value"]), se = unname(v["ASE"]))
    list(name = x$name, cohen_kappa = get(linear$Unweighted), kappa_linear = get(linear$Weighted), kappa_quadratic = get(quadratic$Weighted))
  }
  # psych as a second opinion on irr's intraclass correlations. The two agree except on the limits of ICC(2,k), where irr
  # does not give the Spearman-Brown step-up of the ICC(2,1) limits, as Shrout and Fleiss define them, and psych does. So
  # those limits are taken from psych.
  icc2k <- list()
  for (x in fromJSON("irr.json", simplifyDataFrame = FALSE)$cases) if (!is.null(x$icc)) {
    m <- Find(function(y) y$name == x$name, cases_all)$ratings
    p <- as.matrix(ICC(m[complete.cases(m), ], lmer = FALSE)$results[, c("ICC", "lower bound", "upper bound")])
    gap <- abs(p - t(sapply(x$icc, unlist))); gap[5, 2:3] <- 0; stopifnot(max(gap) < 1e-6)
    limits <- p[2, 2:3]; k <- ncol(m); stopifnot(max(abs(k * limits / (1 + (k - 1) * limits) - p[5, 2:3])) < 1e-9)
    icc2k[[length(icc2k) + 1]] <- list(name = x$name, low = p[5, 2], high = p[5, 3])
  }
  # The large-sample standard error of kappa for one unit, for tables the planner expects.
  plans <- lapply(list(list(expected = .7, shares = c(.5, .5)), list(expected = .8, shares = c(.8, .15, .05)), list(expected = .6, shares = rep(.2, 5))), function(p) {
    tab <- as.table((1 - p$expected) * outer(p$shares, p$shares) + p$expected * diag(p$shares))
    se <- unname(Kappa(tab * 1e6)$Unweighted["ASE"]) * 1000
    c(p, list(width = .2, units = (2 * qnorm(.975) * se / .2)^2))
  })
  save_json(list(plans = plans, icc2k = icc2k, versions = list(R = R.version.string, vcd = as.character(packageVersion("vcd")), psych = as.character(packageVersion("psych"))), cases = lapply(cases, one)), "vcd.json")
}
