{
  description = "One way to write it: the house style for each language I write, one folder each";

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
        lockfile = { pkgs, lockfile }: pkgs.callPackage ./nix/lockfile.nix { } lockfile;

        # The Rust house style: the rustfmt layout, the clippy tables a Cargo.toml
        # pastes in, and a check that one still matches them.
        rust = {
          rustfmt = ./rust/rustfmt.toml;
          lints = ./rust/lints.toml;
          manifest = { pkgs, manifest }: pkgs.callPackage ./rust/manifest.nix { } manifest;
        };
      };

      packages = forAllSystems (pkgs: {
        bump = pkgs.callPackage ./bump/package.nix { };
        lints = pkgs.callPackage ./rust/package.nix { };
        default = self.packages.${pkgs.stdenv.hostPlatform.system}.lints;
      });

      formatter = forAllSystems (pkgs: self.lib.treefmt { inherit pkgs; });

      checks = forAllSystems (pkgs: {
        fmt = (self.lib.treefmt { inherit pkgs; }).check self;
        lockfile = self.lib.lockfile {
          inherit pkgs;
          lockfile = ./flake.lock;
        };
        bump = pkgs.callPackage ./bump/test.nix { };
        lints = self.packages.${pkgs.stdenv.hostPlatform.system}.lints;
        manifest = self.lib.rust.manifest {
          inherit pkgs;
          manifest = ./rust/lints/Cargo.toml;
        };
      });
    };
}
