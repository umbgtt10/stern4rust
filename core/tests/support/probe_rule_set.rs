// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::echo_rule::EchoRule;
use crate::support::leading_line_rule::LeadingLineRule;
use crate::support::marker_rule::MarkerRule;
use crate::support::stub_rule::StubRule;
use stern4rust::finding::model::manifest_dependency::ManifestDependency;
use stern4rust::readable_source_rule::ReadableSourceRule;
use stern4rust::rule::Rule;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

// The probe tool's rules, in report order: the engine's readable-source, two
// that find nothing, an echo of each thing the runner hands a rule, the marker
// rule --fix mends, and "headed", waiting for a header, last.
pub struct ProbeRuleSet {
    data_traits: Vec<String>,
    workspace: Vec<String>,
}

impl ProbeRuleSet {
    pub fn new(data_traits: Vec<String>, workspace: Vec<String>) -> Self {
        Self {
            data_traits,
            workspace,
        }
    }

    fn joined(values: Vec<String>) -> Option<String> {
        (!values.is_empty()).then(|| values.join(", "))
    }

    fn dependencies(dependencies: &[ManifestDependency]) -> Option<String> {
        Self::joined(
            dependencies
                .iter()
                .map(|dependency| format!("{} ({})", dependency.name(), dependency.section()))
                .collect(),
        )
    }

    fn limits(config: &Config) -> Option<String> {
        (config.max_files_per_directory.is_some() || config.max_subfolders_per_directory.is_some())
            .then(|| {
                format!(
                    "files {:?}, subfolders {:?}",
                    config.max_files_per_directory, config.max_subfolders_per_directory
                )
            })
    }
}

impl RuleSet for ProbeRuleSet {
    fn rules(&self, config: &Config) -> Vec<Box<dyn Rule>> {
        vec![
            Box::new(ReadableSourceRule::new()),
            Box::new(StubRule::new("plain")),
            Box::new(StubRule::new("other")),
            Box::new(EchoRule::new(
                "licence",
                config.manifest_license.clone(),
                Some("needs a licence"),
            )),
            Box::new(EchoRule::new(
                "declared",
                Self::dependencies(&config.declared_dependencies),
                None,
            )),
            Box::new(EchoRule::new(
                "workspace-dependencies",
                config
                    .workspace_dependencies
                    .as_deref()
                    .and_then(Self::dependencies),
                None,
            )),
            Box::new(EchoRule::new("limits", Self::limits(config), None)),
            Box::new(EchoRule::new(
                "package-root",
                Some(config.package_root.clone()),
                None,
            )),
            Box::new(EchoRule::new(
                "workspace",
                Self::joined(self.workspace.clone()),
                None,
            )),
            Box::new(EchoRule::new(
                "data-traits",
                Self::joined(self.data_traits.clone()),
                None,
            )),
            Box::new(MarkerRule),
            Box::new(LeadingLineRule::new(config)),
        ]
    }
}
