{
  lib,
  mkShell,
  callPackage,
  llvmPackages_22,
  rust-bin,
  clippy,
  rust-analyzer,
  cargo-nextest,
  tombi,
  mold,
  ...
}: let
  inherit (llvmPackages_22) stdenv libclang;

  defaultPackage = callPackage ./package.nix {};

  nightlyToolchain = rust-bin.selectLatestNightlyWith (toolchain:
    toolchain.default.override {
      extensions = [
        "rust-src"
        "rust-analyzer-preview"
        "clippy-preview"
        "rustfmt-preview"
      ];
      targets = [
        "x86_64-unknown-linux-gnu"
        "aarch64-unknown-linux-gnu"
      ];
    });
in
  mkShell.override {inherit stdenv;} {
    strictDeps = true;
    inputsFrom = [defaultPackage];

    packages = [
      nightlyToolchain
      clippy
      rust-analyzer
      cargo-nextest
      tombi
      mold
    ];

    env = {
      RUST_SRC_PATH = "${nightlyToolchain}/lib/rustlib/src/rust/library";
      LIBCLANG_PATH = "${lib.getLib libclang}/lib";

      # mild speedup
      CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-Clink-arg=-fuse-ld=mold";
      CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUSTFLAGS = "-Clink-arg=-fuse-ld=mold";

      CARGO_TERM_COLOR = "always";
      RUST_BACKTRACE = "1";
    };
  }
