{
  description = "NixOS devShell with deterministic bindgen libclang for v4l2-sys-mit";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    rust-overlay.url = "github:oxalica/rust-overlay";
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        rust = pkgs.rust-bin.stable.latest.default;
      in
      {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = [
            rust
            pkgs.llvmPackages_latest.clang
            pkgs.llvmPackages_latest.lld
            pkgs.pkg-config
          ];

          shellHook = ''
            # Find the first real libclang.so in the store and use its directory.
            LIBCLANG_SO="$(find /nix/store -type f -name 'libclang.so*' 2>/dev/null | head -n 1)"
            if [ -z "$LIBCLANG_SO" ]; then
              echo "Could not find libclang.so* anywhere in /nix/store"
              exit 1
            fi

            export LIBCLANG_PATH="$(dirname "$LIBCLANG_SO")"
            export LIBCLANG="$LIBCLANG_SO"
            export LD_LIBRARY_PATH="$LIBCLANG_PATH:$LD_LIBRARY_PATH"

            echo "Using LIBCLANG=$LIBCLANG"
            echo "Using LIBCLANG_PATH=$LIBCLANG_PATH"
            ls -la "$LIBCLANG_PATH"/libclang.so* || true
          '';
        };
      });
}

