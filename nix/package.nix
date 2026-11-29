{
  lib,
  rustPlatform,
  llvmPackages_22,
  rust-bin,
  pkg-config,
  libz,
  zstd,
  aws-lc,
  boringssl,
  openssl,
  cmake,
  ninja,
  glib,
  glib-networking,
  gtk3,
  wrapGAppsHook3,
  pipewire,
  libsoup_3,
  ffmpeg,
  alsa-lib,
  webkitgtk_4_1,
  opus,
  libgbm,
  rev ? "git",
}: let
  inherit (llvmPackages_22) stdenv clang libclang;

  nightlyToolchain = rust-bin.selectLatestNightlyWith (toolchain:
    toolchain.default.override {
      extensions = ["rust-src"];
      targets = [
        "x86_64-unknown-linux-gnu"
        "aarch64-unknown-linux-gnu"
      ];
    });
in
  rustPlatform.buildRustPackage.override {inherit stdenv;} (finalAttrs: {
    pname = "requiem";
    version = rev;

    __structuredAttrs = true;
    strictDeps = true;

    src = let
      fs = lib.fileset;
      s = ../.;
    in
      fs.toSource {
        root = s;
        fileset = fs.unions [
          (s + /.cargo)
          (s + /assets/manifest.json)
          (s + /crates)
          (s + /Cargo.lock)
          (s + /Cargo.toml)
          (s + /tools)
          (s + /vendor)
        ];
      };

    rustc = rust-bin.nightly.latest.default;
    cargo = rust-bin.nightly.latest.default;

    cargoLock = {
      lockFile = ../Cargo.lock;
    };

    cargoBuildFlags = ["--package=requiem"];

    useNextest = true;
    cargoTestFlags = ["--workspace"];

    dontUseNinjaBuild = true;

    env = {
      RUST_BACKTRACE = 1;
      BORING_BSSL_INCLUDE_PATH = "${boringssl.dev}/include";
      BORING_BSSL_PATH = boringssl;
      LIBCLANG_PATH = "${lib.getLib libclang}/lib";
      NIX_LDFLAGS = "-lstdc++";
    };

    nativeBuildInputs = [
      pkg-config
      cmake
      ninja
      nightlyToolchain
      clang
      wrapGAppsHook3
    ];

    buildInputs = [
      aws-lc
      boringssl
      openssl
      libz
      zstd
      glib.dev
      glib-networking
      gtk3
      stdenv.cc.cc
      pipewire.dev
      libsoup_3.dev
      ffmpeg.dev
      alsa-lib.dev
      webkitgtk_4_1.dev
      opus
      libgbm
    ];

    meta = {
      homepage = "https://github.com/sadan4/Requiem";
      description = "Unofficial Discord client written in Rust, rendered with Skia";
      license = lib.licenses.gpl3Plus;
      platforms = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      mainProgram = "requiem";
    };
  })
