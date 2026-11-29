{
  description = "One way to write it: a strict formatter + linter for Nix repos (treefmt)";

  # Only for this repo's own checks; consumers pass their own pkgs.
  inputs.nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.xz";

  outputs =
    { self, nixpkgs }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "aarch64-darwin"
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
    in
    {
      lib = {
        # The formatter: `formatter.${system} = lint.lib.treefmt { inherit pkgs; };`
        # and, as a check, `(lint.lib.treefmt { inherit pkgs; }).check self`.
        treefmt =
          {
            pkgs,
            excludes ? [ ],
          }:
          pkgs.callPackage ./treefmt.nix { inherit excludes; };

        # A check that flake.lock holds one copy of every dependency.
        lockfile = { pkgs, lockfile }: pkgs.callPackage ./lockfile.nix { } lockfile;
      };

      formatter = forAllSystems (pkgs: self.lib.treefmt { inherit pkgs; });

      checks = forAllSystems (pkgs: {
        fmt = (self.lib.treefmt { inherit pkgs; }).check self;
        lockfile = self.lib.lockfile {
          inherit pkgs;
          lockfile = ./flake.lock;
        };
      });
    };
}
