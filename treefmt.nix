# One `nix fmt` for every repo that uses this flake: it rewrites what it can and
# fails on what it can't; `nix flake check` runs it read-only. Each language
# folder holds its own opinion (format.nix); this file only puts them together.
#
#   nix/      deadnix, statix, nixfmt, and the bans in nix/rules.nix
#   shell/    shfmt, shellcheck
#   actions/  actionlint for the GitHub workflows
#   rust/     rustfmt in the layout of rust/rustfmt.toml
#
# keep-sorted belongs to no language: it sorts the lines between keep-sorted
# markers in any of them.
{
  lib,
  callPackage,
  keep-sorted,
  treefmt,

  # Paths (treefmt globs) this tree leaves alone, e.g. [ "home/**" ].
  excludes ? [ ],
}:
let
  # callPackage marks its result overridable; only the formatters are kept.
  formatters =
    file:
    lib.removeAttrs (callPackage file { }) [
      "override"
      "overrideDerivation"
    ];
in
treefmt.withConfig {
  name = "lint-fmt";
  settings = {
    on-unmatched = "debug";
    excludes = [ "*.lock" ] ++ excludes;

    formatter =
      formatters ./nix/format.nix
      // formatters ./shell/format.nix
      // formatters ./actions/format.nix
      // formatters ./rust/format.nix
      // {
        keep-sorted = {
          command = lib.getExe keep-sorted;
          includes = [
            "*.nix"
            "*.sh"
            "*.yml"
            "*.yaml"
          ];
          priority = 4;
        };
      };
  };
}
