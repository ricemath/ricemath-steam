# Given the R page r/README.md, when its example programs run in order in one new environment, then none stops.
# An example program is an R code block whose first line is library(ricemathsteam).
# Installation commands (sh blocks) and blocks that only show a call are not run.
test_that("the examples of the R page run in order", {
  readme <- file.path("..", "..", "README.md")
  expect_true(file.exists(readme), info = "r/README.md is missing")
  if (!file.exists(readme)) return(invisible())

  lines <- readLines(readme, encoding = "UTF-8", warn = FALSE)
  opens <- which(lines == "```r")
  examples <- list()
  for (start in opens) {
    rest <- lines[seq.int(start + 1L, length(lines))]
    close <- which(rest == "```")[1L]
    if (is.na(close)) next
    code <- rest[seq_len(close - 1L)]
    if (length(code) > 0L && identical(code[[1L]], "library(ricemathsteam)")) {
      examples[[length(examples) + 1L]] <- code
    }
  }
  expect_gt(length(examples), 0L)

  env <- new.env(parent = globalenv())
  failures <- character(0)
  for (i in seq_along(examples)) {
    problem <- tryCatch(
      {
        for (expr in parse(text = examples[[i]], keep.source = FALSE)) {
          eval(expr, envir = env)
        }
        NULL
      },
      error = function(e) conditionMessage(e)
    )
    if (!is.null(problem)) {
      failures <- c(failures, sprintf("example %d stopped: %s", i, problem))
    }
  }
  expect_identical(failures, character(0))
})
