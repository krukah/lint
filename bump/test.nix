# Runs ./test.sh against `bump` with stand-ins for `gh` and `nix`: local git
# repos play GitHub, so the pushes are real and nothing leaves the sandbox.
{
  callPackage,
  git,
  jq,
  runCommandLocal,
  writeShellScriptBin,
}:
let
  gh = writeShellScriptBin "gh" ''
    set -euo pipefail
    echo "$*" >>"$HUB/calls"
    here() { basename "$(git remote get-url origin)"; }
    case "$1 $2" in
      "auth token") echo token ;;
      "repo list") ls -d "$HUB"/repos/* | xargs -n1 basename | grep -vx lint ;;
      "repo clone") git clone --quiet "file://$HUB/repos/''${3#*/}" "$4" ;;
      "pr list") cat "$HUB/$(here).pr" 2>/dev/null || true ;;
      "pr create") echo "https://pr/$(here)" | tee "$HUB/$(here).pr" ;;
      "pr edit") ;;
      *) exit 9 ;;
    esac
  '';

  # `nix flake update lint`: the lock takes lint's newest revision.
  nix = writeShellScriptBin "nix" ''
    set -euo pipefail
    [[ "$1 $2 $3" == "flake update lint" ]]
    rev=$(git -C "$HUB/repos/lint" rev-parse main)
    jq --arg rev "$rev" '.nodes.lint.locked.rev = $rev' flake.lock >flake.new
    mv flake.new flake.lock
  '';
in
runCommandLocal "bump-test" {
  nativeBuildInputs = [
    (callPackage ./package.nix { inherit gh; })
    git
    jq
    nix
  ];
} "bash ${./test.sh} && touch $out"
