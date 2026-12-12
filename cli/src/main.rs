// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::env::args;
use std::process::exit;

use stern4rust::rules::house_rules::HouseRules;
use stern4rust::traits::tool::Tool;
use stern4rust_cli::invocation::entry_point::EntryPoint;

// The only place that turns a verdict into an exit code. A failure to run is an
// Err, which reaches the shell as 1; a broken rule is a successful run with a
// finding, which is 2. Collapsing the two would make "I could not read your
// code" indistinguishable from "your code is fine".
fn main() {
    let tool = HouseRules::new();
    match EntryPoint::new(&tool).run(args()) {
        Ok(outcome) => exit(outcome.exit_code()),
        Err(error) => {
            eprintln!("{}: {error:#}", tool.name());
            exit(1);
        }
    }
}
