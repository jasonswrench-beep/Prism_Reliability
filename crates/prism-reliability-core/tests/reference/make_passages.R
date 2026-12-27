# Makes passages.json: alphas for unitizing, worked out the slow way from their definitions.
#
#   Rscript make_passages.R
#
# Every document is spelled out one position at a time, and every position of every coder is paired with every position
# of every other coder. Nothing here is shared with the program: no sweep along the ends, no formula for the sums.
# Definitions: Krippendorff, Mathet, Bouvry and Widloecher (2016), Quality & Quantity, 50(6), 2347-2364.

library(jsonlite)
set.seed(20261226)

# A document is a list: length, and for each coder a data frame of start, end, code (non-overlapping), or NULL if absent.
spell <- function(d, only = NULL, marked = FALSE) lapply(Filter(Negate(is.null), d$coders), function(p) {
  code <- rep(0L, d$length); unit <- -seq_len(d$length)  # each unmarked position is a unit of its own
  for (i in seq_len(nrow(p))) if (is.null(only) || p$code[i] == only) {
    at <- (p$start[i] + 1):p$end[i]
    code[at] <- if (marked || !is.null(only)) 1L else p$code[i]
    unit[at] <- i
  }
  list(code = code, unit = unit)
})

# Observed and expected coincidences of codes, 0 being unmarked, as full matrices.
alpha <- function(docs, k, coding = FALSE) {
  o <- matrix(0, k + 1, k + 1); own <- 0
  for (d in docs) {
    m <- length(d)
    for (i in seq_len(m)) {
      if (!coding) own <- own + sum(outer(d[[i]]$unit, d[[i]]$unit, "=="))
      for (j in seq_len(m)[-i]) {
        a <- d[[i]]; b <- d[[j]]
        use <- if (coding) a$code > 0 & b$code > 0 else rep(TRUE, length(a$code))
        for (x in which(use)) o[a$code[x] + 1, b$code[x] + 1] <- o[a$code[x] + 1, b$code[x] + 1] + 1 / (m - 1)
        if (coding) { u <- a$unit[use]; own <- own + sum(outer(u, u, "==")) / (m - 1) }
      }
    }
  }
  n <- rowSums(o); all <- sum(n)
  if (all == 0) return(NA)
  # Chance pairs any position with any other that is not in the same unit of the same coder.
  e <- outer(n, n) / (all - own / all)
  off <- row(o) != col(o)
  if (sum(e[off]) < 1e-9) return(NA)
  1 - sum(o[off]) / sum(e[off])
}

draw <- function(length, k) {
  at <- 0; out <- data.frame(start = integer(), end = integer(), code = integer())
  repeat {
    start <- at + sample(0:6, 1); end <- start + sample(1:9, 1)
    if (end > length) return(out)
    out[nrow(out) + 1, ] <- c(start, end, sample(k, 1)); at <- end
  }
}
# A second coder who mostly follows the first.
follow <- function(p, length, k) {
  if (nrow(p) == 0) return(p)
  p <- p[runif(nrow(p)) > .15, ]
  if (nrow(p) == 0) return(p)
  p$start <- pmax(p$start + sample(0:2, nrow(p), TRUE), 0)
  p <- p[p$end > p$start, ]
  swap <- runif(nrow(p)) < .2; p$code[swap] <- sample(k, sum(swap), TRUE)
  p
}

cases <- lapply(1:40, function(n) {
  k <- sample(2:4, 1); m <- sample(2:4, 1)
  docs <- lapply(seq_len(sample(1:4, 1)), function(i) {
    length <- sample(20:60, 1); base <- draw(length, k)
    coders <- lapply(seq_len(m), function(c) if (c == 1) base else if (n %% 4 == 0) draw(length, k) else follow(base, length, k))
    if (m > 2 && runif(1) < .3) coders[sample(m, 1)] <- list(NULL)
    list(length = length, coders = coders)
  })
  list(
    coders = m, codes = k,
    documents = lapply(docs, function(d) list(length = d$length, coders = lapply(d$coders, function(p) if (is.null(p)) NULL else unname(lapply(seq_len(nrow(p)), function(i) as.integer(p[i, ])))))),
    overall = alpha(lapply(docs, spell), k),
    marking = alpha(lapply(docs, spell, marked = TRUE), 1),
    coding = alpha(lapply(docs, spell), k, TRUE),
    codes_alone = sapply(seq_len(k), function(c) alpha(lapply(docs, spell, only = c), 1))
  )
})
write_json(cases, "passages.json", digits = NA, auto_unbox = TRUE, null = "null", na = "null")
