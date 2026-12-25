// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

// A dependency enters a type through its constructor: no method or function
// takes one on each call. Judged in every inherent method and associated
// function, every free function and every method a trait declares; a
// constructor, a builder, a factory -- whatever returns a dependency or a type
// that holds one --, a trait's implementation, `main` and a task compose, and
// are not judged. A record that holds a dependency carries it, and is judged as
// the dependency it carries.

use grout4rust_rules::dependencies::dependency_holders::DependencyHolders;
use grout4rust_rules::dependencies::value_markers::ValueMarkers;
use grout4rust_rules::rules::constructor_injection_rule::ConstructorInjectionRule;
use stern4rust::reporting::offence::Offence;
use stern4rust::rule::Rule;
use stern4rust::source::source_file::SourceFile;

const RULE: &str = "constructor-injection";
const TAKE_IT: &str = "take it in a constructor and keep it in a field; compose the parts in main, a builder or a test";

fn check(files: &[(&str, &str)]) -> Vec<Offence> {
    let sources: Vec<SourceFile> = files
        .iter()
        .map(|(path, contents)| SourceFile::new(path, contents))
        .collect();
    let markers = ValueMarkers::of(&sources);
    let holders = DependencyHolders::of(&sources, &markers);
    ConstructorInjectionRule::new(markers, holders).check_workspace(&sources)
}

fn reported(offences: &[Offence]) -> Vec<(&str, usize, Option<&str>)> {
    offences
        .iter()
        .map(|offence| (offence.file(), offence.line(), offence.subject()))
        .collect()
}

