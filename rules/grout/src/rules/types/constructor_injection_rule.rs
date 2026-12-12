// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use quote::ToTokens;
use syn::Block;
use syn::FnArg;
use syn::Generics;
use syn::ImplItem;
use syn::Item;
use syn::ItemFn;
use syn::ItemImpl;
use syn::ItemTrait;
use syn::Pat;
use syn::PatType;
use syn::ReturnType;
use syn::Signature;
use syn::TraitItem;
use syn::parse_file;
use syn::spanned::Spanned;

use crate::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use crate::finding::parsing::dependencies::handed_parameters::HandedParameters;
use crate::finding::parsing::dependencies::parameter_seams::ParameterSeams;
use crate::finding::parsing::dependencies::returned_parts::ReturnedParts;
use crate::finding::parsing::dependencies::value_markers::ValueMarkers;
use stern4rust::finding::parsing::identifiers::Identifiers;
use stern4rust::finding::parsing::impl_blocks::ImplBlocks;
use stern4rust::finding::parsing::shapes::type_shape::TypeShape;
use stern4rust::finding::parsing::shapes::type_shapes::TypeShapes;
use stern4rust::finding::parsing::source_items::SourceItems;
use stern4rust::reporting::offence::Offence;
use stern4rust::reporting::rule_explanation::RuleExplanation;
use stern4rust::rule::Rule;
use stern4rust::source_file::SourceFile;

// A dependency enters a type through its constructor: no method or function
// takes one on each call.
//
// A part handed in on every call is a collaborator the type never declares: its
// constructor hides it, every caller must find one, and nothing says the same
// part comes each time. Taken once, at construction, it is in one place -- the
// constructor's signature -- and the test seam is that constructor.
//
// A dependency is what `ParameterSeams` says: a seam bounded by a trait that
// says what a part does -- not a closure, a future, a conversion, an iteration,
// a byte stream or a value. A record that holds one (`DependencyHolders`)
// carries it, and counts as it.
//
// Judged in src/: every inherent method and associated function, every free
// function, and every method a trait declares -- its implementations follow its
// signature, and one of a trait another crate declares is that crate's. Not
// judged, as they compose: a constructor, R027's -- no receiver, a return type
// naming `Self` --, a builder's methods, a factory -- whatever returns a
// dependency or a type that holds one --, `main` and a function marked `main`
// or `task`.
//
// See [R041-ADR-ConstructorInjectionRule](../../../../docs/ADRs/R041-ADR-ConstructorInjectionRule.md).
pub struct ConstructorInjectionRule {
    markers: ValueMarkers,
    holders: DependencyHolders,
}

