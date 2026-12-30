# style: house-style linters for Lean 4

Nine command linters, a check on their switches and a whole-build audit, one Lake package, no Mathlib dependency (it
builds against `Lean` alone; the vocabulary names Mathlib's syntax kinds as strings, so it fits Mathlib projects too).
Toolchain: see `lean-toolchain`; a consumer must be on the same Lean version.

| Option (all on by default) | File | Enforces |
| --- | --- | --- |
| `linter.allowlist` | `Style/Allowlist.lean` | every syntax kind and token is on the vocabulary in `Style/Vocabulary.lean`; a rejected one names what to write instead |
| `linter.casing` | `Style/Casing.lean` | types and claims `UpperCamel`, other definitions `lowerCamel`, theorems start lower case; no `_` in type or definition names |
| `linter.header` | `Style/Header.lean` | a file's `namespace` is a prefix of its module path (less the lib root); no comments but docstrings and `-- Exercise:` hints |
| `linter.layout` | `Style/Layout.lean` | every folder `X/` holding a module has a sibling `X.lean` |
| `linter.length` | `Style/Length.lean` | a file holds at most `linter.length.limit` (150) lines, except the shrinking list `linter.length.long` |
| `linter.pattern` | `Style/Pattern.lean` | no `by exact`, `¬ (a = b)`, `∀ x, x ∈ s → p`, nor `h`-style names (`h`, `h1`, `hx`, `h_le`) |
| `linter.repeats` | `Style/Repeat.lean` | no window of three proof lines recurs in one file |
| `linter.shape` | `Style/Shape.lean` | declarations laid out one idea per line: keyword, name, binders, `:`, statement, `:=`, body, each in its column; one tactic per line; lists across lines; at most 14 tactics per declaration |
| `linter.types` | `Style/Types.lean` | one `structure`, `inductive` or `class` to a file, which is named for it; a lone private type may serve a file named for a function |
| (no switch) | `Style/Waived.lean` | a linter that is off has its reason in `linter.waived`, and a reason goes when its linter comes on |
| | `Style/Page.lean` | (no linter) the source lines and positions the others read |
| | `Style/Vocabulary.lean` | (no linter) the allowed kinds, tokens and the hints |

## Use it

1. Require the package in your `lakefile.toml`:

   ```toml
   [[require]]
   name = "style"
   git = "https://github.com/krukah/lint.git"
   subDir = "lean"
   rev = "main"
   ```

   then `lake update style`.

2. `import Style` where every module you want linted sees it. A linter registered by `initialize` runs on every
   module that imports it, directly or through any chain of imports, and on no other. The simplest wiring is one
   module at the bottom of your import graph (mccfr uses `Mccfr/Info.lean`, the type everything builds on) that
   starts with `import Style`; or put `import Style` at the top of each file. Modules that never reach `Style`
   are not linted.

3. `lake build --wfail` turns every finding into a failure.

## Configure it

Set options per `[[lean_lib]]` (or package-wide under `[leanOptions]`). Use the `weak.` prefix: Lake passes each
option to every module of the lib, and `weak.` lets the modules that do not import `Style` ignore it.

Every linter is on. Turn one off for a lib only with the reason, or `Style/Waived.lean` fails the build:

```toml
[[lean_lib]]
name = "Tests"
[lean_lib.leanOptions]
weak.linter.header = false
weak.linter.length = false
weak.linter.waived = "header, length: each file is one long table of cases"
```

One reason covers the linters named before its `:`, and `;` starts the next. A new library starts with none off: copying
another's list is how a rule gets lost. For one command, use `set_option linter.shape false in`.

Settings beyond on and off:

| Option | Type | Default | Meaning |
| --- | --- | --- | --- |
| `linter.length.limit` | `Nat` | `150` | the most lines a file holds |
| `linter.length.long` | `String` | `""` | modules already past the limit, separated by commas or whitespace; a listed module that fits is flagged so the list only shrinks |
| `linter.waived` | `String` | `""` | the linters that are off, with the reasons: `casing: the reason; header, layout: another` |
| `linter.allowlist.kinds` | `String` | `""` | syntax kinds to admit beyond the vocabulary, whitespace-separated, as `Lean.Name.toString` prints them |
| `linter.allowlist.atoms` | `String` | `""` | tokens to admit beyond the vocabulary, whitespace-separated |

```toml
[[lean_lib]]
name = "Mccfr"
leanOptions = { weak.linter.length.long = "Mccfr.Simplex.Mean, Mccfr.Simplex.Support" }
```

TOML cannot hold both `linter.length = false` and `linter.length.long = "…"` in one table (the first makes
`linter.length` a value, the second needs it a table); you never need both, since the list means nothing with the
linter off.

## Audit a whole build

A linter sees one file. `lake exe audit` reads the built library and finds what only the whole shows:

| Finding | Means |
| --- | --- |
| `unlinted` | the module never reaches `import Style`, so no linter has run on it |
| `unused` | nothing uses the declaration: delete it, or check it |
| `private` | only its own file uses it: make it `private` |

```bash
lake build
lake exe audit Solver Solver.Main Solver.Test.Nest  # prefixes, then every root: executables and tests
lake exe audit --linted Nlhe Nlhe                   # a library of theorems: only `unlinted`
```

Fields, constructors and instances answer for nothing, and neither does a root. It exits 1 if it finds anything, so CI
can run it after the build.

## Fix shapes automatically

`shape.py FILE...` rewrites files until the shape linter has nothing left it can fix (all but the tactic budget).
It also lines up what no linter checks: the patterns and `=>` of adjacent one-line match arms, and the names,
binders and `:` of adjacent one-line constructors.
Run it from the consumer's root, where `lake env lean` sees `Style`:

```bash
python3 .lake/packages/style/lean/shape.py src/Foo.lean
```

## Develop

`lake build --wfail` builds `Style` and `StyleTest`, whose `#guard_msgs` and `#guard` commands are the tests.
