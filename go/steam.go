package steam

// Version is the version of the Rust crate this package ports.
const Version = "0.1.1"

// Float permits float32, float64, and types with either underlying type.
type Float interface{ ~float32 | ~float64 }
