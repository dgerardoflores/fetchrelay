{
  description = "Rustman native API client and command-line runner";

  # Pin the revision so builds use the same package set without a moving channel.
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/082643466abda56ec087bdb1279e1e1777d9c5ca";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forAllSystems = nixpkgs.lib.genAttrs systems;
      packageSet = system:
        let
          pkgs = import nixpkgs { inherit system; };
          inherit (pkgs) lib;
          linuxLibraries = with pkgs; lib.optionals stdenv.isLinux [
            libx11 libxi libxcursor libxrandr libxcb libxkbcommon
            wayland libGL vulkan-loader udev dbus
          ];
          tools = with pkgs; [ cargo rustc cmake pkg-config perl clang ];
          package = pkgs.rustPlatform.buildRustPackage {
            pname = "rustman";
            version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package.version;
            src = lib.cleanSource self;
            cargoLock = {
              lockFile = ./Cargo.lock;
              outputHashes = {
                "iced-code-editor-0.3.13" = "sha256-q2jsr+R6ipu4mGowd+6X3iEAx5qhhXCTKpHo+omdU5s=";
                "rustman-engine-0.1.1" = "sha256-DDBYZS206MEcg6H6huPT8ZkhFpuI0Cime+aewUFQgZA=";
              };
            };
            nativeBuildInputs = with pkgs; [ cmake pkg-config perl clang makeWrapper ];
            buildInputs = linuxLibraries;
            cargoBuildFlags = [ "--package" "rustman" "--package" "rustman-cli" ];
            buildNoDefaultFeatures = true;
            # Use the vendored libraries selected by Cargo.toml.
            dontCargoUseSystemLibs = true;
            # The upstream test suite includes network and desktop integration tests.
            doCheck = false;
            postInstall = lib.optionalString pkgs.stdenv.isLinux ''
              install -Dm644 public/icon.png "$out/share/icons/hicolor/256x256/apps/io.github.animeshchaudhri.rustman.png"
              install -Dm644 packaging/linux/io.github.animeshchaudhri.rustman.desktop "$out/share/applications/io.github.animeshchaudhri.rustman.desktop"
            '';
            postFixup = lib.optionalString pkgs.stdenv.isLinux ''
              wrapProgram "$out/bin/rustman" --prefix LD_LIBRARY_PATH : "${lib.makeLibraryPath linuxLibraries}"
            '';
            meta = {
              description = "Native API client and collection runner";
              license = lib.licenses.mit;
              mainProgram = "rustman";
              platforms = systems;
            };
          };
        in {
          inherit package;
          shell = pkgs.mkShell {
            packages = tools ++ linuxLibraries ++ [ pkgs.rustfmt pkgs.clippy pkgs.git ];
            LD_LIBRARY_PATH = lib.optionalString pkgs.stdenv.isLinux (lib.makeLibraryPath linuxLibraries);
          };
        };
    in {
      packages = forAllSystems (system: {
        default = (packageSet system).package;
        rustman = (packageSet system).package;
      });
      devShells = forAllSystems (system: { default = (packageSet system).shell; });
      checks = forAllSystems (system: { package = (packageSet system).package; });
    };
}
