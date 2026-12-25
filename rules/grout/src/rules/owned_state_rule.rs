// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::format;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use syn::Field;
use syn::Fields;
use syn::Item;
use syn::spanned::Spanned;

use crate::finding::mutable_reference_search::MutableReferenceSearch;
use stern4rust::finding::parsing::source_items::SourceItems;
use stern4rust::reporting::offence::Offence;
use stern4rust::reporting::rule_explanation::RuleExplanation;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;

// A type owns the state it changes; it does not hold another's by `&mut`.
//
// A field holding a `&mut` borrow lets the type change state another type owns,
// for as long as it holds it. One such borrow is a component working on its
// owner for one call; the same shape repeated is a context record that every
// piece of a split type borrows mutably: each can change every field, and the
// order of the writes is the only contract between them. Splitting a large type
// that way moves its code into files without separating it.
// `returned-mutations` refuses the `&mut` parameter that brings such a borrow
// in, but leaves alone a plain constructor that only stores it, so the stored
// borrow is reported here, once, at the field that holds it.
//
// The type is walked as `returned-mutations` walks a parameter's: through
// references, tuples, arrays, slices and generic arguments, so `Option<&mut T>`
// and `(u32, &mut T)` are both reported. Every field of a struct, and of each
// variant of an enum, is read, inline modules included.
//
// `&'static mut` is left alone, as `immutable-returns` leaves it: a static
// handed over once, the shape an embedded executor needs, with no other type's
// state behind it. A callback's contract -- `fn(&mut T)`, `Box<dyn FnMut(&mut
// T)>` -- says what the closure receives, not what the type holds, and is not
// descended into. `#[cfg(test)]` items and tests/ are exempt: a stand-in shaped
// that way is what a fake is for.
pub struct OwnedStateRule;

impl OwnedStateRule {
    pub const SOURCE_ROOT: &'static str = "src/";
    const NAME: &'static str = "owned-state";

    pub fn new() -> Self {
        Self
    }

    // Each field of a struct, or of an enum's variants, with the path that names
    // it: `Type::field`, `Type::0`, `Enum::Variant::field`.
    fn fields(item: &Item) -> Vec<(String, &Field)> {
        match item {
            Item::Struct(declared) => Self::placed(&declared.ident.to_string(), &declared.fields),
            Item::Enum(declared) => declared
                .variants
                .iter()
                .flat_map(|variant| {
                    Self::placed(
                        &format!("{}::{}", declared.ident, variant.ident),
                        &variant.fields,
                    )
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    fn holders(items: &[Item]) -> Vec<&Item> {
        SourceItems::live(items)
            .into_iter()
            .filter(|item| matches!(item, Item::Struct(_) | Item::Enum(_)))
            .collect()
    }

    // Every offending field is reported, because giving each one back to its
    // owner is a separate edit.
    fn judge(file: &SourceFile, item: &Item) -> Vec<Offence> {
        Self::fields(item)
            .into_iter()
            .filter(|(_, field)| MutableReferenceSearch::new(true).finds_in(&field.ty))
            .map(|(subject, field)| Self::offence(file, &subject, field.ty.span().start().line))
            .collect()
    }

    fn offence(file: &SourceFile, subject: &str, line: usize) -> Offence {
        Offence::new(
            file.relative_path(),
            line,
            Self::NAME,
            format!(
                "`{subject}` holds a `&mut` borrow, so state another type owns is changed through \
                 this one"
            ),
            "let one type own that state; hold a shared borrow or a value, and return the change \
             for the owner to apply"
                .to_string(),
        )
        .with_subject(subject)
    }

    fn placed<'f>(owner: &str, fields: &'f Fields) -> Vec<(String, &'f Field)> {
        fields
            .iter()
            .enumerate()
            .map(|(position, field)| {
                let name = field
                    .ident
                    .as_ref()
                    .map_or_else(|| position.to_string(), ToString::to_string);
                (format!("{owner}::{name}"), field)
            })
            .collect()
    }
}

impl Default for OwnedStateRule {
    fn default() -> Self {
        Self::new()
    }
}

impl Rule for OwnedStateRule {
    fn name(&self) -> &'static str {
        Self::NAME
    }

    fn check(&self, file: &SourceFile) -> Vec<Offence> {
        SourceItems::offences(Self::SOURCE_ROOT, file, Self::holders, Self::judge)
    }

    fn check_workspace(&self, _files: &[SourceFile]) -> Vec<Offence> {
        Vec::new()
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
            summary: "A type owns the state it changes; it does not hold another's by `&mut`.",
            breaks: "pub struct VoteStep<'a> {\n    parts: &'a mut HubParts,\n}",
            instead: "pub struct VoteStep {\n    quorum: usize,\n}\n\nimpl VoteStep {\n    \
                      pub fn decide(&self, votes: &Votes) -> Decision {\n        \
                      votes.decision(self.quorum)\n    }\n}",
        }
    }
}
