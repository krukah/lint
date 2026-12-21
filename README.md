# lint

One way to write each thing: the house style for every language I write, one
folder each.

| Folder | Holds |
|---|---|
| [nix/](nix) | deadnix, statix, nixfmt and the bans in [rules.nix](nix/rules.nix); `lib.lockfile` |
| [shell/](shell) | shfmt and shellcheck |
| [actions/](actions) | actionlint for GitHub workflows |
| [rust/](rust) | the rustfmt layout, the clippy tables, and House Lint |
| [lean/](lean) | the `Style` linters, a Lake package |

Each folder holds its own opinion. [treefmt.nix](treefmt.nix) puts the
formatters together as `lib.treefmt`, the one `nix fmt` a repo runs, and adds
keep-sorted, which sorts the lines between `keep-sorted` markers in any language.
Lean's linters ship through Lake instead, since that is how Lean projects take
dependencies.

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

`lib.treefmt` takes `excludes` (treefmt globs) for paths to leave alone.
