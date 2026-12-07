// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::vec::Vec;

use syn::Generics;
use syn::Type;

use crate::finding::parsing::dependencies::seam_types::SeamTypes;
use crate::finding::parsing::dependencies::value_markers::ValueMarkers;

// Which parameters are dependencies: a seam (`SeamTypes`) bounded by at least
// one trait that says what a part does. The rest say what is handed over, not
// who works with it:
//
// - a value trait or a value marker -- how a value is copied, compared, printed;
// - a closure or a future -- an algorithm or a computation handed in, the
//   caller's own code rather than a part;
// - a conversion, an iteration or a byte stream -- `Into`, `Iterator`, `Read` --
//   the data itself, in another form or on its way.
pub struct ParameterSeams {
    seams: SeamTypes,
    markers: ValueMarkers,
}

impl ParameterSeams {
    const HANDED_OVER: [&'static str; 19] = [
        "AsyncBufRead",
        "AsyncRead",
        "AsyncWrite",
        "Borrow",
        "BufRead",
        "DoubleEndedIterator",
        "ExactSizeIterator",
        "Fn",
        "FnMut",
        "FnOnce",
        "Future",
        "Into",
        "IntoIterator",
        "Iterator",
        "Read",
        "Sized",
        "ToString",
        "Unpin",
        "Write",
    ];

    pub fn new(generics: &[&Generics], markers: &ValueMarkers) -> Self {
        Self {
            seams: SeamTypes::of(generics, markers),
            markers: markers.clone(),
        }
    }

    // The traits that make the type a dependency, joined -- `Store + Ledger` --
    // or none when it is not one.
    pub fn dependency(&self, ty: &Type) -> Option<String> {
        let behaviour: Vec<String> = self
            .seams
            .traits(ty)?
            .into_iter()
            .filter(|name| {
                !self.markers.is_value(name) && !Self::HANDED_OVER.contains(&name.as_str())
            })
            .collect();
        (!behaviour.is_empty()).then(|| behaviour.join(" + "))
    }
}
