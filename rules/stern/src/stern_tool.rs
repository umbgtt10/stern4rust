// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use crate::leading_constants_rewriter::LeadingConstantsRewriter;
use crate::ordered_impl_functions_rewriter::OrderedImplFunctionsRewriter;
use crate::rules::source::header_rule::HeaderRule;
use crate::stern_rule_set::SternRuleSet;
use stern4rust::finding::model::name_readers::NameReaders;
use stern4rust::finding::parsing::read_names::ReadNames;
use stern4rust::rule_set::RuleSet;
use stern4rust::settings::config::Config;
use stern4rust::settings::run_failure::RunFailure;
use stern4rust::settings::setting::Setting;
use stern4rust::source::source_file::SourceFile;
use stern4rust::source_rewriter::SourceRewriter;
use stern4rust::tool::Tool;

// stern4rust: the shape and the style of a workspace.
//
// What it works out from the workspace is read once per run, over every
// member: the names each file reads, so that a constant only a sibling crate
// reads is shared all the same.
#[derive(Debug, Clone, Copy)]
pub struct SternTool {
    version: &'static str,
}

impl SternTool {
    pub const BASELINE_FILE: &'static str = "stern4rust-baseline.json";
    pub const CONFIG_FILE: &'static str = "stern4rust.toml";
    pub const NAME: &'static str = "stern4rust";

    // The version is its command's, given by the command that runs it: the
    // engine's own would name the engine's release, not the tool's.
    pub fn new(version: &'static str) -> Self {
        Self { version }
    }
}

impl Tool for SternTool {
    fn baseline_file(&self) -> &'static str {
        Self::BASELINE_FILE
    }

    fn config_file(&self) -> &'static str {
        Self::CONFIG_FILE
    }

    fn name(&self) -> &'static str {
        Self::NAME
    }

    // The order a file is handed through them.
    fn rewriters(&self) -> Vec<Box<dyn SourceRewriter>> {
        vec![
            Box::new(LeadingConstantsRewriter::new()),
            Box::new(OrderedImplFunctionsRewriter::new()),
        ]
    }

    fn rule_set(&self, workspace: &[SourceFile], _config: &Config) -> Box<dyn RuleSet> {
        Box::new(SternRuleSet::new(NameReaders::new(ReadNames::index(
            workspace,
        ))))
    }

    fn settings(&self) -> Vec<Setting> {
        vec![
            Setting::HeaderFile,
            Setting::MaxFilesPerDirectory,
            Setting::MaxSubfoldersPerDirectory,
        ]
    }

    // Asking for the header rule without a header file is an error rather than
    // an empty run, which would look exactly like a run that worked.
    fn validate(&self, config: &Config) -> Result<(), RunFailure> {
        if config.selection.selects_explicitly(HeaderRule::NAME)
            && config.expected_header.is_empty()
        {
            return Err(RunFailure::HeaderWithoutFile(HeaderRule::NAME));
        }
        Ok(())
    }

    fn version(&self) -> &'static str {
        self.version
    }
}
