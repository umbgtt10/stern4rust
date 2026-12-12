// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::env::args;
use std::process::exit;

use stern4rust::rules::stern_tool::SternTool;
use stern4rust_cli::invocation::entry_point::EntryPoint;

// The only place that turns a verdict into the process's exit code; the shell
// decides which code each verdict is.
fn main() {
    exit(EntryPoint::new(&SternTool::new(env!("CARGO_PKG_VERSION"))).exit_code(args()));
}
