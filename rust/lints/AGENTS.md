# lints

Ported from the `novig` monorepo's `rust/lints`, minus the two rules that read
that repo's layout (`sql-in-shared`, the UUID boundary pass). Rules live in two
places, and each rule lives in exactly one of them:

| Home | Expresses | Opt out with |
|---|---|---|
| `[workspace.lints.clippy]` in the root `Cargo.toml` | a lint the compiler already knows | `#[allow(clippy::…)]` and a comment |
| this crate | a shape in the AST, or a comment | `// lint:allow(<rule>) <reason>` |

## What gates a PR

Every rule, on every file a diff touches. No rule is optional: one that enforces
nothing is documentation. The comment rules judge the comment blocks the diff
reaches; every other rule judges the whole file. A file the PR creates, renames,
or moves answers for every line. The standing count of each of these rules is
zero, so a PR pays only for what it writes.

## The standing count

Zero, for every gating rule, across every tracked file — `--all` reports no
violations. Keep it there: there is no baseline file and there will not be one,
and no `lint:allow` stands anywhere in the repo.

## free-function

A function is free when nothing owns it — its home is a file or a module, not
an `impl` or a `trait`. Hang it on a type: a method when it has a receiver, an
associated function when it constructs or relates to one type, a trait when
several types answer the same question. `foo(x)` hides what `x.foo()` states.

Exempt: `fn main`, a `#[test]` function, a `#[proc_macro*]` entry point, and a
function whose macro requires a bare `fn` — `#[component]`, `#[server]` and
`#[island]`, in `FRAMEWORK_ATTRIBUTES`. The rule skips `benches/`, where
`criterion_group!` takes a path to a bare `fn`.

It does **not** skip `crates/client`. A Leptos `#[component]` is already exempt;
every other helper in that crate is a free function like any other, and 163 of
the 458 live there.

## one-type-per-file

A file holds one type. The rule judges a **module body** — the file's own scope
or an inline `mod` — and counts **families**: a trait and the types beside it
that implement it. The **namesake** owns the body, so `size.rs` belongs to
`Size` whatever else it holds; failing a namesake, the largest family owns it,
and two of a size, the one declared first. Every other type is a violation, and
the report names the family it lost to.

Every declaration counts: private types, markers, test fixtures, and types
inside a function body all crowd the body that holds them. A PR that touches a
file answers for every type in it, not just the lines it changed.

Scoped out of `crates/client`: a Leptos file holds the component and the types
it renders.

Two ways out, in order:

1. **Design.** Move the type to its own file, or let the trait it implements
   gather it. A fix that changes the code beats one that annotates it.
2. **`// lint:allow(one-type-per-file) <reason>`** above the declaration.

## pub-field

A struct keeps its fields to itself. Every visibility modifier exposes one, so
`pub(crate)` and `pub(super)` answer to the rule exactly as `pub` does. Read a
field through an accessor, and build the struct through `From`, `new`, or a
builder.

A tuple field answers to nothing. `Foo(Inner)` is the house newtype, and it is
read by destructuring, not by `.0`.

Scoped out of `crates/client`: the `view!` macro fills a props struct field by
field.

## field-access

`self.j` is read as `self.j()`, everywhere: any receiver, test code, and the
token tree of a macro (`format!("{}", self.j)`). The one exempt site is the
accessor's own body — a function whose only parameter is `self` and whose body
is `self.f`, `&self.f`, `&mut self.f`, or one argument-free method on it
(`self.f.as_slice()`). Writes go through `f_mut()`, or better, rebuild by value
(`Self { f, ..self }`) or fold a step method (`Hamerly::fold`). A tuple index
(`self.0`) answers to nothing.

Only an own type answers: the receiver is `self`, or a struct in the same file
declares the field. A foreign type's field (syn's `sig.ident`, a petgraph
`Node`'s `weight`) has no accessor to call, so it is read as it is.

Two ways out, in order:

1. **A DTO derive.** A struct that a wire format, a database driver, a
   framework, or a CLI parser fills field by field is a boundary DTO, and the
   derive is the machine-readable mark of one: `Serialize`, `Deserialize`,
   `FromRow`, `QueryRow`, `IntoParams`, `ToSchema`, `FromRef`, `Parser`,
   `Args`, `Subcommand`. A struct that carries domain logic gets private fields
   even when it derives one of these.
2. **`// lint:allow(pub-field) <reason>`**. Over the struct it exempts every
   field; over one field it exempts that field.

## branch-complexity

Every function, method, and closure scores by its branches: one point to enter,
plus one for each `if`, loop, `&&`, `||`, match guard, and `let`-else. A `match`
arm counts only when its body branches further, so an exhaustive `match` over a
domain enum scores 1 and a dispatch table needs no exemption. A `?` scores
nothing. A nested closure scores as its own unit.

A file fails when a unit scores above 15. `--all --census` ranks every unit,
worst first.

## wiring-file and entry-file

A file that Cargo or the module tree names holds no logic of its own.

`wiring-file` judges `lib.rs` and `mod.rs`. The file may hold `mod a;`, a `use`,
a re-export, an `extern crate`, an attribute, and a comment. Every other item
fails: a `fn`, a type, a `const`, a `static`, an `impl`, a macro invocation, an
inline `mod a { … }` with a body, a `#[cfg(test)] mod tests` included. Rust
keeps one exception: a `#[proc_macro*]` function must sit in the crate root.
`entry-file` judges `main.rs` and allows the same wiring, plus `fn main`.

