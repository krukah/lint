# shell

How shell is written ([format.nix](format.nix)): shfmt's layout with a two-space
indent and indented `case` arms, then shellcheck. `#!/usr/bin/env bash`, and
`set -euo pipefail` unless a script has a reason not to.
