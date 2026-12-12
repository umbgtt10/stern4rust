// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::string::ToString;

use syn::Type;

use crate::finding::parsing::dependencies::dependency_holders::DependencyHolders;
use crate::finding::parsing::dependencies::handed_parameters::HandedParameters;
use crate::finding::parsing::dependencies::parameter_seams::ParameterSeams;
use crate::finding::parsing::dependencies::seam_types::SeamTypes;
use stern4rust::finding::parsing::signatures::type_walk::TypeWalk;

// What a function's return type composes, for constructor-injection: the
// function is a factory where it returns a dependency or a type that holds one,
// anywhere in the type; and a parameter its body hands into what it builds
// (`HandedParameters`) is composed where the returned type could hold any part
// -- a type the workspace does not declare, an alias, a type parameter, a
// trait object or `impl Trait` --, or where the part went into another crate's
// type that the returned type holds through its fields, however deep. A type
// the workspace declares holds a part only as `DependencyHolders` reads it, and
// a standard one holds none of its own. `Self` is the owner: the type whose
// impl the function is in, or none.
pub struct ReturnedParts {
    holders: DependencyHolders,
    owner: String,
}

impl ReturnedParts {
    const STANDARD: [&'static str; 32] = [
        "BTreeMap", "BTreeSet", "Box", "Cow", "Duration", "HashMap", "HashSet", "Option", "Path",
        "PathBuf", "Rc", "Result", "String", "Vec", "VecDeque", "bool", "char", "f32", "f64",
        "i128", "i16", "i32", "i64", "i8", "isize", "str", "u128", "u16", "u32", "u64", "u8",
        "usize",
    ];

    pub fn new(holders: DependencyHolders, owner: &str) -> Self {
        Self {
            holders,
            owner: owner.to_string(),
        }
    }

    // The handed parameters that went into what `output` returns.
    pub fn composed(&self, handed: &HandedParameters, output: &Type) -> BTreeSet<String> {
        let carried = self.carries(output);
        handed
            .names()
            .into_iter()
            .filter(|parameter| {
                handed.targets(parameter).is_some_and(|targets| {
                    carried
                        || targets
                            .iter()
                            .any(|target| self.returns_foreign(output, target))
                })
            })
            .map(ToString::to_string)
            .collect()
    }

    pub fn composes(&self, ty: &Type, seams: &ParameterSeams) -> bool {
        seams.dependency(ty).is_some()
            || Self::named(ty).is_some_and(|name| self.holders.holds(self.own(&name)))
            || TypeWalk::children(ty)
                .into_iter()
                .any(|child| self.composes(child, seams))
    }

    // The type a type names once references and wrappers are taken off, by its
    // last segment: `&Box<crate::nodes::Node>` is `Node`.
    pub fn named(ty: &Type) -> Option<String> {
        match SeamTypes::innermost(ty) {
            Type::Path(path) => path.path.segments.last().map(|last| last.ident.to_string()),
            _ => None,
        }
    }

    fn carries(&self, ty: &Type) -> bool {
        let opaque = match ty {
            Type::ImplTrait(_) | Type::TraitObject(_) => true,
            Type::Path(path) => path.path.segments.last().is_some_and(|last| {
                let name = last.ident.to_string();
                let named = self.own(&name);
                !Self::STANDARD.contains(&named) && !self.holders.declares(named)
            }),
            _ => false,
        };
        opaque
            || TypeWalk::children(ty)
                .into_iter()
                .any(|child| self.carries(child))
    }

    fn own<'a>(&'a self, name: &'a str) -> &'a str {
        if name == "Self" { &self.owner } else { name }
    }

    // Whether `target`, a type the workspace does not declare, is in what
    // `output` holds: named in it, or held by a workspace type it names.
    fn returns_foreign(&self, output: &Type, target: &str) -> bool {
        !Self::STANDARD.contains(&target)
            && !self.holders.declares(target)
            && self.returns_holding(output, target)
    }

    fn returns_holding(&self, ty: &Type, target: &str) -> bool {
        let here = match ty {
            Type::Path(path) => path.path.segments.last().is_some_and(|last| {
                let name = last.ident.to_string();
                let named = self.own(&name);
                named == target || self.holders.holds_type(named, target)
            }),
            _ => false,
        };
        here || TypeWalk::children(ty)
            .into_iter()
            .any(|child| self.returns_holding(child, target))
    }
}
