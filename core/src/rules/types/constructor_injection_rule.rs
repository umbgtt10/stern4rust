// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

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
use syn::Type;
use syn::parse_file;
use syn::spanned::Spanned;

use crate::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use crate::finding::parsing::dependencies::handed_parameters::HandedParameters;
use crate::finding::parsing::dependencies::parameter_seams::ParameterSeams;
use crate::finding::parsing::dependencies::seam_types::SeamTypes;
use crate::finding::parsing::dependencies::value_markers::ValueMarkers;
use crate::finding::parsing::identifiers::Identifiers;
use crate::finding::parsing::impl_blocks::ImplBlocks;
use crate::finding::parsing::shapes::type_shape::TypeShape;
use crate::finding::parsing::shapes::type_shapes::TypeShapes;
use crate::finding::parsing::signatures::type_walk::TypeWalk;
use crate::finding::parsing::source_items::SourceItems;
use crate::reporting::offence::Offence;
use crate::reporting::rule_explanation::RuleExplanation;
use crate::rule::Rule;
use crate::source_file::SourceFile;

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
    const STANDARD: [&'static str; 32] = [
        "BTreeMap", "BTreeSet", "Box", "Cow", "Duration", "HashMap", "HashSet", "Option", "Path",
        "PathBuf", "Rc", "Result", "String", "Vec", "VecDeque", "bool", "char", "f32", "f64",
        "i128", "i16", "i32", "i64", "i8", "isize", "str", "u128", "u16", "u32", "u64", "u8",
        "usize",
    ];
    const TAKE_IT: &'static str = "take it in a constructor and keep it in a field; compose the parts in main, a builder or a test";

    pub fn new(markers: ValueMarkers, holders: DependencyHolders) -> Self {
        Self { markers, holders }
    }

    // Whether a returned type could hold a part handed into it: one the workspace
    // does not declare -- another crate's, an alias, a type parameter -- or a
    // trait object or `impl Trait`, a closure among them. A type the workspace
    // declares holds a part only as `composes` reads it, and a standard one
    // holds none of its own.
    fn carries(&self, ty: &Type, owner: &str) -> bool {
        let opaque = match ty {
            Type::ImplTrait(_) | Type::TraitObject(_) => true,
            Type::Path(path) => path.path.segments.last().is_some_and(|last| {
                let name = last.ident.to_string();
                let named = if name == "Self" { owner } else { &name };
                !Self::STANDARD.contains(&named) && !self.holders.declares(named)
            }),
            _ => false,
        };
        opaque
            || TypeWalk::children(ty)
                .into_iter()
                .any(|child| self.carries(child, owner))
    }

    fn composes(&self, ty: &Type, owner: &str, seams: &ParameterSeams) -> bool {
        seams.dependency(ty).is_some()
            || Self::named(ty).is_some_and(|name| {
                self.holders
                    .holds(if name == "Self" { owner } else { &name })
            })
            || TypeWalk::children(ty)
                .into_iter()
                .any(|child| self.composes(child, owner, seams))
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
            return self.taken(path, &subject, signature, &seams, None, correction);
        };
        let named = Identifiers::of(output.to_token_stream());
        let constructs = signature.receiver().is_none()
            && (named.contains("Self") || (!owner.is_empty() && named.contains(owner)));
        if constructs || self.composes(output, owner, &seams) {
            return Vec::new();
        }
        let handed = body
            .filter(|_| self.carries(output, owner))
            .map(|block| HandedParameters::of(signature, block, owner));
        self.taken(
            path,
            &subject,
            signature,
            &seams,
            handed.as_ref(),
            correction,
        )
    }

    fn named(ty: &Type) -> Option<String> {
        match SeamTypes::innermost(ty) {
            Type::Path(path) => path.path.segments.last().map(|last| last.ident.to_string()),
            _ => None,
        }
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
        handed: Option<&HandedParameters>,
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
                if handed.is_some_and(|found| found.contains(&parameter)) {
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
                let record = Self::named(&typed.ty)?;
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
