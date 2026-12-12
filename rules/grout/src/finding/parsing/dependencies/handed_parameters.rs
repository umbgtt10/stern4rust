// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use quote::ToTokens;
use syn::Block;
use syn::Expr;
use syn::ExprCall;
use syn::ExprClosure;
use syn::ExprMethodCall;
use syn::ExprStruct;
use syn::FnArg;
use syn::Pat;
use syn::Signature;
use syn::visit::Visit;
use syn::visit::visit_expr_call;
use syn::visit::visit_expr_closure;
use syn::visit::visit_expr_method_call;
use syn::visit::visit_expr_struct;

use crate::finding::parsing::dependencies::passed_in::PassedIn;
use stern4rust::finding::parsing::identifiers::Identifiers;

// The parameters a body hands into what it builds.
//
// Handed into a build is a parameter, passed in as `PassedIn` reads it -- as it
// is, wrapped, shared, cloned, converted, or through a local -- that is a field
// of a struct literal, an argument to a function of a type or to a variant --
// `Node::spawn(peer, t)`, `Self::new(t)`, `Watched(t)` --, an argument to a
// builder's `with_*` step, or a name a moving closure captures. A parameter a
// body calls on, hands to a free function or to a method of something else, or
// reads in a borrowing closure, is used where it is, not handed.
//
// Each handed parameter keeps the types it went into, by name: a struct
// literal's type, the type whose function or the variant it was handed to. A
// builder's step or a closure's capture names none.
pub struct HandedParameters {
    passed: PassedIn,
    parameters: BTreeSet<String>,
    handed: BTreeMap<String, BTreeSet<String>>,
}

impl HandedParameters {
    const STEP: &'static str = "with";

    pub fn of(signature: &Signature, body: &Block, owner: &str) -> Self {
        let parameters = signature
            .inputs
            .iter()
            .filter_map(|input| match input {
                FnArg::Typed(typed) => match typed.pat.as_ref() {
                    Pat::Ident(name) => Some(name.ident.to_string()),
                    _ => None,
                },
                FnArg::Receiver(_) => None,
            })
            .collect();
        let mut found = Self {
            passed: PassedIn::of(signature, body, owner),
            parameters,
            handed: BTreeMap::new(),
        };
        found.visit_block(body);
        found
    }

    pub fn contains(&self, parameter: &str) -> bool {
        self.handed.contains_key(parameter)
    }

    // The parameters handed, in order of name.
    pub fn names(&self) -> Vec<&str> {
        self.handed.keys().map(String::as_str).collect()
    }

    // The types a parameter was handed into, or none where it was not handed.
    pub fn targets(&self, parameter: &str) -> Option<&BTreeSet<String>> {
        self.handed.get(parameter)
    }

    // The type a call builds: the one whose function it is, or the variant or
    // tuple struct it names -- none for a free function or a method's own.
    fn built(callee: &Expr) -> Option<String> {
        let Expr::Path(path) = callee else {
            return None;
        };
        let segments: Vec<String> = path
            .path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect();
        let named = match segments.len() {
            1 => segments.first(),
            count => segments.get(count - 2),
        };
        named
            .filter(|name| name.starts_with(char::is_uppercase))
            .cloned()
    }

    fn hand(&mut self, value: &Expr, target: Option<&str>) {
        if self.passed.holds(value) {
            let named = Identifiers::of(self.passed.origin(value).to_token_stream());
            self.take(&named, target);
        }
    }

    fn take(&mut self, named: &BTreeSet<String>, target: Option<&str>) {
        let found: Vec<String> = self.parameters.intersection(named).cloned().collect();
        for parameter in found {
            let targets = self.handed.entry(parameter).or_default();
            targets.extend(target.map(ToString::to_string));
        }
    }
}

impl<'ast> Visit<'ast> for HandedParameters {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Some(target) = Self::built(&call.func) {
            for argument in &call.args {
                self.hand(argument, Some(&target));
            }
        }
        visit_expr_call(self, call);
    }

    fn visit_expr_closure(&mut self, closure: &'ast ExprClosure) {
        if closure.capture.is_some() {
            let named = Identifiers::of(closure.body.to_token_stream());
            self.take(&named, None);
        }
        visit_expr_closure(self, closure);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method.to_string().starts_with(Self::STEP) {
            for argument in &call.args {
                self.hand(argument, None);
            }
        }
        visit_expr_method_call(self, call);
    }

    fn visit_expr_struct(&mut self, literal: &'ast ExprStruct) {
        let target = literal
            .path
            .segments
            .last()
            .map(|last| last.ident.to_string());
        for field in &literal.fields {
            self.hand(&field.expr, target.as_deref());
        }
        visit_expr_struct(self, literal);
    }
}
