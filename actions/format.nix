# How GitHub workflows are written: actionlint, which also runs shellcheck on
# their `run:` scripts.
{ lib, actionlint }: {
  actionlint = {
    command = lib.getExe actionlint;
    includes = [ ".github/workflows/*.yml" ];
  };
}