Move the item to its own file and re-export it.

Note the tension with the root `CLAUDE.md`, which asks a `mod.rs` to carry
`pub use module::*;` — a re-export, which the rule allows. It is the `const`,
the `impl`, and the inline `mod tests` that fail.

## happy-path-log

Each INFO emit a diff adds, outside test code: `info!`, `tracing::info!`,
`log::info!`, a macro in `LEVELED_MACROS` led by `info` (`flog!(info, ..)`), an
attribute in `INFO_ATTRIBUTES` (`#[stopwatch]`), and in TypeScript a
`.log`/`.info` call on `console` or a `*logger`. Only lines the diff changed
answer; `--all` judges every line. Rust skips `tests/`, `tests.rs`, `*_test.rs`
and `benches/`; TypeScript skips specs, tests, fixtures and `scripts/`, under
the prefixes in `TS_ROOTS` (every path, by default). Keep an audit line with
`// lint:allow(happy-path-log) <reason>` directly above it.

## blank-line

Blank lines go between blocks, never inside them. A function body holds none,
nested expressions and closures included; one that needs sections is several
functions. Between items the reverse holds: a block (a `fn`, `impl`, `trait`,
`struct`, `enum`, `union` or `mod` with a body) that spans lines is set apart
from the block below it, and an `impl` or `trait` sets its associated types and
constants apart from its first function.

Bare signatures and one-line items may cuddle. An item declared inside a body
may stand apart. String literals, comments and macro input answer to nothing.
Rust only; rustfmt enforces neither half.

## Test rules

`test-home`, `test-cfg`, `test-ignore` and `test-harness` hold a crate to one
test layout. A file a diff touches answers for the whole
file, and a package a diff touches answers for its manifest. `TestCode` in
`test_rules/test_code.rs` is the one judge of test code; the comment rules ask
it too. Add a test mark or a `cfg` form there.

- A directory module's wiring file (`lib.rs`, `mod.rs`, or `foo.rs` beside
  `foo/`) declares a bare `#[cfg(test)] mod tests;`, and the suite is
  `tests.rs` or `tests/mod.rs`. No inline `mod tests { … }`, no `*_test.rs`,
  no test module by another name, no Cargo `tests/` target (`test-home`).
- `cfg(test)` appears nowhere else, and no `cfg!(test)` branches. A shared
  fixture takes `#[cfg(any(test, feature = "fixtures"))]` (`test-cfg`).
- No `#[ignore]` (`test-ignore`).
- A library sets `[lib] test = false` exactly when its lib tree has no tests,
  every binary sets `test = false`, and every library sets `doctest = false`
  (`test-harness`, reported at the manifest).

`FIXTURE_FEATURE` in `test_code.rs`, `SERVICE_HOME` in `test_file.rs` and
`SUITE_FEATURE` in `walk.rs` are what a repo names for itself. A manifest takes
`# lint:allow(test-harness) <reason>` above a table or atop the file.

## Scoping a rule out of a path

`SCOPED_OUT` in `repo.rs` maps a rule to the path prefixes it skips. It is the
only place a rule learns about the repo's layout, and every entry carries its
reason beside it.

Two prefixes sit there today. `crates/client` skips `one-type-per-file` and
`pub-field`. `benches` skips `free-function`. Nothing else is scoped out, this
crate included: it passes every rule it enforces.

## Layout

The crate holds itself to its own rules, so `lib.rs`, `main.rs` and each
`mod.rs` only wire modules together, and every function hangs on a type.

| File | Holds |
|---|---|
| `rules.rs` | every rule name, the comment caps |
| `lint.rs` | `Language::lint_file`, the one entry point |
| `block.rs`, `check.rs` | a comment `Block`: how one is read, and the comment rules it answers to |
| `directive.rs` | `lint:allow` parsing |
| `entry.rs`, `crowd_dir.rs` | `wiring-file` / `entry-file`, and `Violation::crowding` |
| `diff.rs` | `Diff`: the lines a unified diff adds |
| `happy_path_log/` | `happy-path-log`; its constants name the repo's log macros and TypeScript roots |
| `blank_line/` | `blank-line` |
| `complexity/`, `shape/` | `branch-complexity`, and the AST shape rules; `language.rs` in each holds the `impl Language` |
| `test_rules/` | the test-layout rules, `TestCode`, and the Cargo package model they read |
| `args.rs`, `repo.rs`, `lints_error.rs` | CLI flags, the git checkout and its scoped-out paths, `LintsError`; in the library, so `tests/` reaches them |
| `census.rs` | the binary's `--census` |
| `tests/`, `*/tests.rs` | each suite, declared from its directory's wiring file |

## Adding a rule

A shape rule is a node kind and a predicate. Add the variant to `shape::Kind`,
its node kind to `Scan::kind`, and the rule name to `RULES` in `rules.rs`. It
gates from the commit that adds it, so measure it with `--all --only` against the
repos that pin this one before it merges.

Test it against the workspace before you ship it. A rule that fires on a correct
file teaches people to suppress rules.
