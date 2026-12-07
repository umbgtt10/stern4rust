// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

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
use crate::finding::parsing::identifiers::Identifiers;

// The parameters a body hands into what it builds.
//
// Handed into a build is a parameter, passed in as `PassedIn` reads it -- as it
// is, wrapped, shared, cloned, converted, or through a local -- that is a field
// of a struct literal, an argument to a function of a type or to a variant --
// `Node::spawn(peer, t)`, `Self::new(t)`, `Watched(t)` --, an argument to a
// builder's `with_*` step, or a name a moving closure captures. A parameter a
// body calls on, hands to a free function or to a method of something else, or
// reads in a borrowing closure, is used where it is, not handed.
pub struct HandedParameters {
    passed: PassedIn,
    parameters: BTreeSet<String>,
    handed: BTreeSet<String>,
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
            handed: BTreeSet::new(),
        };
        found.visit_block(body);
        found
    }

    pub fn contains(&self, parameter: &str) -> bool {
        self.handed.contains(parameter)
    }

    fn builds(callee: &Expr) -> bool {
        let Expr::Path(path) = callee else {
            return false;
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
        named.is_some_and(|name| name.starts_with(char::is_uppercase))
    }

    fn hand(&mut self, value: &Expr) {
        if self.passed.holds(value) {
            let named = Identifiers::of(self.passed.origin(value).to_token_stream());
            self.take(&named);
        }
    }

    fn take(&mut self, named: &BTreeSet<String>) {
        let found: Vec<String> = self.parameters.intersection(named).cloned().collect();
        self.handed.extend(found);
    }
}

impl<'ast> Visit<'ast> for HandedParameters {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if Self::builds(&call.func) {
            for argument in &call.args {
                self.hand(argument);
            }
        }
        visit_expr_call(self, call);
    }

    fn visit_expr_closure(&mut self, closure: &'ast ExprClosure) {
        if closure.capture.is_some() {
            let named = Identifiers::of(closure.body.to_token_stream());
            self.take(&named);
        }
        visit_expr_closure(self, closure);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if call.method.to_string().starts_with(Self::STEP) {
            for argument in &call.args {
                self.hand(argument);
            }
        }
        visit_expr_method_call(self, call);
    }

    fn visit_expr_struct(&mut self, literal: &'ast ExprStruct) {
        for field in &literal.fields {
            self.hand(&field.expr);
        }
        visit_expr_struct(self, literal);
    }
}
