// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use crate::finding::model::name_readers::NameReaders;
use crate::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use crate::finding::parsing::dependencies::value_markers::ValueMarkers;
use crate::finding::parsing::read_names::ReadNames;
use crate::leading_constants_rewriter::LeadingConstantsRewriter;
use crate::ordered_impl_functions_rewriter::OrderedImplFunctionsRewriter;
use crate::rules::house_rule_set::HouseRuleSet;
use crate::rules::source::header_rule::HeaderRule;
use crate::run_failure::RunFailure;
use crate::settings::config::Config;
use crate::source_file::SourceFile;
use crate::source_rewriter::SourceRewriter;
use crate::test_file_rewriter::TestFileRewriter;
use crate::traits::rule_set::RuleSet;
use crate::traits::tool::Tool;

// stern4rust: every house rule, judged by one command.
//
// What it works out from the workspace is read once per run, over every
// member: the names each file reads, the traits that mark a type as data, and
// the types that hold a dependency. Each package's rules then take their share.
#[derive(Debug, Clone, Copy, Default)]
pub struct HouseRules;

impl HouseRules {
    pub const BASELINE_FILE: &'static str = "stern4rust-baseline.json";
    pub const CONFIG_FILE: &'static str = "stern4rust.toml";
    pub const NAME: &'static str = "stern4rust";

    pub fn new() -> Self {
        Self
    }
}

impl Tool for HouseRules {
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
            Box::new(TestFileRewriter::new()),
            Box::new(LeadingConstantsRewriter::new()),
            Box::new(OrderedImplFunctionsRewriter::new()),
        ]
    }

    fn rule_set(&self, workspace: &[SourceFile], config: &Config) -> Box<dyn RuleSet> {
        let markers = ValueMarkers::of(workspace).with_data(&config.data_traits);
        let holders = DependencyHolders::of(workspace, &markers);
        Box::new(HouseRuleSet::new(
            NameReaders::new(ReadNames::index(workspace)),
            markers,
            holders,
        ))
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
}
