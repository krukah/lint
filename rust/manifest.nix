# A check that a Cargo.toml carries the house lint tables in ./lints.toml:
# `[workspace.lints]` in a workspace root, `[lints]` in a lone crate.
{
  lib,
  diffutils,
  jq,
  runCommand,
  writeText,
}:
manifest:
let
  want = (lib.importTOML ./lints.toml).workspace.lints;
  toml = lib.importTOML manifest;
  have = toml.workspace.lints or toml.lints or { };
  json = name: value: writeText "${name}.json" (lib.strings.toJSON value);
in
runCommand "rust-lints"
  {
    nativeBuildInputs = [
      diffutils
      jq
    ];
  }
  ''
    if ! diff -u <(jq -S . ${json "want" want}) <(jq -S . ${json "have" have}); then
      echo "rust-lints: ${toString manifest} drifted from github:krukah/lint rust/lints.toml" >&2
      exit 1
    fi
    touch "$out"
  ''
