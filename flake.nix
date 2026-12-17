{
  description = "OpenStentor: unofficial desktop companion for RØDECaster Pro II consoles";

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
        both = [ "0094" "0095" "0037" "0050" ];
      };
      version = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).workspace.package.version;
      libsFor = pkgs: with pkgs; [
        fontconfig
        libxkbcommon
        wayland
        libGL
        vulkan-loader
        libx11
        libxcursor
        libxi
        libxrandr
      ];
      toolsFor = pkgs: with pkgs; [ ffmpeg pipewire udisks xdg-utils zenity ];
    in
    {
      packages = forAll (pkgs: rec {
        openstentor = pkgs.rustPlatform.buildRustPackage {
          pname = "openstentor";
          inherit version;
          src = pkgs.lib.cleanSource ./.;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "openstentor" "-p" "openstentor-device" ];
          doCheck = false;

          nativeBuildInputs = [ pkgs.pkg-config pkgs.makeWrapper pkgs.python3 ];
          buildInputs = libsFor pkgs;

          installPhase = ''
            runHook preInstall
            patchShebangs packaging/third-party-notices.py packaging/linux/stage.sh packaging/linux/openstentor-protect packaging/linux/openstentor-guard-reload
            packaging/linux/stage.sh target/${pkgs.stdenv.hostPlatform.rust.rustcTarget}/release/openstentor / $out
            wrapProgram $out/bin/openstentor \
              --prefix PATH : ${pkgs.lib.makeBinPath (toolsFor pkgs)} \
              --prefix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath (libsFor pkgs)}
            runHook postInstall
          '';

          meta = {
            description = "Unofficial desktop companion for RØDECaster Pro II consoles";
            homepage = "https://github.com/BaptGosse/OpenStentor";
            license = pkgs.lib.licenses.mpl20;
            mainProgram = "openstentor";
            platforms = systems;
          };
        };
        default = openstentor;
      });

      apps = forAll (pkgs: rec {
        openstentor = {
          type = "app";
          program = "${self.packages.${pkgs.stdenv.hostPlatform.system}.openstentor}/bin/openstentor";
        };
        default = openstentor;
      });

      # A virtual machine with the module switched on: the program, the udev rule and the unit of the guard are
      # where the system looks for them. It needs /dev/kvm, so it runs on x86-64 only.
      checks.x86_64-linux.module = nixpkgs.legacyPackages.x86_64-linux.testers.runNixOSTest {
        name = "openstentor-module";
        nodes.machine = { ... }: {
          imports = [ self.nixosModules.default ];
          programs.openstentor.enable = true;
        };
        testScript = ''
          machine.wait_for_unit("multi-user.target")
          machine.succeed("openstentor --version")
          machine.succeed("grep -rl 19f7 /etc/udev/rules.d")
          machine.succeed("grep -rl uaccess /etc/udev/rules.d")
          machine.succeed("systemctl cat openstentor-guard@hidraw0.service | grep -q openstentor-guard")
          machine.succeed("test -x $(dirname $(readlink -f $(command -v openstentor)))/../libexec/openstentor/openstentor-guard")
        '';
      };

      devShells = forAll (pkgs: {
        default = pkgs.mkShell {
          packages = (with pkgs; [ cargo rustc clippy rustfmt rust-analyzer pkg-config just cargo-deny shellcheck ])
            ++ toolsFor pkgs;
          buildInputs = libsFor pkgs;
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (libsFor pkgs);
        };
      });

      nixosModules.default = { config, lib, pkgs, ... }:
        let cfg = config.programs.openstentor;
        in {
          options.programs.openstentor = {
            enable = lib.mkEnableOption "OpenStentor, the companion for RØDECaster Pro II consoles";
            package = lib.mkOption {
              type = lib.types.package;
              default = self.packages.${pkgs.stdenv.hostPlatform.system}.openstentor;
              defaultText = lib.literalExpression "openstentor.packages.\${system}.openstentor";
              description = "The OpenStentor package to install.";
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
              description = ''
                The console whose USB modes the kernel parameter covers. With "both", a Pro II and a Duo
                share the four places: two USB modes each. The guard has no such limit.
              '';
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
            systemd.services."openstentor-guard@" = lib.mkIf cfg.freezeProtection {
              overrideStrategy = "asDropin";
              restartIfChanged = false;
            };
            boot.kernelParams = lib.optional cfg.kernelParameter
              ("usbhid.quirks=" + lib.concatStringsSep "," (
                map (id: "0x19f7:0x${id}:0x00000400")
                  (lib.take (places - builtins.length cfg.otherQuirks) usbModes.${cfg.console})
                ++ cfg.otherQuirks));
            # A longer list is a danger with or without the guard and the parameter of this module.
            warnings =
              let
                entries = lib.concatMap (p: lib.splitString "," (lib.removePrefix "usbhid.quirks=" p))
                  (lib.filter (lib.hasPrefix "usbhid.quirks=") config.boot.kernelParams);
              in
              lib.optional (builtins.length entries > places) ''
                boot.kernelParams holds ${toString (builtins.length entries)} usbhid.quirks entries and the kernel takes ${toString places} in all.
                It ignores the rest, and the usbhid module may not start at all: USB keyboards and mice then stop
                working. Leave ${toString places} at most, in one usbhid.quirks, before the next restart:
                ${lib.concatStringsSep "," entries}
              '';
            assertions = [
              {
                assertion = !cfg.kernelParameter || builtins.length cfg.otherQuirks < places;
                message = "programs.openstentor.otherQuirks: the kernel takes ${toString places} usbhid.quirks entries in all, so at most ${toString (places - 1)} for other devices.";
              }
              {
                assertion = !cfg.kernelParameter
                  || lib.count (lib.hasPrefix "usbhid.quirks=") config.boot.kernelParams == 1;
                message = "Several usbhid.quirks are set and the kernel writes one over the other: move your entries to programs.openstentor.otherQuirks.";
              }
            ];
          };
        };

      formatter = forAll (pkgs: pkgs.nixpkgs-fmt);
    };
}
