// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::rule_set::RuleSet;
use crate::settings::config::Config;
use crate::settings::run_failure::RunFailure;
use crate::settings::setting::Setting;
use crate::source::source_file::SourceFile;
use crate::source_rewriter::SourceRewriter;

// One command over the engine: what it is called and its version, the files it
// reads and writes beside a manifest, the settings only it reads, the fixers
// --fix hands a file through, what a run must have before it starts, and the
// rules it judges with. The runner, the reports
// and the shell take every one of these from here, so two commands built on the
// one engine differ in nothing else.
//
// The rule set is built from the workspace because some rules judge a file by
// what the rest of the workspace declares or reads: a marker trait one member
// declares, a constant only another member reads. What a tool works out from
// the workspace is its own business, and the engine never looks inside it.
pub trait Tool {
    fn baseline_file(&self) -> &'static str;

    fn config_file(&self) -> &'static str;

    fn name(&self) -> &'static str;

    fn rewriters(&self) -> Vec<Box<dyn SourceRewriter>>;

    fn rule_set(&self, workspace: &[SourceFile], config: &Config) -> Box<dyn RuleSet>;

    fn settings(&self) -> Vec<Setting>;

    fn validate(&self, config: &Config) -> Result<(), RunFailure>;

    fn version(&self) -> &'static str;
}
