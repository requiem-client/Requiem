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
    ];

    env = {
      RUST_SRC_PATH = "${nightlyToolchain}/lib/rustlib/src/rust/library";
      LIBCLANG_PATH = "${lib.getLib libclang}/lib";

      CARGO_TERM_COLOR = "always";
      RUST_BACKTRACE = "1";
    };
  }
