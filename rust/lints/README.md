# lints

House Lint: a diff-scoped linter for the house style a machine can decide and
clippy can't. It parses Rust and TypeScript with tree-sitter and reads a PR's
diff, so it judges what you wrote rather than what the repo already holds.

Run it from any repo through the flake:

```bash
# what CI runs: your diff against main
nix run github:krukah/lint#lints -- --base origin/main

# one rule, across every tracked file
nix run github:krukah/lint#lints -- --all --only free-function

# rank every function, method, and closure by branch complexity
nix run github:krukah/lint#lints -- --all --census

# where the tests sit wrong, across every tracked file
nix run github:krukah/lint#lints -- --all --only test-home --only test-cfg --only test-ignore --only test-harness
```

`--only` implies `--enable`, so naming a rule is enough to see it.

Every rule opts out with `// lint:allow(<rule>) <reason>` on the line above the
construct. The reason is not optional, and the directive covers only the
construct it sits above.

`AGENTS.md` beside this file has what each rule decides, what gates a PR, and
how to promote a rule. The clippy half of the style is `../lints.toml`.
