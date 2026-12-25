// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::marker_rule::MarkerRule;
use stern4rust::source::source_file::SourceFile;
use stern4rust::source_rewriter::SourceRewriter;

pub struct MarkerRewriter;

impl SourceRewriter for MarkerRewriter {
    fn rule(&self) -> &'static str {
        MarkerRule::NAME
    }

    fn rewrite(&self, file: &SourceFile) -> Option<String> {
        let contents = file.contents();
        contents
            .contains(MarkerRule::MARKER)
            .then(|| contents.replace(MarkerRule::MARKER, "ORDERED"))
    }
}
