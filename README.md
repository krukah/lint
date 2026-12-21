# lint

One way to write each thing: the home of every house style. A
[treefmt](https://treefmt.com) formatter that rewrites what it can and fails on
the rest, so semantically equal code converges on one spelling, plus the Rust
house style in [rust/](rust).

| Step | Does |
|---|---|
| deadnix | deletes unused bindings and lambda arguments |
| statix | rewrites anti-patterns (`x = x;` → `inherit x;`, …), fails on the rest |
| nixfmt `--strict` | layout from the syntax tree alone, not the input's line breaks |
| keep-sorted | sorts lines between `keep-sorted` markers |
| ast-grep ([rules.nix](rules.nix)) | bans `with`, `rec`, `<nixpkgs>`, `pkgs.lib`, `builtins.X` when `lib.X` exists, impure builtins, `"${pkg}/bin/x"`, empty-branch `if`, string `+`; `mkForce`/`mkOverride` need a same-line `# why` |
| shfmt, shellcheck, actionlint, rustfmt | shell, workflows, Rust |

[lockfile.nix](lockfile.nix) is a check that `flake.lock` holds one copy of
everything: inputs follow your nixpkgs, and no repo is locked twice.

## Using it

```nix
inputs.lint = {
  url = "github:krukah/lint";
  inputs.nixpkgs.follows = "nixpkgs";
};

outputs = { self, nixpkgs, lint, ... }: {
  formatter.aarch64-darwin = lint.lib.treefmt { pkgs = nixpkgs.legacyPackages.aarch64-darwin; };
  checks.aarch64-darwin = let pkgs = nixpkgs.legacyPackages.aarch64-darwin; in {
    fmt = (lint.lib.treefmt { inherit pkgs; }).check self;
    lockfile = lint.lib.lockfile { inherit pkgs; lockfile = ./flake.lock; };
  };
};
```

`lint.lib.treefmt` takes `excludes` (treefmt globs) for paths to leave alone.

## Rust

| Output | Is |
|---|---|
| `lib.rust.rustfmt` | [rust/rustfmt.toml](rust/rustfmt.toml), the layout `lib.treefmt` formats Rust with |
| `lib.rust.lints` | [rust/lints.toml](rust/lints.toml), the clippy and rustc tables a repo pastes into its root `Cargo.toml` |
| `lib.rust.manifest` | a check that a `Cargo.toml` still carries those tables, since Cargo can't inherit them across repos |
| `packages.lints` | House Lint, the [AST and comment rules](rust/lints) clippy can't express |

```nix
checks.aarch64-darwin.lints = lint.lib.rust.manifest { inherit pkgs; manifest = ./Cargo.toml; };
```

```bash
nix run github:krukah/lint#lints -- --base origin/main
```
