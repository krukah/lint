# How Nix is written, as treefmt formatters, in order:
#
#   1. deadnix   delete unused bindings and lambda arguments
#   2. statix    rewrite anti-patterns, then fail on any it couldn't fix
#   3. nixfmt    the official (RFC 166) layout
#   5. ast-grep  fail on the constructs in ./rules.nix
#
# (4 is keep-sorted, which ../treefmt.nix runs for every language.)
{
  lib,
  ast-grep,
  deadnix,
  nixfmt,
  ripgrep,
  statix,
  writeShellApplication,
  writeText,
  writeTextDir,
}:
let
  # ast-grep reads YAML, and JSON is YAML.
  ruleFiles = lib.mapAttrsToList (
    id: rule:
    writeTextDir "rules/${id}.yml" (
      lib.toJSON (
        rule
        // {
          inherit id;
          language = "nix";
          severity = "error";
        }
      )
    )
  ) (import ./rules.nix { inherit lib; });

  sgconfig = writeText "sgconfig.yml" (
    lib.toJSON { ruleDirs = map (dir: "${dir}/rules") ruleFiles; }
  );

  # repeated_keys only fires at three or more `a.x = …; a.y = …;`, so it doesn't
  # pick one spelling; it just moves the line between them.
  statixConfig = writeText "statix.toml" ''
    disabled = [ "repeated_keys" ]
  '';

  statix-fix = writeShellApplication {
    name = "statix-fix";
    runtimeInputs = [ statix ];
    text = ''
      status=0
      for f in "$@"; do
        statix fix --config ${statixConfig} "$f"
        statix check --config ${statixConfig} "$f" || status=1
      done
      exit "$status"
    '';
  };

  nix-bans = writeShellApplication {
    name = "nix-bans";
    runtimeInputs = [
      ast-grep
      ripgrep
    ];
    text = ''
      status=0
      ast-grep scan --config ${sgconfig} "$@" || status=1
      # A priority override is an exception to the module system's merge, so it
      # carries its reason on the same line.
      if rg --line-number --with-filename '\bmk(Force|Override)\b' "$@" \
        | rg --invert-match '#'; then
        echo "nix-bans: lib.mkForce and friends need a trailing '# why' comment" >&2
        status=1
      fi
      exit "$status"
    '';
  };
in
{
  deadnix = {
    command = lib.getExe deadnix;
    options = [ "--edit" ];
    includes = [ "*.nix" ];
    priority = 1;
  };
  statix = {
    command = lib.getExe statix-fix;
    includes = [ "*.nix" ];
    priority = 2;
  };
  nixfmt = {
    command = lib.getExe nixfmt;
    options = [ "--strict" ];
    includes = [ "*.nix" ];
    priority = 3;
  };
  nix-bans = {
    command = lib.getExe nix-bans;
    includes = [ "*.nix" ];
    priority = 5;
  };
}
