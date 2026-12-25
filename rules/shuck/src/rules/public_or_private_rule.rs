// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;
use quote::ToTokens;
use syn::parse_file;

use crate::finding::model::public_entry_point::PublicEntryPoint;
use crate::finding::model::restricted_item::RestrictedItem;
use crate::finding::model::restricted_method::RestrictedMethod;
use crate::finding::parsing::call_site_finder::CallSiteFinder;
use crate::finding::parsing::restricted_item_finder::RestrictedItemFinder;
use crate::finding::parsing::restricted_method_finder::RestrictedMethodFinder;
use stern4rust::finding::parsing::syntax::identifiers::Identifiers;
use stern4rust::finding::parsing::type_homes::TypeHomes;
use stern4rust::reporting::offence::Offence;
use stern4rust::reporting::rule_explanation::RuleExplanation;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;

// An item in src/ is `pub` or private, a method of an inherent impl included.
//
// `fn` is the type's implementation and `pub fn` its contract, which
// tested-public-api holds to a test. `pub(crate)`, `pub(super)`, `pub(self)` and
// `pub(in ...)` are a third state between the gates: not private to the file,
// not an entry point tested-public-api counts, and out of reach of a test in
// tests/, which compiles as another crate.
//
// Each restricted method in an inherent impl under src/ is reported at its
// name. The correction reads the package's call sites, matched on name and
// arity as tested-public-api matches them: private where no other file calls
// it, `pub` with a test where one does -- and, where the type's impl is spread
// over files, implemented-in-one-file, the restriction being what the spread
// needs. `pub(self)` already means private. Trait impls carry no visibility of
// their own, and tests/ is exempt.
//
// Every other restricted item is the same third state, a type above all: no
// test reaches it, so what it does is tested only through something else. Its
// correction reads the identifiers of the package's other files under src/:
// `pub` with tests where one of them names it, private where none does, and an
// import taken from where it is declared. Where another rule judges the
// visibility already, it alone reports it: a file's top-level constants are
// shared-constants', a struct's fields records-and-objects', and whatever else
// lib.rs or mod.rs holds module-registry's.
pub struct PublicOrPrivateRule;

