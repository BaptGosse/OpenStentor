{
  description = "OpenCaster: unofficial desktop companion for RØDECaster Pro II consoles";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      quirks = "usbhid.quirks=0x19f7:0x0026:0x00000400,0x19f7:0x0030:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x004e:0x00000400,0x19f7:0x004f:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0072:0x00000400,0x19f7:0x0073:0x00000400,0x19f7:0x0078:0x00000400,0x19f7:0x0079:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400";
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
      libsFor = pkgs: with pkgs; [
        fontconfig
        libxkbcommon
        wayland
        libGL
        vulkan-loader
        xorg.libX11
        xorg.libXcursor
        xorg.libXi
        xorg.libXrandr
      ];
      toolsFor = pkgs: with pkgs; [ ffmpeg pipewire udisks2 xdg-utils zenity ];
    in
    {
      packages = forAll (pkgs: rec {
        opencaster = pkgs.rustPlatform.buildRustPackage {
          pname = "opencaster";
          inherit version;
          src = pkgs.lib.cleanSource ./.;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "opencaster" ];
          doCheck = false;

          nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper ];
          buildInputs = libsFor pkgs;

          installPhase = ''
            runHook preInstall
            patchShebangs packaging/linux/stage.sh packaging/linux/opencaster-protect
            UDEVDIR=$out/lib/udev/rules.d \
              packaging/linux/stage.sh target/${pkgs.stdenv.hostPlatform.rust.rustcTarget}/release/opencaster $out $out
            wrapProgram $out/bin/opencaster \
              --prefix PATH : ${pkgs.lib.makeBinPath (toolsFor pkgs)} \
              --prefix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath (libsFor pkgs)}
            runHook postInstall
          '';

          meta = {
            description = "Unofficial desktop companion for RØDECaster Pro II consoles";
            homepage = "https://github.com/BaptGosse/OpenCaster";
            license = pkgs.lib.licenses.mpl20;
            mainProgram = "opencaster";
            platforms = systems;
          };
        };
        default = opencaster;
      });

      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          packages = (with pkgs; [ cargo rustc clippy rustfmt rust-analyzer pkg-config just cargo-deny shellcheck ])
            ++ toolsFor pkgs;
          buildInputs = libsFor pkgs;
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (libsFor pkgs);
        };
      });

      nixosModules.default = { config, lib, pkgs, ... }:
        let cfg = config.programs.opencaster;
        in {
          options.programs.opencaster = {
            enable = lib.mkEnableOption "OpenCaster, the companion for RØDECaster Pro II consoles";
            package = lib.mkOption {
              type = lib.types.package;
              default = self.packages.${pkgs.stdenv.hostPlatform.system}.opencaster;
              defaultText = lib.literalExpression "opencaster.packages.\${system}.opencaster";
              description = "The OpenCaster package to install.";
            };
            freezeProtection = lib.mkOption {
              type = lib.types.bool;
              default = true;
              description = ''
                Add the usbhid kernel parameter that keeps the console from freezing
                (HID_QUIRK_ALWAYS_POLL). Takes effect after a reboot. If you set another
                usbhid.quirks yourself, merge your values with ours in one parameter.
              '';
            };
          };

          config = lib.mkIf cfg.enable {
            environment.systemPackages = [ cfg.package ];
            services.udev.packages = [ cfg.package ];
            boot.kernelParams = lib.optional cfg.freezeProtection quirks;
          };
        };

      formatter = forAll (pkgs: pkgs.nixpkgs-fmt);
    };
}
