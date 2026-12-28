#!/usr/bin/env bash
# Moves every repo that uses github:krukah/lint to its newest commit, one PR per
# repo. It never merges: each repo's CI says what the new rules need.
#
#   bump                 every repo
#   bump mccfr nlhe      only these
#   bump --dry-run       print each change, push nothing
#
# A repo gets a PR only when something it uses has changed. While that PR is open,
# the next run adds a commit to it, so fixes made on its branch stay.
set -euo pipefail

readonly owner=krukah branch=bump-lint

# The lint revisions a lock file pins, whether Nix or Lake wrote it.
pins() {
  jq -r '
    (.nodes // {} | .[].locked // empty | select(.owner == "krukah" and .repo == "lint")),
    (.packages // [] | .[] | select(.url // "" | test("github\\.com/krukah/lint(\\.git)?$")))
    | .rev' "$1" | sort -u
}

# Whether lint has changed what this lock file takes from it: Lake takes lean/,
# Nix takes the formatters, and rust/ matters only where there is Rust.
stale() {
  local lock=$1 rev=$2 takes=(treefmt.nix nix shell actions)
  [[ -z $(git ls-files '*.rs') ]] || takes+=(rust)
  [[ $lock != *lake-manifest.json ]] || takes=(lean)
  ! git -C "$lint" diff --quiet "$rev" "$newest" -- "${takes[@]}" ':!*.md' 2>/dev/null
}

# The Cargo.toml $1 with its lint tables replaced by the ones in rust/lints.toml.
# What follows the tables stays: from the first blank line on, it isn't theirs.
with_tables() {
  awk '
    function lints() { return /^\[(workspace\.)?lints\./ }
    NR == FNR { if (lints()) found = 1; if (found) tables = tables $0 "\n"; next }
    lints() && !pasted { if (/^\[lints/) gsub(/\[workspace\.lints/, "[lints", tables); printf "%s", tables; pasted = 1 }
    lints() { inside = 1; held = ""; next }
    /^\[/ { inside = 0 }
    inside && (/^[[:space:]]*$/ || (/^#/ && held)) { held = held $0 "\n"; next }
    inside { held = ""; next }
    { printf "%s%s\n", held, $0; held = "" }
  ' "$lint/rust/lints.toml" "$1"
}

# Points one lock file at the newest lint.
move() {
  local lock=$1 rev=$2 manifest
  if [[ $lock == *lake-manifest.json ]]; then
    # All Lake records of a package with no dependencies; `lake update` would clone Mathlib too.
    sed -i "s/$rev/$newest/" "$lock"
  else
    (cd "$(dirname "$lock")" && NIX_CONFIG="access-tokens = github.com=$token" nix flake update lint --quiet)
    while read -r manifest; do
      with_tables "$manifest" >"$work/$repo.toml"
      cat "$work/$repo.toml" >"$manifest"
    done < <(git grep -lE '^\[(workspace\.)?lints\.' -- '*Cargo.toml' || true)
  fi
  [[ $(pins "$lock") == "$newest" ]] || {
    echo "$lock still pins $(pins "$lock"), not $newest" >&2
    return 1
  }
}

remote() {
  git -c credential.helper='!gh auth git-credential' "$@"
}

# Brings one repo up to date and prints what happened, in its own subshell.
bump() {
  local repo=$1 title="Bump lint to ${newest:0:7}" body lock rev open
  local -A from=()
  gh repo clone "$owner/$repo" "$work/$repo" -- --quiet --depth 1
  cd "$work/$repo"
  while read -r lock; do
    rev=$(pins "$lock")
    [[ -z $rev ]] || from[$lock]=$rev
  done < <(git ls-files ':(glob)**/flake.lock' ':(glob)**/lake-manifest.json')
  if ((${#from[@]} == 0)); then
    echo "does not use lint"
    return
  fi

  open=$(gh pr list --repo "$owner/$repo" --head "$branch" --json url --jq '.[0].url // empty')
  if [[ -n $open ]]; then
    remote fetch --quiet --depth 1 origin "$branch"
    git switch --quiet --create "$branch" FETCH_HEAD
  else
    git switch --quiet --create "$branch"
  fi

  body="Moves [krukah/lint](https://github.com/krukah/lint) to \`${newest:0:7}\`."$'\n'
  for lock in "${!from[@]}"; do
    rev=$(pins "$lock")
    if stale "$lock" "$rev"; then move "$lock" "$rev"; fi
    [[ $(pins "$lock") == "${from[$lock]}" ]] ||
      body+=$'\n'"- \`$lock\`: [what changed since \`${from[$lock]:0:7}\`](https://github.com/krukah/lint/compare/${from[$lock]}...$newest)"
  done
  body+=$'\n\n'"If CI fails, run \`nix fmt\`, then fix the rest on this branch. The next \`nix run github:krukah/lint#bump\` keeps those fixes."

  if git diff --quiet; then
    echo "${open:-up to date}"
  elif [[ -n $dry ]]; then
    echo "would ${open:+add a commit to }${open:-open a PR}"
    git --no-pager diff --unified=0
  else
    git commit --quiet --all --message "$title"
    if [[ -n $open ]]; then
      remote push --quiet origin "$branch"
      gh pr edit "$open" --title "$title" --body "$body" >/dev/null
      echo "$open"
    else
      # A branch left here belongs to a merged or closed PR, which keeps its own commits.
      remote push --quiet --force origin "$branch"
      gh pr create --repo "$owner/$repo" --head "$branch" --title "$title" --body "$body"
    fi
  fi
}

dry=
repos=()
for arg; do
  case $arg in
    --dry-run) dry=1 ;;
    -*)
      echo "usage: bump [--dry-run] [REPO...]" >&2
      exit 2
      ;;
    *) repos+=("$arg") ;;
  esac
done

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
readonly lint=$work/.lint
gh repo clone "$owner/lint" "$lint" -- --quiet
newest=$(git -C "$lint" rev-parse HEAD)
token=$(gh auth token)
readonly dry newest token work

if ((${#repos[@]} == 0)); then
  mapfile -t repos < <(gh repo list "$owner" --source --no-archived --limit 1000 --json name --jq '.[].name | select(. != "lint")' | sort)
fi

# A repo that fails must not stop the others, and `set -e` holds in a background job.
declare -A jobs=()
for repo in "${repos[@]}"; do
  bump "$repo" >"$work/$repo.log" 2>"$work/$repo.err" &
  jobs[$repo]=$!
done
failed=0
for repo in "${repos[@]}"; do
  if wait "${jobs[$repo]}"; then
    printf '%-20s %s\n' "$repo" "$(<"$work/$repo.log")"
  else
    printf '%-20s FAILED: %s\n' "$repo" "$(cat "$work/$repo.log" "$work/$repo.err")"
    failed=1
  fi
done
exit "$failed"
