# R041-ADR-ConstructorInjectionRule

- **Status:** Accepted, 2026-12-07; amended 2026-12-07 (0.27.1) -- containers, configured data traits, serialisation
  streams, and factories into another crate's type
- **Date:** 2026-12-07

## Context

The house standard says *"ALL dependencies are injected through the SINGLE constructor and stored in the struct"*.
[R038](R038-ADR-InjectedDependenciesRule.md) holds half of it: a field declared as a trait receives only what the
caller passed in. The other half went unchecked. A dependency can enter a type without ever being a field -- handed
to a method on every call, `scan(&self, tree: &dyn SourceTree)` -- and then the type never declares its
collaborator: its constructor hides it, every caller must find one, nothing says the same part comes each time, and
the test seam is spread over every call site.

Rust offers more ways to inject a part than any other house language: a constructor, a builder step, a record filled
by a literal, a method parameter, a type parameter, a global; dispatched statically or dynamically; owned, shared or
borrowed. The owner, 2026-12-05 and 2026-12-07: limit the ways, and refuse a dependency in a method altogether while
allowing it in a constructor -- built in stern, released, and the house's repositories brought level with it.

## Decision

**A dependency enters a type through its constructor: no method or function takes one on each call.**

- **A dependency** is a parameter whose type is a seam -- R038's: a `dyn Trait`, an `impl Trait` or a type parameter
  bounded by a trait, inline or in a `where` clause, as it is or wrapped in `Box`, `Rc`, `Arc`, `Option`, `Vec` or a
  reference -- bounded by at least one trait that says what a part does. Not one: a trait that is a value trait or a
  value marker (R038's amendment); a closure or a future (`Fn`, `FnMut`, `FnOnce`, `Future`), an algorithm or a
  computation handed in; a conversion, an iteration or a byte stream (`Into`, `IntoIterator`, `Iterator`,
  `DoubleEndedIterator`, `ExactSizeIterator`, `Borrow`, `ToString`, `Read`, `Write`, `BufRead` and the async
  `AsyncRead`, `AsyncWrite`, `AsyncBufRead`), the data itself in another form or on its way; `?Sized` and `Unpin`.
- **A record that holds a dependency carries it.** A struct with no behaviour and no build -- a record, as
  [R035](R035-ADR-RecordsAndObjectsRule.md) shapes it -- with a field that would be a dependency as a parameter is
  judged as the dependency it carries, wherever it is handed. Without this, wrapping the part in a context record
  passes. The records are read from every member of the workspace, as value markers are.
- **Judged:** in `src/`, every inherent method and associated function, every free function, and every method a trait
  declares. A trait's implementations follow its signature, and are judged once, at the declaration; one of a trait
  another crate declares is that crate's.
- **Not judged, as they compose:**
  - a constructor -- [R027](R027-ADR-OrderedImplFunctionsRule.md)'s definition, no receiver and a return type naming
    `Self` or the type -- and a trait method of that shape;
  - a builder's methods -- a type whose `build(self)` returns another type -- as R038 leaves them;
  - a factory: a function whose return type holds, anywhere, a dependency or a type that holds one, through its
    fields however deep --
    `coordinator(&self, observer) -> Box<dyn Coordinator>`, `node(&self, transport) -> Result<Node, Failure>`, and a
    step `with_reporter(self, reporter) -> Self` on a type that holds its reporter;
  - a parameter its body hands into what it builds -- a field of a struct literal, an argument to a type's function
    or a variant (`Padrino::new(singles, observer)`, `Node::spawn(peer, transport)`), a builder's `with_*` step, a
    name a moving closure captures -- where the function returns a type that could hold it: one the workspace does
    not declare (another crate's, an alias, a type parameter) or a closure. The return type cannot say it where the
    built type is another crate's, an alias or a closure; the body can. A standard value, or a type of the workspace
    that holds no dependency, cannot hold the part, so handing it there is using it: `Config::load(source)` returning
    a `Config`, `Self::remove_from(store)` returning `Result<(), Failure>`. Handed into nothing the function returns,
    the part is stored on a live object: the setter this rule refuses;
  - `main`, and a function marked `main` or `task` -- `#[tokio::main]`, `#[embassy_executor::task]` -- where a
    program and its tasks are put together.

One offence per parameter:

| offence | correction |
|---|---|
| `` `Scanner::scan` takes the dependency `tree` (`SourceTree`) on each call `` | `take it in a constructor and keep it in a field; compose the parts in main, a builder or a test` |
| `` `Door::handle` takes the dependency `observer` (`Observer`) on each call `` (a trait's declaration) | `let each implementation take it in its constructor and keep it in a field` |
| `` `Door::judged` takes `context` (`Context`), which holds the dependency `verifier`, on each call `` | ``hand `verifier` to a constructor and keep only data in `Context` `` |

Exempt: `tests/`, `benches/` and `examples/` -- a test is a composition root -- and generated code a package excludes.

**The ways a dependency enters, then, are four:** a constructor's parameter kept in a field (owned, shared, borrowed
for the type's lifetime, or a type parameter); a builder's step; a record of parts handed to a constructor; a
factory handing what it takes to what it returns.

*Amended in 0.27.1, the same day,* from what the etheram repositories' baselines held: a container the workspace
declares -- a trait with an associated `Item`, as `Iterator` has -- is data, as `Iterator` is; a trait another crate
declares is data where `stern4rust.toml`'s `data-traits` names it (egui's `Numeric`, the number a field edits, and
`Widget`, an element handed over to be drawn); serde's `Serializer` and `Deserializer` are streams; and a part handed
into another crate's type is composed where the returned type holds that type through its fields --
`PadrinoSchemeBuilder` founds a `PadrinoSignatureScheme` around Padrino's `Padrino`. A type of the workspace's own is
still judged by what it holds, so `Config::load(source)` returning a `Config` stays a use.

## Forcing constraints / Evidence

A census on 2026-12-07, read-only, over the 26 repositories that carry a `stern4rust.toml`, each at its GitHub main,
with a probe on stern's own `ValueMarkers`: about 200 parameters the rule refuses, in 15 of them -- none in the
bookkeepers Cartel, Padrino and Beggar, nor in ten of the tools; most in the two protocol repositories and the three
firmware repositories, where flash access, storage adapters, a watchdog and observers are handed in on each call.
Beside them, about 800 constructor parameters, 30 builder steps, 43 factories and 37 trait implementations that
compose, and 169 closures. The rule itself, run over the same 26 before its release: 162 parameters in 14 -- one in
this repository, fixed with the rule; 15 in four tools, Faction and one other repository; 147 in the eight etheram
repositories.

The rule's first run over them found the factories a return type cannot show -- `PadrinoSchemeBuilder`'s builders
returning a scheme of another crate's, a control factory returning a closure, a test recipe spawning a node around
its transport -- and the body-read exemption above answers them. The census settled two things the proposal had
left open. **A dependency borrowed into a field stays allowed:** 280
fields hold one as `&'a dyn Trait`, and nearly all are constructor injection by borrow -- every gate in every xtask
holds `&'a dyn CommandRunner` -- so refusing them would refuse the house's own pattern. **A `&'static` parameter
gets no exemption:** the firmware's bootstrap functions take their parts as `&'static dyn Trait`, and the cure -- a
type built with the parts and a `run(self)` -- costs a board nothing.

## Rejected alternatives

**Refusing a borrowed dependency in a field.** It would close the loophole of a short-lived object built around a
borrowed part on every call, and refuse 280 fields of constructor injection to do it.

**Exempting `&'static` parameters.** The embedded idiom for parts that live as long as the program, and a hole every
method could use.

**Judging every implementation of a trait.** Its signature is the trait's: the offence would be stated once per
implementation, and a foreign trait's -- `Gate::run(&self, runner)` -- could not be answered at all.

**A skip for repositories not yet level.** A skip of a rule an older stern does not know is an error there; a
baseline's entries an older stern cannot match are reported as stale and fail nothing, and a baseline keeps the rule
live for the code not yet written.

## Consequences

**A type's collaborators are in its constructor's signature, and nowhere else.** A per-call observer becomes a field;
a trait declaring a part on each call has its implementations take it at construction; a context record keeps data
and hands its parts to constructors.

**The cost on a board is a field.** A part held rather than lent is a fat pointer, 8 bytes on a 32-bit target, at
construction: no allocation per call, and none at all for a part that lives in a static.

### What this rule does not catch

- **A closure capturing a collaborator.** A closure is an algorithm handed in; what it captured is not seen.
- **A concrete collaborator handed in on each call** -- `plan(&self, state: &State)`, where `State` is an object
  holding its own parts. The rule judges seams, as R038 does, not whether a concrete type should have been one.
- **A global**, and **a short-lived object built around a borrowed part** on each call.
- **A part handed to a function of another crate's type that returns another crate's type**: a build and a use read
  alike there, and the rule takes it as a build.

A part handed on inside a macro's arguments -- `vec![Scheme::new(observer)]` -- is not seen, as no rule reads a
macro's arguments, and is reported as taken.
