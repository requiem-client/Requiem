{
  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixos-unstable/nixexprs.tar.zst";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    self,
    nixpkgs,
    rust-overlay,
    ...
  }: let
    inherit (nixpkgs) lib;
    inherit (lib.attrsets) genAttrs;
    overlays = [(import rust-overlay)];

    forAllSystems = fn:
      genAttrs [
        "x86_64-linux"
        "aarch64-linux"
      ] (
        system:
          fn (
            import nixpkgs {
              inherit system overlays;
            }
          )
      );

    rev = self.rev or self.dirtyRev;
  in {
    packages = forAllSystems (pkgs: {
      requiem = pkgs.callPackage ./nix/package.nix {inherit rev;};
      default = self.packages.${pkgs.stdenv.hostPlatform.system}.requiem;
    });

    devShells = forAllSystems (pkgs: {
      default = pkgs.callPackage ./nix/shell.nix {};
    });

    # TODO: add treefmt or something
    formatter = forAllSystems (pkgs: pkgs.alejandra);
  };
}
