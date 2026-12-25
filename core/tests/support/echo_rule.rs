// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use stern4rust::reporting::offence::Offence;
use stern4rust::reporting::rule_explanation::RuleExplanation;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;

// A rule that reports what the run handed it: one offence a package, its
// description the value, or nothing where it was handed nothing. What reaches a
// rule is the runner's to decide; what a rule makes of it is its own tool's to
// test. A rule stating a requirement waits for its value, as a real one waits
// for a licence.
pub struct EchoRule {
    name: &'static str,
    requirement: Option<&'static str>,
    value: Option<String>,
}

impl EchoRule {
    pub fn new(
        name: &'static str,
        value: Option<String>,
        requirement: Option<&'static str>,
    ) -> Self {
        Self {
            name,
            requirement,
            value,
        }
    }
}

impl Rule for EchoRule {
    fn name(&self) -> &'static str {
        self.name
    }

    fn check(&self, _file: &SourceFile) -> Vec<Offence> {
        Vec::new()
    }

    fn check_workspace(&self, _files: &[SourceFile]) -> Vec<Offence> {
        self.value
            .iter()
            .map(|value| {
                Offence::new(
                    "Cargo.toml",
                    1,
                    self.name,
                    value.clone(),
                    String::from("nothing to fix"),
                )
            })
            .collect()
    }

    fn is_configured(&self) -> bool {
        self.requirement.is_none() || self.value.is_some()
    }

    fn requirement(&self) -> Option<&'static str> {
        self.requirement
    }

    fn explanation(&self) -> RuleExplanation {
        RuleExplanation {
            name: self.name,
            summary: "echoes what the run handed it",
            breaks: "anything handed",
            instead: "nothing handed",
        }
    }
}
