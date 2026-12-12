// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A setting only one tool reads. Every tool reads the rest -- the baseline, the
// threshold, the rules, the skips, the exclusions and the package sections --
// so only these are owned.
//
// A setting written in a tool's file that the tool does not read is refused
// rather than ignored: a key that silently did nothing would look exactly like
// one that worked, and each was read by stern4rust alone until the split moved
// it. The refusal names the tool that reads it, which is all a reader needs to
// move it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Setting {
    DataTraits,
    HeaderFile,
    MaxFilesPerDirectory,
    MaxSubfoldersPerDirectory,
}

impl Setting {
    // In the order the variants are declared, each written as a config file
    // writes it.
    const KEYS: [&'static str; 4] = [
        "data-traits",
        "header-file",
        "max-files-per-directory",
        "max-subfolders-per-directory",
    ];

    // What to pass for the rule a setting enables when a run would otherwise
    // check nothing; only the header file stands between a tool and a rule.
    pub fn enabling(&self) -> Option<&'static str> {
        match self {
            Self::HeaderFile => Some("pass --header-file to enable the header rule"),
            Self::DataTraits | Self::MaxFilesPerDirectory | Self::MaxSubfoldersPerDirectory => None,
        }
    }

    pub fn key(&self) -> &'static str {
        Self::KEYS[*self as usize]
    }

    pub fn owner(&self) -> &'static str {
        match self {
            Self::DataTraits => "grout4rust",
            Self::HeaderFile | Self::MaxFilesPerDirectory | Self::MaxSubfoldersPerDirectory => {
                "stern4rust"
            }
        }
    }
}
