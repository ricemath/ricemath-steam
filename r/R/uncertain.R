# Uncertain scalar inputs. A measured object is an S3 object whose class is "uncertain" or
# "measured" and which has the accessors nominal_value(x) and std_dev(x); covariance(x, y) is
# optional. No package is imported: the accessors are looked up in the global search path.
# This file is used only after the plain path meets an argument that is not a plain number.

measured_classes <- c("uncertain", "measured")
no_uncertain_functions <- c("region_of", "region_of_f32")

is_measured <- function(x) is.object(x) && inherits(x, measured_classes)

accessor <- function(fn) get0(fn, envir = globalenv(), mode = "function", inherits = TRUE)

has_measured <- function(args) {
  for (a in args) {
    if (is_measured(a) || (is.list(a) && any(vapply(a, is_measured, logical(1L))))) {
      return(TRUE)
    }
  }
  FALSE
}

type_error <- function(message) {
  stop(structure(class = c("ricemathsteam_type_error", "error", "condition"),
                 list(message = message, call = NULL)))
}

std_dev_error <- function(name, input, value) {
  stop(structure(class = c("ricemathsteam_error", "error", "condition"),
                 list(message = paste0(name, ": std_dev of ", input,
                                       " must be finite and not negative (got ",
                                       format(value), ")"),
                      call = NULL, status = 7L, kind = "invalid_std_dev",
                      field = input, position = NA_integer_)))
}

read_number <- function(fn, x, what, name, input) {
  f <- accessor(fn)
  if (is.null(f)) {
    type_error(paste0(name, ": argument ", input, " has no ", fn, "() accessor for its ", what))
  }
  value <- f(x)
  if (!is.numeric(value) || length(value) != 1L) {
    type_error(paste0(name, ": ", what, " of argument ", input, " must be one number"))
  }
  as.numeric(value)
}

correlation_matrix <- function(args, stds, measured) {
  n <- length(args)
  corr <- diag(1, n)
  found <- FALSE
  covariance <- accessor("covariance")
  for (i in seq_len(n - 1L)) {
    for (j in seq(i + 1L, n)) {
      if (!(measured[i] && measured[j]) || stds[i] == 0 || stds[j] == 0) next
      rho <- if (identical(args[[i]], args[[j]])) {
        1
      } else if (is.null(covariance)) {
        NA_real_
      } else {
        tryCatch(as.numeric(covariance(args[[i]], args[[j]])), error = function(e) NA_real_)
      }
      if (!identical(rho, 1) && !is.na(rho)) rho <- rho / (stds[i] * stds[j])
      if (!is.na(rho) && rho != 0) {
        corr[i, j] <- corr[j, i] <- rho
        found <- TRUE
      }
    }
  }
  if (found) as.numeric(t(corr)) else NULL
}

near_limit_warning <- function(name, field, text, input) {
  suffix <- if (is.na(input)) "" else paste0(" (input ", input, ")")
  warning(structure(class = c("near_limit", "ricemathsteam_near_limit", "warning", "condition"),
                    list(message = paste0(name, if (nzchar(field)) paste0(".", field), ": ",
                                          text, suffix),
                         call = NULL, input = input)))
}

# Run the C propagation for arguments of which at least one is an uncertain object.
call_uncertain <- function(name, args) {
  if (name %in% no_uncertain_functions) {
    type_error(paste0(name, ": uncertain arguments are not supported"))
  }
  base <- sub("_f32$", "", name)
  params <- names(formals(get(base, envir = environment(call_uncertain))))
  n <- length(args)
  nominals <- numeric(n)
  stds <- numeric(n)
  measured <- logical(n)
  for (i in seq_len(n)) {
    a <- args[[i]]
    if (is_measured(a)) {
      if (length(a) != 1L && !is.list(a)) {
        type_error(paste0(name, ": argument ", params[i],
                          ": batch arrays with uncertain elements are not supported; pass one scalar per call"))
      }
      measured[i] <- TRUE
      nominals[i] <- read_number("nominal_value", a, "nominal value", name, params[i])
      stds[i] <- read_number("std_dev", a, "std_dev", name, params[i])
      if (!is.finite(stds[i]) || stds[i] < 0) std_dev_error(name, params[i], stds[i])
    } else if (is.numeric(a) && length(a) == 1L) {
      nominals[i] <- as.numeric(a)
    } else if (is.list(a) || (is.numeric(a) && length(a) != 1L)) {
      type_error(paste0(name, ": argument ", params[i],
                        ": batch arrays with uncertain elements are not supported; pass one scalar per call"))
    } else {
      type_error(paste0(name, ": argument ", params[i],
                        " must be one number or an uncertain object"))
    }
  }
  res <- .Call(rm_propagate, name, nominals, stds, correlation_matrix(args, stds, measured))
  if (res$status != 0L) {
    if (bitwAnd(res$status, 255L) == 7L) {
      position <- res$status %/% 256L
      input <- if (position >= 1L && position <= n) params[position] else res$field
      std_dev_error(name, input, NaN)
    }
    stop(steam_error(res, name))
  }
  m <- length(res$values)
  fields <- if (m == 10L) state_names else rep("", m)
  out <- vector("list", m)
  reasons <- character(0)
  for (k in seq_len(m)) {
    note <- res$notes[k]
    kind <- bitwAnd(note, 255L)
    position <- note %/% 256L
    input <- if (position >= 1L && position <= n) params[position] else NA_character_
    if (kind == 2L) {
      out[[k]] <- NA_real_
      reasons[[if (nzchar(fields[k])) fields[k] else "value"]] <- res$texts[k]
      next
    }
    if (kind == 1L) near_limit_warning(name, fields[k], res$texts[k], input)
    total <- res$values[k]
    added <- FALSE
    for (i in which(measured)) {
      g <- res$grad[(k - 1L) * n + i]
      if (g != 0 || (!added && i == max(which(measured)))) {
        total <- total + g * (args[[i]] - nominals[i])
        added <- TRUE
      }
    }
    out[[k]] <- total
  }
  if (m == 1L) {
    result <- out[[1L]]
    if (length(reasons)) attr(result, "unavailable") <- reasons
    return(result)
  }
  structure(out, unavailable = reasons, class = "ricemathsteam_uncertain")
}

print.ricemathsteam_uncertain <- function(x, ...) {
  unavailable <- attr(x, "unavailable")
  y <- unclass(x)
  attr(y, "unavailable") <- NULL
  print(y, ...)
  for (field in names(unavailable)) {
    cat("unavailable: ", field, ": ", unavailable[[field]], "\n", sep = "")
  }
  invisible(x)
}
