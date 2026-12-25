// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use stern4rust::reporting::offence::Offence;
use stern4rust::reporting::rule_explanation::RuleExplanation;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;

// A rule that finds nothing, configured or waiting for what it needs: what a
// catalog makes of a rule set does not depend on what any rule finds.
pub struct StubRule {
    configured: bool,
    name: &'static str,
    requirement: Option<&'static str>,
}

impl StubRule {
    pub fn new(name: &'static str) -> Self {
        Self {
            configured: true,
            name,
            requirement: None,
        }
    }

    pub fn needing(name: &'static str, requirement: &'static str, configured: bool) -> Self {
        Self {
            configured,
            name,
            requirement: Some(requirement),
        }
    }
}

impl Rule for StubRule {
    fn name(&self) -> &'static str {
        self.name
    }

    fn check(&self, _file: &SourceFile) -> Vec<Offence> {
        Vec::new()
    }

    fn check_workspace(&self, _files: &[SourceFile]) -> Vec<Offence> {
        Vec::new()
    }

    fn is_configured(&self) -> bool {
        self.configured
    }

    fn requirement(&self) -> Option<&'static str> {
        self.requirement
    }

    fn explanation(&self) -> RuleExplanation {
        RuleExplanation {
            name: self.name,
            summary: "a stub",
            breaks: "before",
            instead: "after",
        }
    }
}
