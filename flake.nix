{
        description = "GTK Rust dev shell";

        inputs = {
                nixpkgs.url = "github:NixOS/nixpkgs";

                flake-parts.url = "github:hercules-ci/flake-parts";
        };

        outputs = inputs:
                inputs.flake-parts.lib.mkFlake { inherit inputs; }
                {
                        systems = [ "x86_64-linux" ];
                        perSystem = { pkgs, ... }: {
                                devShells.default = pkgs.mkShell {
                                        packages = with pkgs; [
                                                pkg-config
                                                gtk4
                                        ];
                                };
                        };
                };
}