#[test]
fn check_of_a_single_file_reports_nothing() {
    // Arrange
    let file = SourceFile::new(
        "src/scanner.rs",
        "pub struct Scanner;\n\nimpl Scanner {\n    pub fn scan(&self, tree: &dyn SourceTree) -> usize {\n        tree.count()\n    }\n}\n",
    );

    // Act
    let offences =
        ConstructorInjectionRule::new(ValueMarkers::default(), DependencyHolders::default())
            .check(&file);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_builder_taking_a_dependency_reports_nothing() {
    // Arrange & Act
    let offences = check(&[(
        "src/app_builder.rs",
        "pub struct AppBuilder {\n    size: usize,\n}\n\nimpl AppBuilder {\n    pub fn traced(self, tracer: &dyn Tracer) -> Self {\n        tracer.trace();\n        self\n    }\n\n    pub fn build(self) -> App {\n        App::new(self.size)\n    }\n}\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_closure_an_iteration_a_stream_or_a_value_taken_on_each_call_reports_nothing()
 {
    // Arrange & Act
    let offences = check(&[(
        "src/scanner.rs",
        "pub struct Scanner;\n\nimpl Scanner {\n    pub fn scan(&self, keep: impl Fn(u8) -> bool, items: impl IntoIterator<Item = u8>, out: &mut dyn Write, label: &dyn Debug) -> usize {\n        0\n    }\n}\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_constructor_of_a_type_holding_no_dependency_reports_nothing() {
    // Arrange & Act
    let offences = check(&[(
        "src/report.rs",
        "pub struct Report {\n    pub lines: usize,\n}\n\nimpl Report {\n    pub fn of(tree: &dyn SourceTree) -> Self {\n        Self { lines: tree.count() }\n    }\n\n    pub fn counted(tree: &dyn SourceTree) -> Report {\n        Report { lines: tree.count() }\n    }\n}\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_constructor_taking_a_dependency_reports_nothing() {
    // Arrange & Act
    let offences = check(&[(
        "src/scanner.rs",
        "pub struct Scanner {\n    tree: Box<dyn SourceTree>,\n}\n\nimpl Scanner {\n    pub fn new(tree: Box<dyn SourceTree>) -> Self {\n        Self { tree }\n    }\n\n    pub fn counted(tree: &dyn SourceTree) -> Result<Self, Failure> {\n        Ok(Self::new(tree.boxed()))\n    }\n\n    pub fn named(tree: Box<dyn SourceTree>) -> Scanner {\n        Scanner { tree }\n    }\n}\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

// A constructor composes even where it keeps nothing: the part is used to
// build the value and dropped, and the type holds no dependency to be a
// factory of.
// A container the workspace declares, and a trait the configuration names as
// data, carry data: the parameter is not a dependency.
#[test]
fn check_workspace_of_a_container_or_a_configured_data_trait_taken_on_each_call_reports_nothing() {
    // Arrange
    let sources = [
        SourceFile::new(
            "src/collection.rs",
            "pub trait Collection {\n    type Item;\n    fn len(&self) -> usize;\n}\n",
        ),
        SourceFile::new(
            "src/editor.rs",
            "pub struct Editor;\n\nimpl Editor {\n    pub fn show(&self, value: impl Numeric, actions: &dyn Collection<Item = u8>) {}\n}\n",
        ),
    ];
    let markers = ValueMarkers::of(&sources).with_data(&[String::from("Numeric")]);
    let holders = DependencyHolders::of(&sources, &markers);

    // Act
    let offences = ConstructorInjectionRule::new(markers, holders).check_workspace(&sources);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

// Another crate's type cannot be read, but the workspace's own can: a part
// handed into another crate's type that the returned type holds, however
// deep, is composed.
#[test]
fn check_workspace_of_a_factory_handing_its_dependency_into_another_crate_s_type_it_returns_reports_nothing()
 {
    // Arrange & Act
    let offences = check(&[
        (
            "src/scheme.rs",
            "pub struct PadrinoScheme {\n    padrino: Padrino,\n}\n\nimpl PadrinoScheme {\n    pub fn sign(&self) {}\n\n    pub fn reobserved(self, observer: Arc<dyn Observer>) -> Self {\n        Self { padrino: Padrino::new(observer) }\n    }\n}\n",
        ),
        (
            "src/scheme_builder.rs",
            "pub struct SchemeBuilder;\n\nimpl SchemeBuilder {\n    pub fn observed(observer: Arc<dyn Observer>) -> PadrinoScheme {\n        PadrinoScheme { padrino: Padrino::new(observer) }\n    }\n}\n",
        ),
    ]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

// What a factory hands into what it builds may be a type no file declares, an
// alias, or a closure: the body says so where the return type cannot.
#[test]
fn check_workspace_of_a_factory_handing_its_dependency_into_what_it_builds_reports_nothing() {
    // Arrange & Act
    let offences = check(&[(
        "src/books.rs",
        "pub struct Books;\n\nimpl Books {\n    pub fn verifying(singles: Box<dyn Singles>, observer: Arc<dyn Observer>) -> Padrino {\n        Padrino::new(singles, observer)\n    }\n\n    pub fn control_factory(&self, observer: Arc<dyn Observer>) -> ControlFactory {\n        Box::new(move || Control::new(observer.clone()))\n    }\n\n    pub fn scheme<T: Tag>(observer: Arc<dyn Observer>) -> Option<BoxedScheme> {\n        Some(Box::new(Scheme::<T>::new(observer)))\n    }\n\n    pub fn watcher(observer: Arc<dyn Observer>) -> impl Fn(u64) {\n        move |height| observer.seen(height)\n    }\n}\n\npub type BoxedScheme = Box<dyn SignatureScheme>;\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_factory_handing_one_dependency_and_calling_another_reports_the_one_called()
{
    // Arrange & Act
    let offences = check(&[(
        "src/recipe.rs",
        "pub struct Recipe;\n\nimpl Recipe {\n    pub fn node(&self, transport: Box<dyn Transport>, clock: &dyn Clock) -> Spawned {\n        Spawned::spawn(transport, clock.now())\n    }\n}\n",
    )]);

    // Assert
    assert_eq!(
        offences
            .iter()
            .map(Offence::description)
            .collect::<Vec<_>>(),
        vec!["`Recipe::node` takes the dependency `clock` (`Clock`) on each call"]
    );
}

#[test]
fn check_workspace_of_a_factory_returning_a_dependency_reports_nothing() {
    // Arrange & Act
    let offences = check(&[
        (
            "src/coordinators.rs",
            "pub struct Coordinators;\n\nimpl Coordinators {\n    pub fn coordinator(&self, observer: Arc<dyn Observer>) -> Box<dyn Coordinator> {\n        Box::new(Watched::new(observer))\n    }\n}\n",
        ),
        (
            "src/coordinator_factory.rs",
            "pub trait CoordinatorFactory {\n    fn coordinator(&self, observer: Arc<dyn Observer>) -> Box<dyn Coordinator>;\n}\n",
        ),
    ]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_factory_returning_a_type_holding_a_holder_reports_nothing() {
    // Arrange & Act
    let offences = check(&[
        (
            "src/protocol.rs",
            "pub struct Protocol {\n    transport: Box<dyn Transport>,\n}\n\nimpl Protocol {\n    pub fn step(&self) {}\n}\n",
        ),
        (
            "src/node.rs",
            "pub enum Node {\n    Task(Rc<RefCell<Protocol>>),\n}\n",
        ),
        (
            "src/recipe.rs",
            "pub struct Recipe;\n\nimpl Recipe {\n    pub fn node(&self, transport: Box<dyn Transport>) -> Node {\n        Node::Task(Rc::new(RefCell::new(self.build(transport))))\n    }\n}\n",
        ),
    ]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_factory_returning_a_type_that_holds_a_dependency_reports_nothing() {
    // Arrange & Act
    let offences = check(&[
        (
            "src/node.rs",
            "pub struct Node {\n    transport: Box<dyn Transport>,\n}\n\nimpl Node {\n    pub fn send(&self) {\n        self.transport.send();\n    }\n}\n",
        ),
        (
            "src/recipe.rs",
            "pub struct Recipe;\n\nimpl Recipe {\n    pub fn node(&self, transport: Box<dyn Transport>) -> Result<Node, Failure> {\n        Ok(Node { transport })\n    }\n}\n\npub fn assembled(transport: Box<dyn Transport>) -> Option<Node> {\n    Some(Node { transport })\n}\n",
        ),
    ]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_free_function_taking_a_dependency_reports_it() {
    // Arrange & Act
    let offences = check(&[(
        "src/parser.rs",
        "pub fn parse_files(\n    tree: &dyn SourceTree,\n    paths: &[String],\n) -> Vec<Parsed> {\n    Vec::new()\n}\n",
    )]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![("src/parser.rs", 2, Some("parse_files"))]
    );
    assert_eq!(
        offences[0].description(),
        "`parse_files` takes the dependency `tree` (`SourceTree`) on each call"
    );
    assert_eq!(offences[0].correction(), TAKE_IT);
}

// Handed on, a part can only be in what comes back if the type returned could
// hold it: a type of the workspace that holds no dependency, or a standard
// value, cannot.
#[test]
fn check_workspace_of_a_function_handing_a_dependency_into_a_value_that_cannot_hold_it_reports_it()
{
    // Arrange & Act
    let offences = check(&[
        (
            "src/config.rs",
            "pub struct Config {\n    pub size: usize,\n}\n\npub enum Failure {\n    Missing,\n}\n\npub struct Verdict {\n    pub passed: bool,\n}\n",
        ),
        (
            "src/loading.rs",
            "pub fn configure(source: &dyn ConfigSource) -> Result<Config, Failure> {\n    Config::load(source)\n}\n\npub fn checked(verifier: &dyn Verifier) -> bool {\n    Certificate::verify(verifier)\n}\n\npub fn saved(store: &dyn Store) -> Result<(), Failure> {\n    Cleaner::remove_from(store)\n}\n\npub fn verdict(verifier: &dyn Verifier) -> Verdict {\n    Verdict { passed: Certificate::check(verifier) }\n}\n",
        ),
    ]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![
            ("src/loading.rs", 1, Some("configure")),
            ("src/loading.rs", 5, Some("checked")),
            ("src/loading.rs", 9, Some("saved")),
            ("src/loading.rs", 13, Some("verdict")),
        ]
    );
}

// A function handing back a type that holds no dependency is no factory: the
// part it took is used and dropped.
#[test]
fn check_workspace_of_a_function_returning_a_type_that_holds_none_reports_its_dependency() {
    // Arrange & Act
    let offences = check(&[
        (
            "src/report.rs",
            "pub struct Report {\n    pub lines: usize,\n}\n",
        ),
        (
            "src/scanner.rs",
            "pub struct Scanner;\n\nimpl Scanner {\n    pub fn scan(&self, tree: &dyn SourceTree) -> Report {\n        Report { lines: tree.count() }\n    }\n}\n",
        ),
    ]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![("src/scanner.rs", 4, Some("Scanner::scan"))]
    );
}

// Handed into something it does not return, the part is stored on a live
// object: that is the setter this rule refuses.
#[test]
fn check_workspace_of_a_method_handing_a_dependency_into_nothing_it_returns_reports_it() {
    // Arrange & Act
    let offences = check(&[(
        "src/registry.rs",
        "pub struct Registry;\n\nimpl Registry {\n    pub fn register(&self, observer: Arc<dyn Observer>) {\n        self.entries.borrow_mut().push(Entry { observer });\n    }\n}\n",
    )]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![("src/registry.rs", 4, Some("Registry::register"))]
    );
}

#[test]
fn check_workspace_of_a_method_taking_a_dependency_reports_it() {
    // Arrange & Act
    let offences = check(&[(
        "src/scanner.rs",
        "pub struct Scanner;\n\nimpl Scanner {\n    pub fn scan(&self, tree: &dyn SourceTree) -> usize {\n        tree.count()\n    }\n}\n",
    )]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![("src/scanner.rs", 4, Some("Scanner::scan"))]
    );
    assert_eq!(offences[0].rule(), RULE);
    assert_eq!(
        offences[0].description(),
        "`Scanner::scan` takes the dependency `tree` (`SourceTree`) on each call"
    );
    assert_eq!(offences[0].correction(), TAKE_IT);
}

#[test]
fn check_workspace_of_a_method_taking_a_parameter_bounded_by_behaviour_reports_it() {
    // Arrange & Act
    let offences = check(&[(
        "src/store_reader.rs",
        "pub struct StoreReader<S: Store> {\n    size: usize,\n    kind: PhantomData<S>,\n}\n\nimpl<S: Store> StoreReader<S> {\n    pub fn read(&self, store: &S) -> u8 {\n        store.get()\n    }\n\n    pub fn write<L>(&self, ledger: L) where L: Ledger + Clone {\n        ledger.put();\n    }\n}\n",
    )]);

    // Assert
    assert_eq!(
        offences
            .iter()
            .map(Offence::description)
            .collect::<Vec<_>>(),
        vec![
            "`StoreReader::read` takes the dependency `store` (`Store`) on each call",
            "`StoreReader::write` takes the dependency `ledger` (`Ledger`) on each call",
        ]
    );
}

#[test]
fn check_workspace_of_a_method_taking_a_record_holding_a_dependency_reports_it() {
    // Arrange & Act
    let offences = check(&[
        (
            "src/context.rs",
            "pub struct Context<'a> {\n    pub height: u64,\n    pub verifier: &'a dyn Verifier,\n}\n",
        ),
        (
            "src/door.rs",
            "pub struct Door;\n\nimpl Door {\n    pub fn judged(&self, context: &Context<'_>) -> bool {\n        context.verifier.verify(context.height)\n    }\n}\n",
        ),
    ]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![("src/door.rs", 4, Some("Door::judged"))]
    );
    assert_eq!(
        offences[0].description(),
        "`Door::judged` takes `context` (`Context`), which holds the dependency `verifier`, on each call"
    );
    assert_eq!(
        offences[0].correction(),
        "hand `verifier` to a constructor and keep only data in `Context`"
    );
}

#[test]
fn check_workspace_of_a_method_taking_an_object_holding_a_dependency_reports_nothing() {
    // Arrange & Act
    let offences = check(&[
        (
            "src/state.rs",
            "pub struct State {\n    store: Box<dyn Store>,\n}\n\nimpl State {\n    pub fn height(&self) -> u64 {\n        self.store.height()\n    }\n}\n",
        ),
        (
            "src/planner.rs",
            "pub struct Planner;\n\nimpl Planner {\n    pub fn plan(&self, state: &State) -> u64 {\n        state.height()\n    }\n}\n",
        ),
    ]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_method_taking_two_dependencies_reports_each() {
    // Arrange & Act
    let offences = check(&[(
        "src/scanner.rs",
        "pub struct Scanner;\n\nimpl Scanner {\n    pub fn scan(\n        &self,\n        tree: &dyn SourceTree,\n        clock: Arc<dyn Clock>,\n    ) -> usize {\n        tree.count()\n    }\n}\n",
    )]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![
            ("src/scanner.rs", 6, Some("Scanner::scan")),
            ("src/scanner.rs", 7, Some("Scanner::scan")),
        ]
    );
}

// `with_reporter(self, ..) -> Self` composes: the part goes into the type it
// returns. On a type holding no dependency, it is a part used and dropped.
#[test]
fn check_workspace_of_a_step_returning_its_own_type_reports_only_where_the_type_holds_no_dependency()
 {
    // Arrange & Act
    let offences = check(&[
        (
            "src/app.rs",
            "pub struct App {\n    reporter: Box<dyn Reporter>,\n}\n\nimpl App {\n    pub fn with_reporter(self, reporter: Box<dyn Reporter>) -> Self {\n        Self { reporter }\n    }\n}\n",
        ),
        (
            "src/count.rs",
            "pub struct Count {\n    seen: usize,\n}\n\nimpl Count {\n    pub fn traced(self, tracer: &dyn Tracer) -> Self {\n        tracer.trace();\n        self\n    }\n\n    pub fn recounted(self, tracer: Box<dyn Tracer>) -> Self {\n        Self { seen: Seen::by(tracer) }\n    }\n}\n",
        ),
    ]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![
            ("src/count.rs", 6, Some("Count::traced")),
            ("src/count.rs", 11, Some("Count::recounted")),
        ]
    );
}

#[test]
fn check_workspace_of_a_test_module_or_a_test_file_reports_nothing() {
    // Arrange & Act
    let offences = check(&[
        (
            "src/scanner.rs",
            "pub struct Scanner;\n\n#[cfg(test)]\nmod tests {\n    pub fn scanned(tree: &dyn SourceTree) -> usize {\n        tree.count()\n    }\n}\n",
        ),
        (
            "tests/scanner_tests.rs",
            "fn scanned(tree: &dyn SourceTree) -> usize {\n    tree.count()\n}\n",
        ),
    ]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_a_trait_declaration_taking_a_dependency_reports_it() {
    // Arrange & Act
    let offences = check(&[(
        "src/door.rs",
        "pub trait Door {\n    fn handle(&self, observer: &dyn Observer) -> bool;\n}\n",
    )]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![("src/door.rs", 2, Some("Door::handle"))]
    );
    assert_eq!(
        offences[0].description(),
        "`Door::handle` takes the dependency `observer` (`Observer`) on each call"
    );
    assert_eq!(
        offences[0].correction(),
        "let each implementation take it in its constructor and keep it in a field"
    );
}

#[test]
fn check_workspace_of_a_trait_implementation_taking_a_dependency_reports_nothing() {
    // Arrange & Act
    let offences = check(&[(
        "src/gate.rs",
        "pub struct SternGate;\n\nimpl Gate for SternGate {\n    fn run(&self, runner: &dyn CommandRunner) -> bool {\n        runner.run()\n    }\n}\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn check_workspace_of_an_associated_function_taking_a_dependency_reports_it() {
    // Arrange & Act
    let offences = check(&[(
        "src/header_source.rs",
        "pub struct HeaderSource;\n\nimpl HeaderSource {\n    pub fn read(source_tree: &dyn SourceTree, path: &str) -> Vec<String> {\n        source_tree.lines(path)\n    }\n}\n",
    )]);

    // Assert
    assert_eq!(
        reported(&offences),
        vec![("src/header_source.rs", 4, Some("HeaderSource::read"))]
    );
}

#[test]
fn check_workspace_of_main_and_tasks_taking_dependencies_reports_nothing() {
    // Arrange & Act
    let offences = check(&[(
        "src/main.rs",
        "fn main() {}\n\n#[embassy_executor::task]\nasync fn net_task(link: &'static dyn LinkControl) {\n    link.run().await\n}\n\n#[tokio::main]\nasync fn served(store: &'static dyn Store) {}\n",
    )]);

    // Assert
    assert!(offences.is_empty(), "expected none, got {offences:?}");
}

#[test]
fn explanation_shows_a_method_taking_its_part_and_a_constructor_taking_it() {
    // Arrange & Act
    let explanation =
        ConstructorInjectionRule::new(ValueMarkers::default(), DependencyHolders::default())
            .explanation();

    // Assert
    assert_eq!(explanation.name, RULE);
    assert!(
        explanation
            .breaks
            .contains("scan(&self, tree: &dyn SourceTree)")
    );
    assert!(
        explanation
            .instead
            .contains("new(tree: Box<dyn SourceTree>)")
    );
}

#[test]
fn is_configured_for_a_rule_that_needs_nothing_returns_true() {
    // Arrange & Act
    let configured =
        ConstructorInjectionRule::new(ValueMarkers::default(), DependencyHolders::default())
            .is_configured();

    // Assert
    assert!(configured);
}

#[test]
fn name_is_the_kebab_case_rule_name_used_in_the_report() {
    // Arrange & Act
    let name =
        ConstructorInjectionRule::new(ValueMarkers::default(), DependencyHolders::default()).name();

    // Assert
    assert_eq!(name, RULE);
}

// A rule that is always configured has nothing to ask for, and says so rather
// than inventing a requirement it does not have.
#[test]
fn requirement_of_a_rule_that_needs_nothing_is_none() {
    // Arrange & Act
    let requirement =
        ConstructorInjectionRule::new(ValueMarkers::default(), DependencyHolders::default())
            .requirement();

    // Assert
    assert!(requirement.is_none());
}