impl PublicOrPrivateRule {
    pub const NAME: &'static str = "public-or-private";
    pub const REGISTRIES: [&'static str; 2] = ["lib.rs", "mod.rs"];
    pub const SOURCE_ROOT: &'static str = "src/";

    pub fn new() -> Self {
        Self
    }

    fn called_elsewhere(
        calls: &BTreeMap<String, BTreeSet<PublicEntryPoint>>,
        file: &str,
        method: &RestrictedMethod,
    ) -> bool {
        calls
            .iter()
            .any(|(caller, called)| caller != file && called.contains(method.call()))
    }

    fn calls(files: &[SourceFile]) -> BTreeMap<String, BTreeSet<PublicEntryPoint>> {
        files
            .iter()
            .filter(|file| file.relative_path().starts_with(Self::SOURCE_ROOT))
            .filter_map(|file| {
                CallSiteFinder::find(file).map(|called| (file.relative_path().to_string(), called))
            })
            .collect()
    }

    fn correction(
        homes: &TypeHomes,
        calls: &BTreeMap<String, BTreeSet<PublicEntryPoint>>,
        file: &str,
        method: &RestrictedMethod,
    ) -> String {
        if method.is_private_already() {
            return String::from("make it private: `fn`");
        }
        if homes.spread().iter().any(|home| home == method.owner()) {
            return format!(
                "implement `{}` in one file, as `implemented-in-one-file` asks: the restriction \
                 serves its spread over {} files",
                method.owner(),
                homes.implementing_files(method.owner()).len()
            );
        }
        if Self::called_elsewhere(calls, file, method) {
            return String::from(
                "make it `pub` and give it a test, or move the caller's need behind the type's \
                 public contract",
            );
        }
        String::from("make it private: `fn`")
    }

    // Each file under src/ with the identifiers it uses, however it uses them: a
    // field read from another file is a name there and not a path.
    fn identifiers(files: &[SourceFile]) -> BTreeMap<String, BTreeSet<String>> {
        files
            .iter()
            .filter(|file| file.relative_path().starts_with(Self::SOURCE_ROOT))
            .filter_map(|file| {
                parse_file(&file.contents()).ok().map(|syntax| {
                    (
                        file.relative_path().to_string(),
                        Identifiers::of(syntax.to_token_stream()),
                    )
                })
            })
            .collect()
    }

    fn item_correction(
        identifiers: &BTreeMap<String, BTreeSet<String>>,
        file: &str,
        item: &RestrictedItem,
    ) -> String {
        if item.kind == RestrictedItemFinder::IMPORT {
            return String::from(
                "make it private, and have each file that needs it import it from where it is \
                 declared",
            );
        }
        let named_elsewhere = identifiers
            .iter()
            .any(|(other, names)| other != file && names.contains(&item.name));
        if named_elsewhere && item.visibility != RestrictedMethod::PRIVATE_SPELLED_LONG {
            return String::from(
                "make it `pub` and give it tests, or move the code that needs it into its file",
            );
        }
        format!("make it private: drop `{}`", item.visibility)
    }

    fn item_description(item: &RestrictedItem) -> String {
        let held = item
            .owner
            .as_ref()
            .map_or_else(String::new, |owner| format!(" in `{owner}`"));
        format!(
            "`{}` is `{}`{held}; {} is `pub` or private",
            item.name, item.visibility, item.kind
        )
    }

    fn items_in(
        file: &SourceFile,
        identifiers: &BTreeMap<String, BTreeSet<String>>,
    ) -> Vec<Offence> {
        if !file.is_under(Self::SOURCE_ROOT, &Self::REGISTRIES) {
            return Vec::new();
        }
        let Ok(syntax) = parse_file(&file.contents()) else {
            return Vec::new();
        };
        let path = file.relative_path();
        RestrictedItemFinder::find(&syntax.items)
            .iter()
            .map(|item| {
                Offence::new(
                    path,
                    item.line,
                    Self::NAME,
                    Self::item_description(item),
                    Self::item_correction(identifiers, path, item),
                )
                .with_subject(&item.name)
            })
            .collect()
    }

    fn methods_in(
        file: &SourceFile,
        homes: &TypeHomes,
        calls: &BTreeMap<String, BTreeSet<PublicEntryPoint>>,
    ) -> Vec<Offence> {
        let path = file.relative_path();
        if !path.starts_with(Self::SOURCE_ROOT) {
            return Vec::new();
        }
        let Ok(syntax) = parse_file(&file.contents()) else {
            return Vec::new();
        };
        RestrictedMethodFinder::find(&syntax.items)
            .iter()
            .map(|method| {
                Offence::new(
                    path,
                    method.line(),
                    Self::NAME,
                    format!(
                        "`{}` is `{}` in `impl {}`; a method is `pub` or private",
                        method.call().name(),
                        method.visibility(),
                        method.owner()
                    ),
                    Self::correction(homes, calls, path, method),
                )
                .with_subject(method.call().name())
            })
            .collect()
    }
}

impl Default for PublicOrPrivateRule {
    fn default() -> Self {
        Self::new()
    }
}

impl Rule for PublicOrPrivateRule {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn check(&self, _file: &SourceFile) -> Vec<Offence> {
        Vec::new()
    }

    fn check_workspace(&self, files: &[SourceFile]) -> Vec<Offence> {
        let homes = TypeHomes::of(Self::SOURCE_ROOT, files);
        let calls = Self::calls(files);
        let identifiers = Self::identifiers(files);
        files
            .iter()
            .flat_map(|file| {
                let mut offences = Self::methods_in(file, &homes, &calls);
                offences.extend(Self::items_in(file, &identifiers));
                offences.sort_by_key(Offence::line);
                offences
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
            summary: "An item is `pub` or private, a method included.",
            breaks: "impl Store {\n    pub(crate) fn grow(&mut self) {\n        self.size += 1;\n    }\n}",
            instead: "impl Store {\n    fn grow(&mut self) {\n        self.size += 1;\n    }\n}",
        }
    }
}
