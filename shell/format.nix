# How shell is written: shfmt's layout (two-space indent, indented case arms),
# then shellcheck.
{
  lib,
  shellcheck,
  shfmt,
}:
{
  shfmt = {
    command = lib.getExe shfmt;
    options = [
      "--write"
      "--indent"
      "2"
      "--case-indent"
    ];
    includes = [ "*.sh" ];
    priority = 1;
  };
  shellcheck = {
    command = lib.getExe shellcheck;
    includes = [ "*.sh" ];
    priority = 2;
  };
}
