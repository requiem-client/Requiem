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
  glib-networking,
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

    shellHook = ''
      # wrapGAppsHook only applies to the built package, we need it in dev too
      # https://github.com/lutris/lutris/blob/b7b7079479fd5f3e5a91a2b336f06999f5c5a04a/shell.nix#L66-L69
      # there might be more things here that i'm missing, but we'll add as we go
      export GIO_EXTRA_MODULES="${glib-networking}/lib/gio/modules''${GIO_EXTRA_MODULES:+:$GIO_EXTRA_MODULES}"
    '';
  }
