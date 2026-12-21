# nix

How Nix is written ([format.nix](format.nix)), in the order treefmt runs it:

| Step | Does |
|---|---|
| deadnix | deletes unused bindings and lambda arguments |
| statix | rewrites anti-patterns (`x = x;` → `inherit x;`, …), fails on the rest |
| nixfmt `--strict` | layout from the syntax tree alone, not the input's line breaks |
| ast-grep ([rules.nix](rules.nix)) | bans `with`, `rec`, `<nixpkgs>`, `pkgs.lib`, `builtins.X` when `lib.X` exists, impure builtins, `"${pkg}/bin/x"`, empty-branch `if`, string `+`; `mkForce`/`mkOverride` need a same-line `# why` |

`lib.lockfile` ([lockfile.nix](lockfile.nix)) checks that `flake.lock` holds one
copy of everything: inputs follow your nixpkgs, and no repo is locked twice.
