// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use crate::shuck_rule_set::ShuckRuleSet;
use crate::test_file_rewriter::TestFileRewriter;
use stern4rust::rule_set::RuleSet;
use stern4rust::settings::config::Config;
use stern4rust::settings::run_failure::RunFailure;
use stern4rust::settings::setting::Setting;
use stern4rust::source::source_file::SourceFile;
use stern4rust::source_rewriter::SourceRewriter;
use stern4rust::tool::Tool;

// shuck4rust: the tests of a workspace and their reach -- how each test is
// written, and what calls each public item.
//
// Its rules judge one package at a time, so it works nothing out from the rest
// of the workspace, and it reads no setting of its own.
#[derive(Debug, Clone, Copy)]
pub struct ShuckTool {
    version: &'static str,
}

impl ShuckTool {
    pub const BASELINE_FILE: &'static str = "shuck4rust-baseline.json";
    pub const CONFIG_FILE: &'static str = "shuck4rust.toml";
    pub const NAME: &'static str = "shuck4rust";

    // The version is its command's, given by the command that runs it: the
    // engine's own would name the engine's release, not the tool's.
    pub fn new(version: &'static str) -> Self {
        Self { version }
    }
}

impl Tool for ShuckTool {
    fn baseline_file(&self) -> &'static str {
        Self::BASELINE_FILE
    }

    fn config_file(&self) -> &'static str {
        Self::CONFIG_FILE
    }

    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn rewriters(&self) -> Vec<Box<dyn SourceRewriter>> {
        vec![Box::new(TestFileRewriter::new())]
    }

    fn rule_set(&self, _workspace: &[SourceFile], _config: &Config) -> Box<dyn RuleSet> {
        Box::new(ShuckRuleSet::new())
    }

    fn settings(&self) -> Vec<Setting> {
        Vec::new()
    }

    fn validate(&self, _config: &Config) -> Result<(), RunFailure> {
        Ok(())
    }

    fn version(&self) -> &'static str {
        self.version
    }
}
