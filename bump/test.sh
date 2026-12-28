#!/usr/bin/env bash
# What `bump` promises, checked on local repos (see test.nix).
set -euo pipefail

HUB=$(mktemp -d)
export HUB HOME=$HUB GIT_CONFIG_GLOBAL=$HUB/gitconfig
git config --global user.name test
git config --global user.email test@example.com
git config --global init.defaultBranch main
git config --global receive.denyCurrentBranch ignore
git config --global advice.detachedHead false

fail() {
  echo "FAILED: $*" >&2
  exit 1
}

# Commits files, given as pairs of path and content, to a repo's checked-out branch.
commit() {
  local dir=$HUB/repos/$1
  shift
  [[ -d $dir ]] || git init --quiet "$dir"
  while (($#)); do
    mkdir -p "$(dirname "$dir/$1")"
    printf '%s\n' "$2" >"$dir/$1"
    shift 2
  done
  git -C "$dir" add --all
  git -C "$dir" commit --quiet --message commit
}

at() { git -C "$HUB/repos/$1" show "$2:$3"; }
tip() { git -C "$HUB/repos/$1" rev-parse --quiet --verify "$2"; }
flake() { jq -n --arg rev "$1" '{nodes: {lint: {locked: {owner: "krukah", repo: "lint", rev: $rev}}}}'; }
lake() { jq -n --arg rev "$1" '{packages: [{name: "style", url: "https://github.com/krukah/lint.git", rev: $rev}]}'; }
tables() { printf '# House lints.\n\n[workspace.lints.clippy]\ndbg_macro = "%s"\n# why\ntodo = "deny"\n\n[workspace.lints.rustdoc]\nbroken = "deny"' "$1"; }

# Old lint, and one repo of each kind that pins it.
commit lint rust/lints.toml "$(tables warn)" lean/Style.lean old nix/rules.nix old README.md old
old=$(tip lint main)
crate=$'[package]\nname = "x"\n\n'
rest=$'\n\n# Keep me.\n[profile.release]\nlto = true'
commit rust flake.lock "$(flake "$old")" src/lib.rs "" \
  Cargo.toml "$crate$(tables warn | sed 1,2d)$rest" \
  lone/Cargo.toml "$crate$(tables warn | sed '1,2d;s/workspace\.//')$rest" \
  member/Cargo.toml $'[lints]\nworkspace = true'
commit lean flake.lock "$(flake "$old")" lake-manifest.json "$(lake "$old")" sub/lake-manifest.json "$(lake "$old")"
commit plain README.md "no linter here"
commit broken flake.lock '{"nodes": {"lint": {"locked": {"owner": "krukah", "repo": "lint"'

# Only the README changed: nobody needs a PR, and one broken repo stops no other.
commit lint README.md new
bump >"$HUB/out" && fail "a broken lock file must fail the run"
grep -Eq '^broken +FAILED' "$HUB/out" || fail "broken is not reported"
grep -Eq '^rust +up to date' "$HUB/out" || fail "a README change opened a PR"
grep -Eq '^plain +does not use lint' "$HUB/out" || fail "plain is not reported"
rm -r "$HUB/repos/broken"

# A dry run shows the change and pushes nothing.
commit lint rust/lints.toml "$(tables deny)"
new=$(tip lint main)
bump --dry-run rust | grep -q 'would open a PR' || fail "the dry run shows no change"
! tip rust bump-lint || fail "the dry run pushed"

# Rust rules reach the Rust repo alone, and only its lint tables change.
bump >"$HUB/out"
grep -Eq '^rust +https://pr/rust' "$HUB/out" || fail "no PR for rust"
grep -Eq '^lean +up to date' "$HUB/out" || fail "a Rust rule reached the Lean repo"
at rust bump-lint flake.lock | grep -q "$new" || fail "the pin did not move"
[[ $(at rust bump-lint Cargo.toml) == "$crate$(tables deny | sed 1,2d)$rest" ]] || fail "the workspace tables are wrong"
[[ $(at rust bump-lint lone/Cargo.toml) == "$crate$(tables deny | sed '1,2d;s/workspace\.//')$rest" ]] || fail "the crate's tables are wrong"
[[ $(at rust bump-lint member/Cargo.toml) == $'[lints]\nworkspace = true' ]] || fail "a member's manifest changed"
[[ $(tip rust main) == $(tip rust bump-lint~1) ]] || fail "main moved, or the branch has more than one commit"

# While the PR is open, a fix pushed to it survives the next bump.
git -C "$HUB/repos/rust" checkout --quiet bump-lint
commit rust fix.rs "my fix"
fix=$(tip rust bump-lint)
git -C "$HUB/repos/rust" checkout --quiet main
bump rust | grep -q 'https://pr/rust' || fail "an open PR is not reported"
[[ $(tip rust bump-lint) == "$fix" ]] || fail "a run with nothing new pushed"
commit lint rust/rustfmt.toml new lean/Style.lean new
bump >"$HUB/out"
[[ $(tip rust bump-lint~1) == "$fix" ]] || fail "the fix is gone"
grep -q '^pr edit https://pr/rust' "$HUB/calls" || fail "the PR's text is stale"

# Lean rules move every Lake manifest, and leave flake.lock alone.
new=$(tip lint main)
at lean bump-lint lake-manifest.json | grep -q "$new" || fail "the Lake pin did not move"
at lean bump-lint sub/lake-manifest.json | grep -q "$new" || fail "the nested Lake pin did not move"
at lean bump-lint flake.lock | grep -q "$old" || fail "a Lean rule moved flake.lock"

# Once a PR is closed, its leftover branch does not leak into the next one.
rm "$HUB/rust.pr"
bump rust >/dev/null
[[ $(tip rust main) == $(tip rust bump-lint~1) ]] || fail "the closed PR's commits came back"
echo "bump: all checks passed"
