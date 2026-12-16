{
  description = "OpenCaster: unofficial desktop companion for RØDECaster Pro II consoles";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { self, nixpkgs }:
    let
      systems = [ "x86_64-linux" "aarch64-linux" ];
      forAll = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      # The normal USB modes of each model, the most useful first. The kernel takes four
      # usbhid.quirks entries in all, every device together.
      places = 4;
      usbModes = {
        pro-ii = [ "0094" "0037" "0092" "0078" ];
        duo = [ "0095" "0050" "0093" "0079" ];
      };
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
          cargoBuildFlags = [ "-p" "opencaster" "-p" "opencaster-device" ];
          doCheck = false;

          nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper ];
          buildInputs = libsFor pkgs;

          installPhase = ''
            runHook preInstall
            patchShebangs packaging/linux/stage.sh packaging/linux/opencaster-protect packaging/linux/opencaster-guard-reload
            packaging/linux/stage.sh target/${pkgs.stdenv.hostPlatform.rust.rustcTarget}/release/opencaster / $out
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
                Run the freeze guard: a small service, started when a console is plugged in, that keeps
                listening to it so that it never freezes.
              '';
            };
            kernelParameter = lib.mkOption {
              type = lib.types.bool;
              default = false;
              description = ''
                Also add the usbhid kernel parameter that makes the kernel itself listen to the console
                (HID_QUIRK_ALWAYS_POLL). Takes effect after a reboot. Not needed with the guard.
              '';
            };
            console = lib.mkOption {
              type = lib.types.enum (builtins.attrNames usbModes);
              default = "pro-ii";
              description = "The console whose USB modes the kernel parameter covers.";
            };
            otherQuirks = lib.mkOption {
              type = lib.types.listOf lib.types.str;
              default = [ ];
              example = [ "0x1234:0x5678:0x00000010" ];
              description = ''
                usbhid.quirks entries of your other devices. The kernel takes four entries in all: these
                are kept, and the console gets the places left.
              '';
            };
          };

          config = lib.mkIf cfg.enable {
            environment.systemPackages = [ cfg.package ];
            services.udev.packages = [ cfg.package ];
            # A guard that runs is left alone when the system is switched: a console with an open
            # session and no reader freezes.
            systemd.packages = lib.optional cfg.freezeProtection cfg.package;
            systemd.services."opencaster-guard@" = lib.mkIf cfg.freezeProtection {
              overrideStrategy = "asDropin";
              restartIfChanged = false;
            };
            boot.kernelParams = lib.optional cfg.kernelParameter
              ("usbhid.quirks=" + lib.concatStringsSep "," (
                map (id: "0x19f7:0x${id}:0x00000400")
                  (lib.take (places - builtins.length cfg.otherQuirks) usbModes.${cfg.console})
                ++ cfg.otherQuirks));
            assertions = [
              {
                assertion = !cfg.kernelParameter || builtins.length cfg.otherQuirks < places;
                message = "programs.opencaster.otherQuirks: the kernel takes ${toString places} usbhid.quirks entries in all, so at most ${toString (places - 1)} for other devices.";
              }
              {
                assertion = !cfg.kernelParameter
                  || lib.count (lib.hasPrefix "usbhid.quirks=") config.boot.kernelParams == 1;
                message = "Several usbhid.quirks are set and the kernel writes one over the other: move your entries to programs.opencaster.otherQuirks.";
              }
            ];
          };
        };

      formatter = forAll (pkgs: pkgs.nixpkgs-fmt);
    };
}
