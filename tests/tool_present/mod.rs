//! Helper for tests that start another program.

#[path = "../outside_program/mod.rs"]
mod outside_program;

pub(crate) use outside_program::tool_present;
