// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::string::ToString;
use alloc::sync::Arc;
use alloc::vec::Vec;

use syn::Item;
use syn::ItemTrait;
use syn::TraitItem;
use syn::TypeParamBound;
use syn::parse_file;

use stern4rust::finding::parsing::shapes::value_traits::ValueTraits;
use stern4rust::finding::parsing::source_items::SourceItems;
use stern4rust::source::source_file::SourceFile;

// The traits that say only how a value is copied, compared or printed: the
// value traits, and every marker trait the files declare -- a trait with no
// items whose every supertrait is a value trait or another such marker, as
// `trait PeerId: Copy + Eq + Debug + Send {}`. A type parameter bounded by
// nothing else is data a type carries, not a seam it opens.
//
// Read from the whole workspace, as a marker one member declares bounds the
// parameters of another; a trait no file declares is not one.
//
// Beside them, the traits whose parameters carry data without being value
// traits: a container the workspace declares -- a trait with an associated
// `Item`, as `Iterator` has -- and a trait another crate declares that the
// configuration names (`data-traits`). They answer `is_data` alone, so a field
// declared as one stays a seam for `injected-dependencies`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValueMarkers {
    data: Arc<BTreeSet<String>>,
    markers: Arc<BTreeSet<String>>,
}

impl ValueMarkers {
    // The markers settle as a fixpoint: a marker over a marker is one once the
    // marker it rests on is, whichever file declares either.
    pub fn of(files: &[SourceFile]) -> Self {
        let candidates: BTreeMap<String, Vec<String>> = files
            .iter()
            .filter_map(|file| parse_file(&file.contents()).ok())
            .flat_map(|syntax| {
                SourceItems::live(&syntax.items)
                    .into_iter()
                    .filter_map(|item| match item {
                        Item::Trait(declared) if declared.items.is_empty() => {
                            Some((declared.ident.to_string(), Self::supertraits(declared)))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let mut markers = BTreeSet::new();
        loop {
            let settled: BTreeSet<String> = candidates
                .iter()
                .filter(|(_, supertraits)| {
                    supertraits
                        .iter()
                        .all(|name| ValueTraits::contains(name) || markers.contains(name))
                })
                .map(|(name, _)| name.clone())
                .collect();
            if settled == markers {
                break;
            }
            markers = settled;
        }
        let containers = files
            .iter()
            .filter_map(|file| parse_file(&file.contents()).ok())
            .flat_map(|syntax| {
                SourceItems::live(&syntax.items)
                    .into_iter()
                    .filter_map(|item| match item {
                        Item::Trait(declared) if Self::contains_items(declared) => {
                            Some(declared.ident.to_string())
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        Self {
            data: Arc::new(containers),
            markers: Arc::new(markers),
        }
    }

    pub fn is_data(&self, name: &str) -> bool {
        self.data.contains(name)
    }

    pub fn is_value(&self, name: &str) -> bool {
        ValueTraits::contains(name) || self.markers.contains(name)
    }

    // The configuration's data traits beside the containers already read.
    pub fn with_data(self, configured: &[String]) -> Self {
        let data = self.data.iter().chain(configured).cloned().collect();
        Self {
            data: Arc::new(data),
            ..self
        }
    }

    fn contains_items(declared: &ItemTrait) -> bool {
        declared
            .items
            .iter()
            .any(|member| matches!(member, TraitItem::Type(named) if named.ident == "Item"))
    }

    fn supertraits(declared: &ItemTrait) -> Vec<String> {
        declared
            .supertraits
            .iter()
            .filter_map(|bound| match bound {
                TypeParamBound::Trait(named) => named
                    .path
                    .segments
                    .last()
                    .map(|last| last.ident.to_string()),
                _ => None,
            })
            .collect()
    }
}
