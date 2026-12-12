// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::string::ToString;
use alloc::vec;
use alloc::vec::Vec;

use crate::finding::model::manifest_dependency::ManifestDependency;
use crate::finding::model::name_readers::NameReaders;
use crate::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use crate::finding::parsing::dependencies::value_markers::ValueMarkers;
use crate::rule::Rule;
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
use crate::rules::source::immutable_returns_rule::ImmutableReturnsRule;
use crate::rules::source::implemented_in_one_file_rule::ImplementedInOneFileRule;
use crate::rules::source::imported_paths_rule::ImportedPathsRule;
use crate::rules::source::injected_time_rule::InjectedTimeRule;
use crate::rules::source::leading_constants_rule::LeadingConstantsRule;
use crate::rules::source::named_subject_rule::NamedSubjectRule;
use crate::rules::source::ordered_impl_functions_rule::OrderedImplFunctionsRule;
use crate::rules::source::ordered_imports_rule::OrderedImportsRule;
use crate::rules::source::owned_functions_rule::OwnedFunctionsRule;
use crate::rules::source::public_or_private_rule::PublicOrPrivateRule;
use crate::rules::source::pure_traits_rule::PureTraitsRule;
use crate::rules::source::readable_source_rule::ReadableSourceRule;
use crate::rules::source::returned_mutations_rule::ReturnedMutationsRule;
use crate::rules::source::shared_constants_rule::SharedConstantsRule;
use crate::rules::source::single_implemented_type_rule::SingleImplementedTypeRule;
use crate::rules::source::test_free_source_rule::TestFreeSourceRule;
use crate::rules::source::typed_errors_rule::TypedErrorsRule;
use crate::rules::testing::arrange_act_assert_rule::ArrangeActAssertRule;
use crate::rules::testing::behaviour_tests_rule::BehaviourTestsRule;
use crate::rules::testing::test_file_structure_rule::TestFileStructureRule;
use crate::rules::testing::test_naming_rule::TestNamingRule;
use crate::rules::testing::tested_public_api_rule::TestedPublicApiRule;
use crate::rules::testing::timeless_tests_rule::TimelessTestsRule;
use crate::rules::types::constructor_injection_rule::ConstructorInjectionRule;
use crate::rules::types::injected_dependencies_rule::InjectedDependenciesRule;
use crate::rules::types::record_home_rule::RecordHomeRule;
use crate::rules::types::records_and_objects_rule::RecordsAndObjectsRule;
use crate::settings::config::Config;
use crate::traits::rule_set::RuleSet;

// Every house rule, in report order, over what the workspace declares and
// reads.
//
// readable-source comes first because it is the one rule whose failure
// explains every other rule's silence on the same file. The header rule is
// built here even without a header, so that it can still name itself -- it
// answers `is_configured` with false and the catalog drops it.
pub struct HouseRuleSet {
    dependency_holders: DependencyHolders,
    name_readers: NameReaders,
    value_markers: ValueMarkers,
}

impl HouseRuleSet {
    pub fn new(
        name_readers: NameReaders,
        value_markers: ValueMarkers,
        dependency_holders: DependencyHolders,
    ) -> Self {
        Self {
            dependency_holders,
            name_readers,
            value_markers,
        }
    }
}

impl RuleSet for HouseRuleSet {
    fn rules(&self, config: &Config) -> Vec<Box<dyn Rule>> {
        let readers = self.name_readers.in_package(&config.package_root);
        vec![
            Box::new(ReadableSourceRule::new()),
            Box::new(ArrangeActAssertRule::new()),
            Box::new(BehaviourTestsRule::new()),
            Box::new(ConstructorInjectionRule::new(
                self.value_markers.clone(),
                self.dependency_holders.clone(),
            )),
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
            Box::new(ImmutableReturnsRule::new()),
            Box::new(ImplementedInOneFileRule::new()),
            Box::new(ImportedPathsRule::new()),
            Box::new(InjectedDependenciesRule::new(self.value_markers.clone())),
            Box::new(InjectedTimeRule::new()),
            Box::new(LeadingConstantsRule::new()),
            Box::new(ModuleRegistryRule::new()),
            Box::new(NamedSubjectRule::new()),
            Box::new(OrderedImplFunctionsRule::new()),
            Box::new(OrderedImportsRule::new()),
            Box::new(OwnedFunctionsRule::new()),
            Box::new(PairedTestFileRule::new()),
            Box::new(PublicOrPrivateRule::new()),
            Box::new(PureTraitsRule::new()),
            Box::new(RecordHomeRule::new(readers.clone())),
            Box::new(RecordsAndObjectsRule::new()),
            Box::new(RegistryCompletenessRule::new()),
            Box::new(ReturnedMutationsRule::new()),
            Box::new(SharedConstantsRule::new(readers)),
            Box::new(SingleImplementedTypeRule::new()),
            Box::new(SpdxMatchesManifestRule::new(
                config.manifest_license.as_deref().map(str::to_string),
            )),
            Box::new(TestFileNamePostfixRule::new()),
            Box::new(TestFileStructureRule::new()),
            Box::new(TestFreeSourceRule::new()),
            Box::new(TestNamingRule::new()),
            Box::new(TestedPublicApiRule::new()),
            Box::new(TestsLayoutRule::new()),
            Box::new(TimelessTestsRule::new()),
            Box::new(TypedErrorsRule::new()),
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
