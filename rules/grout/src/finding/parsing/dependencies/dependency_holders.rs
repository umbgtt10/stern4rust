// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::string::ToString;
use alloc::sync::Arc;
use alloc::vec::Vec;

use syn::Field;
use syn::Item;
use syn::ItemStruct;
use syn::Type;
use syn::parse_file;

use crate::finding::parsing::dependencies::parameter_seams::ParameterSeams;
use crate::finding::parsing::dependencies::value_markers::ValueMarkers;
use stern4rust::finding::parsing::shapes::type_shape::TypeShape;
use stern4rust::finding::parsing::shapes::type_shapes::TypeShapes;
use stern4rust::finding::parsing::signatures::type_walk::TypeWalk;
use stern4rust::finding::parsing::source_items::SourceItems;
use stern4rust::source_file::SourceFile;

// The types that hold a dependency: every struct with a field that, taken as a
// parameter, would be one (`ParameterSeams`), and every struct or enum with a
// field of a type that holds one, however deep -- a value of it carries the part. The records among them -- no
// behaviour, no build (`TypeShapes`) -- carry it wherever they are handed, so
// each keeps the first such field to name.
//
// Read from the whole workspace, as a record one member declares is handed to
// another's methods; a type no file declares holds nothing this can see, so
// which structs and enums the workspace declares is kept beside them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DependencyHolders {
    declared: Arc<BTreeSet<String>>,
    holders: Arc<BTreeSet<String>>,
    mentions: Arc<BTreeMap<String, BTreeSet<String>>>,
    records: Arc<BTreeMap<String, String>>,
}

impl DependencyHolders {
    pub fn of(files: &[SourceFile], markers: &ValueMarkers) -> Self {
        let parsed: Vec<Vec<Item>> = files
            .iter()
            .filter_map(|file| parse_file(&file.contents()).ok())
            .map(|syntax| syntax.items)
            .collect();
        let live: Vec<&Item> = parsed
            .iter()
            .flat_map(|items| SourceItems::live(items))
            .collect();
        let declared: BTreeSet<String> = live
            .iter()
            .filter_map(|item| match item {
                Item::Struct(declared) => Some(declared.ident.to_string()),
                Item::Enum(declared) => Some(declared.ident.to_string()),
                _ => None,
            })
            .collect();
        let held: BTreeMap<String, String> =
            live.iter()
                .filter_map(|item| match item {
                    Item::Struct(declared) => Self::held(declared, markers)
                        .map(|field| (declared.ident.to_string(), field)),
                    _ => None,
                })
                .collect();
        let mentions: BTreeMap<String, BTreeSet<String>> = live
            .iter()
            .filter_map(|item| match item {
                Item::Struct(declared) => Some((
                    declared.ident.to_string(),
                    Self::mentioned(declared.fields.iter()),
                )),
                Item::Enum(declared) => Some((
                    declared.ident.to_string(),
                    Self::mentioned(
                        declared
                            .variants
                            .iter()
                            .flat_map(|variant| variant.fields.iter()),
                    ),
                )),
                _ => None,
            })
            .collect();
        let mut holders: BTreeSet<String> = held.keys().cloned().collect();
        loop {
            let grown: BTreeSet<String> = mentions
                .iter()
                .filter(|(_, named)| named.iter().any(|name| holders.contains(name)))
                .map(|(name, _)| name.clone())
                .chain(holders.iter().cloned())
                .collect();
            if grown == holders {
                break;
            }
            holders = grown;
        }
        let shapes = TypeShapes::of(files);
        let records = held
            .iter()
            .filter(|(name, _)| {
                shapes
                    .get(name)
                    .is_some_and(|shaped| shaped.shape() == TypeShape::Record)
            })
            .map(|(name, field)| (name.clone(), field.clone()))
            .collect();
        Self {
            declared: Arc::new(declared),
            holders: Arc::new(holders),
            mentions: Arc::new(mentions),
            records: Arc::new(records),
        }
    }

    pub fn declares(&self, name: &str) -> bool {
        self.declared.contains(name)
    }

    pub fn holds(&self, name: &str) -> bool {
        self.holders.contains(name)
    }

    // Whether a value of `outer` holds a value of `inner`: a field naming it,
    // or a field of a workspace type that holds it, however deep.
    pub fn holds_type(&self, outer: &str, inner: &str) -> bool {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut pending: Vec<&str> = Vec::from([outer]);
        while let Some(current) = pending.pop() {
            if !seen.insert(current) {
                continue;
            }
            let Some(named) = self.mentions.get(current) else {
                continue;
            };
            if named.contains(inner) {
                return true;
            }
            pending.extend(named.iter().map(String::as_str));
        }
        false
    }

    // The first field holding a dependency, for a record that holds one.
    pub fn record_field(&self, name: &str) -> Option<&str> {
        self.records.get(name).map(String::as_str)
    }

    fn held(declared: &ItemStruct, markers: &ValueMarkers) -> Option<String> {
        let seams = ParameterSeams::new(&[&declared.generics], markers);
        declared
            .fields
            .iter()
            .enumerate()
            .find(|(_, field)| seams.dependency(&field.ty).is_some())
            .map(|(at, field)| {
                field
                    .ident
                    .as_ref()
                    .map_or_else(|| at.to_string(), ToString::to_string)
            })
    }

    fn mentioned<'a>(fields: impl Iterator<Item = &'a Field>) -> BTreeSet<String> {
        fields.flat_map(|field| Self::named(&field.ty)).collect()
    }

    fn named(ty: &Type) -> Vec<String> {
        let own = match ty {
            Type::Path(path) => path.path.segments.last().map(|last| last.ident.to_string()),
            _ => None,
        };
        own.into_iter()
            .chain(TypeWalk::children(ty).into_iter().flat_map(Self::named))
            .collect()
    }
}
