// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;

use crate::rules::layout::directory_file_count_rule::DirectoryFileCountRule;
use crate::rules::layout::directory_subfolder_count_rule::DirectorySubfolderCountRule;
use crate::rules::layout::module_registry_rule::ModuleRegistryRule;
use crate::rules::layout::paired_test_file_rule::PairedTestFileRule;
use crate::rules::layout::registry_completeness_rule::RegistryCompletenessRule;
use crate::rules::layout::test_file_name_postfix_rule::TestFileNamePostfixRule;
use crate::rules::layout::tests_layout_rule::TestsLayoutRule;
use crate::rules::manifest::distinct_dev_dependencies_rule::DistinctDevDependenciesRule;
use crate::rules::manifest::spdx_matches_manifest_rule::SpdxMatchesManifestRule;
use crate::rules::manifest::workspace_dependencies_rule::WorkspaceDependenciesRule;
use crate::rules::source::declared_by_name_rule::DeclaredByNameRule;
use crate::rules::source::distinct_tuple_elements_rule::DistinctTupleElementsRule;
use crate::rules::source::header_rule::HeaderRule;
use crate::rules::source::imported_paths_rule::ImportedPathsRule;
use crate::rules::source::leading_constants_rule::LeadingConstantsRule;
use crate::rules::source::named_subject_rule::NamedSubjectRule;
use crate::rules::source::ordered_impl_functions_rule::OrderedImplFunctionsRule;
use crate::rules::source::ordered_imports_rule::OrderedImportsRule;
use crate::rules::source::shared_constants_rule::SharedConstantsRule;
use crate::rules::source::test_free_source_rule::TestFreeSourceRule;
use stern4rust::finding::model::manifest_dependency::ManifestDependency;
use stern4rust::finding::model::name_readers::NameReaders;
use stern4rust::readable_source_rule::ReadableSourceRule;
use stern4rust::rule::Rule;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

// stern4rust's rules, in report order: the shape and the style of a workspace --
// its layout, its manifests, its headers and how its source reads.
//
// readable-source comes first because it is the one rule whose failure
// explains every other rule's silence on the same file. The header rule is
// built here even without a header, so that it can still name itself -- it
// answers `is_configured` with false and the catalog drops it.
pub struct SternRuleSet {
    name_readers: NameReaders,
}

impl SternRuleSet {
    pub fn new(name_readers: NameReaders) -> Self {
        Self { name_readers }
    }
}

impl RuleSet for SternRuleSet {
    fn rules(&self, config: &Config) -> Vec<Box<dyn Rule>> {
        let readers = self.name_readers.in_package(&config.package_root);
        vec![
            Box::new(ReadableSourceRule::new()),
            Box::new(DeclaredByNameRule::new()),
            Box::new(DirectoryFileCountRule::new(
                config
                    .max_files_per_directory
                    .unwrap_or(DirectoryFileCountRule::DEFAULT_LIMIT),
            )),
            Box::new(DirectorySubfolderCountRule::new(
                config
                    .max_subfolders_per_directory
                    .unwrap_or(DirectorySubfolderCountRule::DEFAULT_LIMIT),
            )),
            Box::new(DistinctDevDependenciesRule::new(
                config.declared_dependencies.clone(),
            )),
            Box::new(DistinctTupleElementsRule::new()),
            Box::new(ImportedPathsRule::new()),
            Box::new(LeadingConstantsRule::new()),
            Box::new(ModuleRegistryRule::new()),
            Box::new(NamedSubjectRule::new()),
            Box::new(OrderedImplFunctionsRule::new()),
            Box::new(OrderedImportsRule::new()),
            Box::new(PairedTestFileRule::new()),
            Box::new(RegistryCompletenessRule::new()),
            Box::new(SharedConstantsRule::new(readers)),
            Box::new(SpdxMatchesManifestRule::new(
                config.manifest_license.as_deref().map(str::to_string),
            )),
            Box::new(TestFileNamePostfixRule::new()),
            Box::new(TestFreeSourceRule::new()),
            Box::new(TestsLayoutRule::new()),
            Box::new(WorkspaceDependenciesRule::new(
                config
                    .workspace_dependencies
                    .as_deref()
                    .map(<[ManifestDependency]>::to_vec),
            )),
            Box::new(HeaderRule::new(config.expected_header.to_vec())),
        ]
    }
}
