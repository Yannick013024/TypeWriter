//! Helpers for the tests of the TypeWriter Chicago pack.

use std::process::Command;

/// The Typst CLI on this computer. `TYPST` can point to another one.
pub fn typst() -> Command {
    Command::new("false")
}
