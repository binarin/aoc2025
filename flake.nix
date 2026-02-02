{
  description = "Development environment for aoc2025";

  inputs = {
    flake-parts.url = "github:hercules-ci/flake-parts";
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";
  };

  outputs = inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [ "x86_64-linux" ];
      perSystem = { config, self', inputs', pkgs, system, ... }: {
        devShells.default = pkgs.mkShell {
          name = "aoc2025-dev-shell";
          meta.description = "Advent of Code 2025 Rust development environment";
          packages = with pkgs; [
            cargo
            rustc
            rust-analyzer
            clippy
            rustfmt

            # rustic - rust docs in org-mode
            pandoc
            # cargo-makedocs
            fd
          ];
        };
      };
    };
}
