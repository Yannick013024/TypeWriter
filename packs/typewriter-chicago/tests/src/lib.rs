//! Helpers for the tests of the TypeWriter Chicago pack.

use std::env;
use std::process::Command;

/// The Typst CLI on this computer. `TYPST` can point to another one.
pub fn typst() -> Command {
    Command::new(env::var_os("TYPST").unwrap_or_else(|| "typst".into()))
}
