// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use crate::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use crate::finding::parsing::dependencies::value_markers::ValueMarkers;
use crate::grout_rule_set::GroutRuleSet;
use stern4rust::finding::model::name_readers::NameReaders;
use stern4rust::finding::parsing::read_names::ReadNames;
use stern4rust::run_failure::RunFailure;
use stern4rust::settings::config::Config;
use stern4rust::settings::setting::Setting;
use stern4rust::source_file::SourceFile;
use stern4rust::source_rewriter::SourceRewriter;
use stern4rust::traits::rule_set::RuleSet;
use stern4rust::traits::tool::Tool;

// grout4rust: the design of a workspace -- how a dependency comes in, and what
// a type lets out.
//
// What it works out from the workspace is read once per run, over every
// member: the traits that mark a type as data, the configuration's data traits
// among them; the types that hold a dependency; and the names each file reads.
// Each package's rules then take their share.
#[derive(Debug, Clone, Copy)]
pub struct GroutTool {
    version: &'static str,
}

impl GroutTool {
    pub const BASELINE_FILE: &'static str = "grout4rust-baseline.json";
    pub const CONFIG_FILE: &'static str = "grout4rust.toml";
    pub const NAME: &'static str = "grout4rust";

    // The version is its command's, given by the command that runs it: the
    // engine's own would name the engine's release, not the tool's.
    pub fn new(version: &'static str) -> Self {
        Self { version }
    }
}

impl Tool for GroutTool {
    fn baseline_file(&self) -> &'static str {
        Self::BASELINE_FILE
    }

    fn config_file(&self) -> &'static str {
        Self::CONFIG_FILE
    }

    fn name(&self) -> &'static str {
        Self::NAME
    }

    // Nothing it judges is mended mechanically: a dependency moved into a
    // constructor is a design decision.
    fn rewriters(&self) -> Vec<Box<dyn SourceRewriter>> {
        Vec::new()
    }

    fn rule_set(&self, workspace: &[SourceFile], config: &Config) -> Box<dyn RuleSet> {
        let markers = ValueMarkers::of(workspace).with_data(&config.data_traits);
        let holders = DependencyHolders::of(workspace, &markers);
        Box::new(GroutRuleSet::new(
            holders,
            NameReaders::new(ReadNames::index(workspace)),
            markers,
        ))
    }

    fn settings(&self) -> Vec<Setting> {
        vec![Setting::DataTraits]
    }

    fn validate(&self, _config: &Config) -> Result<(), RunFailure> {
        Ok(())
    }

    fn version(&self) -> &'static str {
        self.version
    }
}
