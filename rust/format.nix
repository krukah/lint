# How Rust is laid out: rustfmt with ./rustfmt.toml. Clippy's half of the style
# is ./lints.toml, and House Lint (./lints) the part neither can express.
{ lib, rustfmt }: {
  rustfmt = {
    command = lib.getExe rustfmt;
    options = [
      "--config-path"
      "${./rustfmt.toml}"
    ];
    includes = [ "*.rs" ];
  };
}
