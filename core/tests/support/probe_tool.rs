// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::leading_line_rule::LeadingLineRule;
use crate::support::marker_rewriter::MarkerRewriter;
use crate::support::probe_rule_set::ProbeRuleSet;
use stern4rust::rule_set::RuleSet;
use stern4rust::settings::config::Config;
use stern4rust::settings::run_failure::RunFailure;
use stern4rust::settings::setting::Setting;
use stern4rust::source::source_file::SourceFile;
use stern4rust::source_rewriter::SourceRewriter;
use stern4rust::tool::Tool;

// A tool whose rules report what the runner handed them, so the runner's tests
// judge the runner and nothing else: which files it reads, which settings it
// takes from where, what it hands each package, what it refuses. It reads the
// settings it is given, as a real tool reads its own.
pub struct ProbeTool {
    settings: Vec<Setting>,
}

impl ProbeTool {
    pub fn new(settings: Vec<Setting>) -> Self {
        Self { settings }
    }
}

impl Tool for ProbeTool {
    fn baseline_file(&self) -> &'static str {
        "probe4rust-baseline.json"
    }

    fn config_file(&self) -> &'static str {
        "probe4rust.toml"
    }

    fn name(&self) -> &'static str {
        "probe4rust"
    }

    fn rewriters(&self) -> Vec<Box<dyn SourceRewriter>> {
        vec![Box::new(MarkerRewriter)]
    }

    fn rule_set(&self, workspace: &[SourceFile], config: &Config) -> Box<dyn RuleSet> {
        Box::new(ProbeRuleSet::new(
            config.data_traits.clone(),
            workspace
                .iter()
                .map(|file| file.relative_path().to_string())
                .collect(),
        ))
    }

    fn settings(&self) -> Vec<Setting> {
        self.settings.clone()
    }

    fn validate(&self, config: &Config) -> Result<(), RunFailure> {
        if config.selection.selects_explicitly(LeadingLineRule::NAME)
            && config.expected_header.is_empty()
        {
            return Err(RunFailure::HeaderWithoutFile(LeadingLineRule::NAME));
        }
        Ok(())
    }

    fn version(&self) -> &'static str {
        "0.0.0"
    }
}
