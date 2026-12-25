// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use stern4rust::reporting::offence::Offence;
use stern4rust::reporting::rule_explanation::RuleExplanation;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;

// "ordering": a file holding the marker `MISORDERED` breaks it, and
// `MarkerRewriter` mends it -- a rule and its fixer, as small as they come.
pub struct MarkerRule;

impl MarkerRule {
    pub const MARKER: &'static str = "MISORDERED";
    pub const NAME: &'static str = "ordering";
}

impl Rule for MarkerRule {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn check(&self, file: &SourceFile) -> Vec<Offence> {
        if !file.contents().contains(Self::MARKER) {
            return Vec::new();
        }
        vec![Offence::new(
            file.relative_path(),
            1,
            Self::NAME,
            String::from("holds the marker"),
            String::from("run --fix"),
        )]
    }

    fn check_workspace(&self, _files: &[SourceFile]) -> Vec<Offence> {
        Vec::new()
    }

    fn is_configured(&self) -> bool {
        true
    }

    fn requirement(&self) -> Option<&'static str> {
        None
    }

    fn explanation(&self) -> RuleExplanation {
        RuleExplanation {
            name: Self::NAME,
            summary: "no file holds the marker",
            breaks: "MISORDERED",
            instead: "ORDERED",
        }
    }
}
