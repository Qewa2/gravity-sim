{
        description = "GTK Rust dev shell";

        inputs = {
                nixpkgs.url = "github:NixOS/nixpkgs";

                naersk = {
                        url = "github:nix-community/naersk";
                        inputs.nixpkgs.follows = "nixpkgs";
                };

                flake-parts.url = "github:hercules-ci/flake-parts";
        };

        outputs = inputs:
                inputs.flake-parts.lib.mkFlake { inherit inputs; }
                {
                        systems = [ "x86_64-linux" ];
                        perSystem = { pkgs, ... }:
                                let
                                        naersk' = pkgs.callPackage inputs.naersk {};
                                in {
                                devShells.default = pkgs.mkShell {
                                        packages = with pkgs; [
                                                cargo
                                                rustc
                                                rust-analyzer
                                                rustfmt
                                                pkg-config
                                                gtk4
                                        ];
                                };
                                packages.default = naersk'.buildPackage {
                                        src = ./.;
                                        buildInputs = with pkgs; [
                                                pkg-config
                                                gtk4
                                        ];
                                };
                        };
                };
}
