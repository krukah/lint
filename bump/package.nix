# `nix run github:krukah/lint#bump`: one PR in every repo that lint's newest
# commit changes. `nix` comes from the caller's PATH, to match their daemon.
{
  gawk,
  gh,
  git,
  gnused,
  jq,
  lib,
  writeShellApplication,
}:
writeShellApplication {
  name = "bump";
  runtimeInputs = [
    gawk
    gh
    git
    gnused
    jq
  ];
  text = lib.readFile ./bump.sh;
}
