# shuck4rust-rules

The rules behind [`cargo-shuck4rust`](https://crates.io/crates/cargo-shuck4rust):
the tests of a Rust workspace and their reach -- how each test is written, and what calls each public item, every file that breaks one named.

This crate is technology-free, as the engine it runs on,
[`stern4rust-core`](https://crates.io/crates/stern4rust-core): it is
`#![no_std]`, and reaches nothing but the source it is handed. It holds
shuck4rust's rules and the tool that names them to the engine; the command,
the shell and the engine are crates of their own.

It is published so that the command can depend on it; it is not a public API,
and its paths and signatures may move in any release. Depend on the binary,
`cargo shuck4rust`.

See the [repository README](https://github.com/umbgtt10/stern4rust) for what
the rules are and how to run them.
