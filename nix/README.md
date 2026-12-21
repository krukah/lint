# nix

`lib.treefmt` is the formatter behind `nix fmt`: it rewrites what it can and
fails on the rest. It also runs the shell, workflow and Rust formatters, so a
repo gets one `nix fmt` for everything.

| Step | Does |
|---|---|
| deadnix | deletes unused bindings and lambda arguments |
| statix | rewrites anti-patterns (`x = x;` → `inherit x;`, …), fails on the rest |
| nixfmt `--strict` | layout from the syntax tree alone, not the input's line breaks |
| keep-sorted | sorts lines between `keep-sorted` markers |
| ast-grep ([rules.nix](rules.nix)) | bans `with`, `rec`, `<nixpkgs>`, `pkgs.lib`, `builtins.X` when `lib.X` exists, impure builtins, `"${pkg}/bin/x"`, empty-branch `if`, string `+`; `mkForce`/`mkOverride` need a same-line `# why` |
| shfmt, shellcheck, actionlint | shell and workflows |
| rustfmt | Rust, in the layout of [../rust/rustfmt.toml](../rust/rustfmt.toml) |

`lib.lockfile` ([lockfile.nix](lockfile.nix)) checks that `flake.lock` holds one
copy of everything: inputs follow your nixpkgs, and no repo is locked twice.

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

`lib.treefmt` takes `excludes` (treefmt globs) for paths to leave alone.