impl ConstructorInjectionRule {
    pub const NAME: &'static str = "constructor-injection";
    pub const SOURCE_ROOT: &'static str = "src/";
    const IMPLEMENTED: &'static str =
        "let each implementation take it in its constructor and keep it in a field";
    const ROOTS: [&'static str; 2] = ["main", "task"];
    const TAKE_IT: &'static str = "take it in a constructor and keep it in a field; compose the parts in main, a builder or a test";

    pub fn new(markers: ValueMarkers, holders: DependencyHolders) -> Self {
        Self { markers, holders }
    }

    fn function(&self, path: &str, function: &ItemFn) -> Vec<Offence> {
        let rooted = function.sig.ident == "main"
            || function.attrs.iter().any(|attribute| {
                attribute
                    .path()
                    .segments
                    .last()
                    .is_some_and(|last| Self::ROOTS.contains(&last.ident.to_string().as_str()))
            });
        if rooted {
            return Vec::new();
        }
        let declared = Generics::default();
        self.judged(
            path,
            "",
            &function.sig,
            Some(&function.block),
            &declared,
            Self::TAKE_IT,
        )
    }

    fn inherent(&self, path: &str, block: &ItemImpl, shapes: &TypeShapes) -> Vec<Offence> {
        let Some(owner) = ImplBlocks::target(&block.self_ty) else {
            return Vec::new();
        };
        if shapes
            .get(&owner)
            .is_some_and(|shaped| shaped.shape() == TypeShape::Builder)
        {
            return Vec::new();
        }
        block
            .items
            .iter()
            .filter_map(|member| match member {
                ImplItem::Fn(method) => Some(method),
                _ => None,
            })
            .flat_map(|method| {
                self.judged(
                    path,
                    &owner,
                    &method.sig,
                    Some(&method.block),
                    &block.generics,
                    Self::TAKE_IT,
                )
            })
            .collect()
    }

    // A function's parameters, judged where it neither constructs nor returns
    // what it composes; on one returning a value, a parameter its body hands into
    // what it builds is not judged either.
    fn judged(
        &self,
        path: &str,
        owner: &str,
        signature: &Signature,
        body: Option<&Block>,
        declared: &Generics,
        correction: &str,
    ) -> Vec<Offence> {
        let subject = if owner.is_empty() {
            signature.ident.to_string()
        } else {
            format!("{owner}::{}", signature.ident)
        };
        let seams = ParameterSeams::new(&[declared, &signature.generics], &self.markers);
        let ReturnType::Type(_, output) = &signature.output else {
            return self.taken(
                path,
                &subject,
                signature,
                &seams,
                &BTreeSet::new(),
                correction,
            );
        };
        let named = Identifiers::of(output.to_token_stream());
        let constructs = signature.receiver().is_none()
            && (named.contains("Self") || (!owner.is_empty() && named.contains(owner)));
        let parts = ReturnedParts::new(self.holders.clone(), owner);
        if constructs || parts.composes(output, &seams) {
            return Vec::new();
        }
        let composed = body
            .map(|block| parts.composed(&HandedParameters::of(signature, block, owner), output))
            .unwrap_or_default();
        self.taken(path, &subject, signature, &seams, &composed, correction)
    }

    fn parameter(typed: &PatType) -> String {
        match typed.pat.as_ref() {
            Pat::Ident(named) => named.ident.to_string(),
            other => other.to_token_stream().to_string(),
        }
    }

    fn reported(
        path: &str,
        typed: &PatType,
        subject: &str,
        description: String,
        correction: String,
    ) -> Offence {
        Offence::new(
            path,
            typed.span().start().line,
            Self::NAME,
            description,
            correction,
        )
        .with_subject(subject)
    }

    fn taken(
        &self,
        path: &str,
        subject: &str,
        signature: &Signature,
        seams: &ParameterSeams,
        composed: &BTreeSet<String>,
        correction: &str,
    ) -> Vec<Offence> {
        signature
            .inputs
            .iter()
            .filter_map(|input| match input {
                FnArg::Typed(typed) => Some(typed),
                FnArg::Receiver(_) => None,
            })
            .filter_map(|typed| {
                let parameter = Self::parameter(typed);
                if composed.contains(&parameter) {
                    return None;
                }
                if let Some(traits) = seams.dependency(&typed.ty) {
                    return Some(Self::reported(
                        path,
                        typed,
                        subject,
                        format!(
                            "`{subject}` takes the dependency `{parameter}` (`{traits}`) on each call"
                        ),
                        correction.to_string(),
                    ));
                }
                let record = ReturnedParts::named(&typed.ty)?;
                let field = self.holders.record_field(&record)?;
                Some(Self::reported(
                    path,
                    typed,
                    subject,
                    format!(
                        "`{subject}` takes `{parameter}` (`{record}`), which holds the dependency `{field}`, on each call"
                    ),
                    format!("hand `{field}` to a constructor and keep only data in `{record}`"),
                ))
            })
            .collect()
    }

    fn traited(&self, path: &str, declared: &ItemTrait) -> Vec<Offence> {
        let owner = declared.ident.to_string();
        declared
            .items
            .iter()
            .filter_map(|member| match member {
                TraitItem::Fn(method) => Some(method),
                _ => None,
            })
            .flat_map(|method| {
                self.judged(
                    path,
                    &owner,
                    &method.sig,
                    method.default.as_ref(),
                    &declared.generics,
                    Self::IMPLEMENTED,
                )
            })
            .collect()
    }
}

impl Default for ConstructorInjectionRule {
    fn default() -> Self {
        Self::new(ValueMarkers::default(), DependencyHolders::default())
    }
}

impl Rule for ConstructorInjectionRule {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn check(&self, _file: &SourceFile) -> Vec<Offence> {
        Vec::new()
    }

    fn check_workspace(&self, files: &[SourceFile]) -> Vec<Offence> {
        let sources: Vec<SourceFile> = files
            .iter()
            .filter(|file| file.relative_path().starts_with(Self::SOURCE_ROOT))
            .cloned()
            .collect();
        let shapes = TypeShapes::of(&sources);
        sources
            .iter()
            .filter_map(|file| {
                parse_file(&file.contents())
                    .ok()
                    .map(|syntax| (file.relative_path().to_string(), syntax.items))
            })
            .flat_map(|(path, items)| {
                SourceItems::live(&items)
                    .into_iter()
                    .flat_map(|item| match item {
                        Item::Fn(function) => self.function(&path, function),
                        Item::Trait(declared) => self.traited(&path, declared),
                        Item::Impl(block) if block.trait_.is_none() => {
                            self.inherent(&path, block, &shapes)
                        }
                        _ => Vec::new(),
                    })
                    .collect::<Vec<_>>()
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
            summary: "A dependency enters a type through its constructor: no method or function takes one on each call.",
            breaks: "impl Scanner {\n    pub fn scan(&self, tree: &dyn SourceTree) -> Report {\n        Report::of(tree.files())\n    }\n}",
            instead: "impl Scanner {\n    pub fn new(tree: Box<dyn SourceTree>) -> Self {\n        Self { tree }\n    }\n\n    pub fn scan(&self) -> Report {\n        Report::of(self.tree.files())\n    }\n}",
        }
    }
}
