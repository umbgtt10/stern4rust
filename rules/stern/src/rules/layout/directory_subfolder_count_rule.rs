// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::format;
use alloc::vec::Vec;

use crate::finding::model::package_tree::PackageTree;
use crate::rules::layout::directory_label::DirectoryLabel;
use stern4rust::reporting::offence::Offence;
use stern4rust::reporting::rule_explanation::RuleExplanation;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;
use stern4rust::source::source_path::SourcePath;

// A directory holds a number of subfolders a reader can hold in their head.
//
// The counterweight to `directory-file-count`. That rule creates folders; this
// one stops the creating from being the answer to everything, because a
// directory with twenty subfolders is exactly as unreadable as one with a
// hundred files and looks tidier while being worse.
//
// It is checked at every level rather than only at the root, so pushing the
// sprawl one directory down does not escape it.
//
// Measured across eight repositories at the time it was written it finds
// **nothing**: the deepest tree is two levels and no directory has more than one
// subfolder. That is stated plainly because a rule that has never fired has not
// yet earned the reader's trust, and this one is a guard against a shape the
// family has not reached rather than a description of a problem it has.
pub struct DirectorySubfolderCountRule {
    limit: usize,
}

impl DirectorySubfolderCountRule {
    pub const DEFAULT_LIMIT: usize = 5;

    pub fn new(limit: usize) -> Self {
        Self { limit }
    }

    fn offence(&self, tree: &PackageTree, directory: &SourcePath, found: usize) -> Offence {
        let subject = DirectoryLabel::of(directory);
        let carrier = tree
            .registries_in(directory)
            .first()
            .map(|path| DirectoryLabel::of(path))
            .unwrap_or_else(|| subject.clone());
        Offence::new(
            &carrier,
            1,
            self.name(),
            format!(
                "{subject} holds {found} subfolders, more than the {} a directory may hold",
                self.limit
            ),
            format!(
                "group the subfolders of {subject} so that no directory holds more than {}",
                self.limit
            ),
        )
        .with_subject(&subject)
    }
}

impl Default for DirectorySubfolderCountRule {
    fn default() -> Self {
        Self::new(Self::DEFAULT_LIMIT)
    }
}

impl Rule for DirectorySubfolderCountRule {
    fn name(&self) -> &'static str {
        "directory-subfolder-count"
    }

    fn check(&self, _file: &SourceFile) -> Vec<Offence> {
        Vec::new()
    }

    fn check_workspace(&self, files: &[SourceFile]) -> Vec<Offence> {
        let tree = PackageTree::of(files);
        tree.directories()
            .iter()
            .filter_map(|directory| {
                let found = tree.subdirectories_of(directory).len();
                (found > self.limit).then(|| self.offence(&tree, directory, found))
            })
            .collect()
    }

    fn requirement(&self) -> Option<&'static str> {
        None
    }

    fn is_configured(&self) -> bool {
        true
    }

    fn explanation(&self) -> RuleExplanation {
        RuleExplanation {
            name: self.name(),
            summary: "A directory holds a number of subfolders a reader can hold in their head.",
            breaks: "src/  -- 9 subfolders",
            instead: "src/  -- 4 subfolders, each grouping the rest",
        }
    }
}
