# stern4rust-rules

The rules behind [`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust):
the shape and the style of a Rust workspace -- its layout, its manifests, its headers and how its source reads, every file that breaks one named.

This crate is technology-free, as the engine it runs on,
[`stern4rust-core`](https://crates.io/crates/stern4rust-core): it is
`#![no_std]`, and reaches nothing but the source it is handed. It holds
stern4rust's rules and the tool that names them to the engine; the command,
the shell and the engine are crates of their own.

It is published so that the command can depend on it; it is not a public API,
and its paths and signatures may move in any release. Depend on the binary,
`cargo stern4rust`.

See the [repository README](https://github.com/umbgtt10/stern4rust) for what
the rules are and how to run them.
