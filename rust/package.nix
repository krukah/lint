# The House Lint binary: the house style that clippy can't express, judged on
# the syntax tree. `lints --base origin/main` gates the files a diff touches.
{
  git,
  lib,
  rustPlatform,
}:
rustPlatform.buildRustPackage {
  pname = "lints";
  version = "0.1.0";
  src = lib.cleanSource ./lints;
  cargoLock.lockFile = ./lints/Cargo.lock;
  nativeCheckInputs = [ git ];
  meta.mainProgram = "lints";
}
