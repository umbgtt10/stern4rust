// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use syn::GenericArgument;
use syn::GenericParam;
use syn::Generics;
use syn::PathArguments;
use syn::Type;
use syn::TypeParamBound;
use syn::WherePredicate;
use syn::punctuated::Punctuated;
use syn::token::Plus;

use crate::finding::parsing::dependencies::value_markers::ValueMarkers;

// Which types are seams: a trait object, an `impl Trait`, or a type parameter
// bounded by a trait -- inline or in a `where` clause -- as they are or wrapped in
// a Box, an Rc, an Arc, an Option, a Vec or a reference.
//
// A parameter bounded only by value traits -- `T: Clone + Debug` -- or by a
// marker trait resting on them, `P: PeerId` (`ValueMarkers`), is data the type
// carries, not a seam it opens; its bound says how it is copied or printed, not
// what it does.
//
// A seam's traits are every trait it is bounded by, value traits among them:
// what a caller makes of them -- a closure, a stream -- is the caller's to say.
pub struct SeamTypes {
    bounded: BTreeMap<String, Vec<String>>,
}

impl SeamTypes {
    const WRAPPERS: [&'static str; 5] = ["Arc", "Box", "Option", "Rc", "Vec"];

    pub fn of(generics: &[&Generics], markers: &ValueMarkers) -> Self {
        let inline = generics
            .iter()
            .flat_map(|declared| declared.params.iter())
            .filter_map(|param| match param {
                GenericParam::Type(declared) => {
                    Some((declared.ident.to_string(), Self::names(&declared.bounds)))
                }
                _ => None,
            });
        let clauses = generics
            .iter()
            .filter_map(|declared| declared.where_clause.as_ref())
            .flat_map(|clause| clause.predicates.iter())
            .filter_map(|predicate| match predicate {
                WherePredicate::Type(bound) => match &bound.bounded_ty {
                    Type::Path(path) => path
                        .path
                        .get_ident()
                        .map(|name| (name.to_string(), Self::names(&bound.bounds))),
                    _ => None,
                },
                _ => None,
            });
        let mut bounded: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (name, names) in inline.chain(clauses) {
            bounded.entry(name).or_default().extend(names);
        }
        bounded.retain(|_, names| names.iter().any(|name| !markers.is_value(name)));
        Self { bounded }
    }

    // The type a reference, parentheses and the wrappers hold, one layer after
    // another: `&Vec<Box<dyn Rule>>` is `dyn Rule`. Any other type is itself.
    pub fn innermost(ty: &Type) -> &Type {
        match ty {
            Type::Reference(reference) => Self::innermost(&reference.elem),
            Type::Paren(inner) => Self::innermost(&inner.elem),
            Type::Path(path) => path
                .path
                .segments
                .last()
                .filter(|last| {
                    path.path.get_ident().is_none()
                        && Self::WRAPPERS.contains(&last.ident.to_string().as_str())
                })
                .and_then(|last| Self::held(&last.arguments))
                .map_or(ty, Self::innermost),
            _ => ty,
        }
    }

    pub fn is_seam(&self, ty: &Type) -> bool {
        self.traits(ty).is_some()
    }

    // The traits a seam is bounded by, or none for a type that is not one.
    // A qualified path, `<Engine>::P`, reaches no parameter: syn writes it with
    // a leading `::`, so it has no bare identifier to be one.
    pub fn traits(&self, ty: &Type) -> Option<Vec<String>> {
        match Self::innermost(ty) {
            Type::TraitObject(object) => Some(Self::names(&object.bounds)),
            Type::ImplTrait(declared) => Some(Self::names(&declared.bounds)),
            Type::Path(path) => path
                .path
                .get_ident()
                .and_then(|name| self.bounded.get(&name.to_string()).cloned()),
            _ => None,
        }
    }

    fn held(arguments: &PathArguments) -> Option<&Type> {
        match arguments {
            PathArguments::AngleBracketed(angled) => {
                angled.args.iter().find_map(|argument| match argument {
                    GenericArgument::Type(inner) => Some(inner),
                    _ => None,
                })
            }
            _ => None,
        }
    }

    fn names(bounds: &Punctuated<TypeParamBound, Plus>) -> Vec<String> {
        bounds
            .iter()
            .filter_map(|bound| match bound {
                TypeParamBound::Trait(declared) => declared
                    .path
                    .segments
                    .last()
                    .map(|last| last.ident.to_string()),
                _ => None,
            })
            .collect()
    }
}
