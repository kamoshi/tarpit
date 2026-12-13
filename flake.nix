{
  description = "Bounded synthetic archive SSE tarpit";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-24.11";
  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems = f: nixpkgs.lib.genAttrs systems (system: f (import nixpkgs { inherit system; }));
    in
    {
      packages = forAllSystems (pkgs: {
        default = pkgs.rustPlatform.buildRustPackage {
          pname = "archive-tarpit";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          installPhase = ''
            runHook preInstall
            archive_bin=$(find target -type f -path '*/release/archive_tarpit' -print -quit)
            test -n "$archive_bin"
            install -Dm755 "$archive_bin" $out/bin/archive-tarpit
            cp -r static $out/static
            runHook postInstall
          '';
        };
      });
      apps = forAllSystems (pkgs: {
        default = {
          type = "app";
          program = "${self.packages.${pkgs.system}.default}/bin/archive-tarpit";
        };
      });
      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            rustc
            cargo
            rustfmt
            clippy
            rust-analyzer
            pkg-config
          ];
        };
      });
      nixosModules.default =
        { pkgs, ... }:
        {
          imports = [ (import ./nix/module.nix) ];
          services.archive-tarpit.package = self.packages.${pkgs.system}.default;
        };
      formatter = forAllSystems (pkgs: pkgs.nixpkgs-fmt);
    };
}
