// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use stern4rust::reporting::offence::Offence;
use stern4rust::reporting::rule_explanation::RuleExplanation;
use stern4rust::rule::Rule;
use stern4rust::settings::config::Config;
use stern4rust::source::source_file::SourceFile;

// "headed": every file opens with the header's first line. Waiting for a
// header as the header rule does, so a run without one leaves it out.
pub struct LeadingLineRule {
    header: Vec<String>,
}

impl LeadingLineRule {
    pub const NAME: &'static str = "headed";

    pub fn new(config: &Config) -> Self {
        Self {
            header: config.expected_header.clone(),
        }
    }
}

impl Rule for LeadingLineRule {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn check(&self, file: &SourceFile) -> Vec<Offence> {
        let contents = file.contents();
        let first = contents.lines().next().unwrap_or_default();
        if self.header.first().is_some_and(|line| line == first) {
            return Vec::new();
        }
        vec![Offence::new(
            file.relative_path(),
            1,
            Self::NAME,
            String::from("does not open with the header"),
            String::from("open with the header"),
        )]
    }

    fn check_workspace(&self, _files: &[SourceFile]) -> Vec<Offence> {
        Vec::new()
    }

    fn is_configured(&self) -> bool {
        !self.header.is_empty()
    }

    fn requirement(&self) -> Option<&'static str> {
        Some("needs --header-file")
    }

    fn explanation(&self) -> RuleExplanation {
        RuleExplanation {
            name: Self::NAME,
            summary: "every file opens with the header",
            breaks: "pub fn f() {}",
            instead: "// H",
        }
    }
}
