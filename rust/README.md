# rust

| Output | Is |
|---|---|
| `lib.rust.rustfmt` | [rustfmt.toml](rustfmt.toml), the layout `lib.treefmt` formats Rust with ([format.nix](format.nix)) |
| `lib.rust.lints` | [lints.toml](lints.toml), the clippy and rustc tables a repo pastes into its root `Cargo.toml` |
| `lib.rust.manifest` | a check that a `Cargo.toml` still carries those tables, since Cargo can't inherit them across repos |
| `packages.lints` | [House Lint](lints), the AST and comment rules clippy can't express |

```nix
checks.aarch64-darwin.lints = lint.lib.rust.manifest { inherit pkgs; manifest = ./Cargo.toml; };
```

```bash
nix run github:krukah/lint#lints -- --base origin/main
```
