# stern4rust-core

The engine behind
[`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust),
[`cargo-grout4rust`](https://crates.io/crates/cargo-grout4rust) and
[`cargo-shuck4rust`](https://crates.io/crates/cargo-shuck4rust): a Rust
workspace held to its house rules, every file that breaks one named. It runs one
tool at a time, its rules from that tool's crate --
[`stern4rust-rules`](https://crates.io/crates/stern4rust-rules),
[`grout4rust-rules`](https://crates.io/crates/grout4rust-rules),
[`shuck4rust-rules`](https://crates.io/crates/shuck4rust-rules) -- and holds the
runner, the settings, the baselines, the report, `readable-source` and the
readers the tools share.

This crate is the technology-free half of the three tools. It is `#![no_std]`
and reaches the file system, `cargo metadata`, TOML, JSON and stdout only
through the ports it declares beside what they serve, which
[`stern4rust-cli`](https://crates.io/crates/stern4rust-cli) implements. It is
published so that the commands can depend on it; it is not a public API, and its
paths and signatures may move in any release. Depend on the binaries.

See the [repository README](https://github.com/umbgtt10/stern4rust) for what
the rules are and how to run them.
