// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::reporting::unconfigured_rule::UnconfiguredRule;
use crate::rule::Rule;
use crate::settings::config::Config;
use crate::settings::rule_selection::RuleSelection;
use crate::traits::rule_set::RuleSet;

// What a run makes of a tool's rule set: which rules it knows, which it
// applies, which the switches turned off and which had nothing to work from.
//
// A rule with nothing to work from is left out of the selection rather than
// selected and silently passing: a run that reports "all rules satisfied" while
// a rule was never configured is worse than one that says which rules it
// actually applied. The registry takes what this selects; it builds nothing of
// its own.
pub struct RuleCatalog {
    rule_set: Box<dyn RuleSet>,
}

impl RuleCatalog {
    pub fn new(rule_set: Box<dyn RuleSet>) -> Self {
        Self { rule_set }
    }

    // Every rule the tool has, whether or not this run configured or selected
    // it. Read off the same list `selected` narrows, so a rule cannot be
    // applied by a default run while `--rule <name>` calls it unknown.
    pub fn known_names(&self) -> Vec<&'static str> {
        self.rule_set
            .rules(&Config::default())
            .iter()
            .map(|rule| rule.name())
            .collect()
    }

    // The rules a run applies: each one selected that has what it needs.
    pub fn selected(&self, config: &Config) -> Vec<Box<dyn Rule>> {
        self.rule_set
            .rules(config)
            .into_iter()
            .filter(|rule| rule.is_configured() && config.selection.includes(rule.name()))
            .collect()
    }

    // What the switches turned off, which is not the same as what went
    // unregistered: a header rule left out for want of a header file was never
    // deselected by anybody.
    pub fn skipped_names(&self, selection: &RuleSelection) -> Vec<&'static str> {
        self.known_names()
            .into_iter()
            .filter(|name| !selection.includes(name))
            .collect()
    }

    // Each with what it was waiting for, taken from the rule rather than
    // guessed at by the printer: selected, but left out of `selected` for want
    // of what it needs, and still built by the rule set, which is what lets it
    // answer.
    pub fn unconfigured(&self, config: &Config) -> Vec<UnconfiguredRule> {
        self.rule_set
            .rules(config)
            .iter()
            .filter(|rule| config.selection.includes(rule.name()) && !rule.is_configured())
            .map(|rule| UnconfiguredRule {
                name: rule.name(),
                requirement: rule.requirement().unwrap_or("not configured"),
            })
            .collect()
    }

    // Selected, but not registered, because it had nothing to work from. The
    // third state: neither applied nor skipped. Reporting it as skipped would
    // blame the reader for a choice they did not make, and reporting it as
    // nothing at all would let a run check less than it appears to.
    pub fn unconfigured_names(&self, config: &Config) -> Vec<&'static str> {
        self.unconfigured(config)
            .into_iter()
            .map(|rule| rule.name)
            .collect()
    }
}
