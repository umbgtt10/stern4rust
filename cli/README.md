# stern4rust-cli

The shell [`cargo-stern4rust`](https://crates.io/crates/cargo-stern4rust),
[`cargo-grout4rust`](https://crates.io/crates/cargo-grout4rust) and
[`cargo-shuck4rust`](https://crates.io/crates/cargo-shuck4rust) share: their
arguments, their entry point over a tool, the TOML configuration, the JSON
report, `cargo metadata` and the real file system -- everything the engine,
[`stern4rust-core`](https://crates.io/crates/stern4rust-core), reaches the
machine through. Each command is a `main` that hands this shell its tool.

It is published so that the three commands can depend on it; it is not a public
API, and its paths and signatures may move in any release. Depend on the
binaries.

See the [repository README](https://github.com/umbgtt10/stern4rust) for what
the rules are and how to run them.
