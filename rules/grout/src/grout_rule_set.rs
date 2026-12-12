// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use crate::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use crate::finding::parsing::dependencies::value_markers::ValueMarkers;
use crate::rules::source::immutable_returns_rule::ImmutableReturnsRule;
use crate::rules::source::implemented_in_one_file_rule::ImplementedInOneFileRule;
use crate::rules::source::injected_time_rule::InjectedTimeRule;
use crate::rules::source::owned_functions_rule::OwnedFunctionsRule;
use crate::rules::source::pure_traits_rule::PureTraitsRule;
use crate::rules::source::returned_mutations_rule::ReturnedMutationsRule;
use crate::rules::source::single_implemented_type_rule::SingleImplementedTypeRule;
use crate::rules::source::typed_errors_rule::TypedErrorsRule;
use crate::rules::types::constructor_injection_rule::ConstructorInjectionRule;
use crate::rules::types::injected_dependencies_rule::InjectedDependenciesRule;
use crate::rules::types::record_home_rule::RecordHomeRule;
use crate::rules::types::records_and_objects_rule::RecordsAndObjectsRule;
use stern4rust::finding::model::name_readers::NameReaders;
use stern4rust::readable_source_rule::ReadableSourceRule;
use stern4rust::rule::Rule;
use stern4rust::settings::config::Config;
use stern4rust::traits::rule_set::RuleSet;

// grout4rust's rules, in report order: the design of a workspace -- how a
// dependency comes in and what a type lets out.
//
// readable-source comes first because it is the one rule whose failure
// explains every other rule's silence on the same file.
pub struct GroutRuleSet {
    dependency_holders: DependencyHolders,
    name_readers: NameReaders,
    value_markers: ValueMarkers,
}

impl GroutRuleSet {
    pub fn new(
        dependency_holders: DependencyHolders,
        name_readers: NameReaders,
        value_markers: ValueMarkers,
    ) -> Self {
        Self {
            dependency_holders,
            name_readers,
            value_markers,
        }
    }
}

impl RuleSet for GroutRuleSet {
    fn rules(&self, config: &Config) -> Vec<Box<dyn Rule>> {
        let readers = self.name_readers.in_package(&config.package_root);
        vec![
            Box::new(ReadableSourceRule::new()),
            Box::new(ConstructorInjectionRule::new(
                self.value_markers.clone(),
                self.dependency_holders.clone(),
            )),
            Box::new(ImmutableReturnsRule::new()),
            Box::new(ImplementedInOneFileRule::new()),
            Box::new(InjectedDependenciesRule::new(self.value_markers.clone())),
            Box::new(InjectedTimeRule::new()),
            Box::new(OwnedFunctionsRule::new()),
            Box::new(PureTraitsRule::new()),
            Box::new(RecordHomeRule::new(readers)),
            Box::new(RecordsAndObjectsRule::new()),
            Box::new(ReturnedMutationsRule::new()),
            Box::new(SingleImplementedTypeRule::new()),
            Box::new(TypedErrorsRule::new()),
        ]
    }
}
