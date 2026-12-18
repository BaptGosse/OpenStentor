# Instalar OpenStentor

**Esta es una versión beta (0.4.1).** Los paquetes ya han salido, pero se ha confirmado poco en una consola real, y los archivos de Windows, macOS y BSD solo se han abierto en máquinas de prueba, sin consola. No la uses por primera vez durante un directo, y guarda antes tu configuración. Lo más corto es el repositorio rpm, deb o Arch descrito más abajo: OpenStentor se actualiza entonces con el sistema. Todos los archivos están también en la [página de versiones](https://github.com/BaptGosse/OpenStentor/releases).

[Windows](#windows), [macOS](#macos), [FreeBSD](#freebsd), [OpenBSD, NetBSD y DragonFly](#openbsd-netbsd-and-dragonfly) o Linux, más abajo. Lo que funciona en cada sistema está en
[platforms.md](platforms.md).

## Nombres de archivo

Cada versión tiene un archivo por sistema y procesador. Los nombres nunca cambian de forma, de modo que un
botón de descarga se puede calcular a partir del sistema y del procesador:

| Sistema | Procesador | Archivo recomendado | Otros archivos |
|---------|------------|---------------------|----------------|
| Windows 10, 11 | x86-64 | `openstentor-<version>-windows-x86_64.msi` | `openstentor-<version>-windows-setup.exe`, cualquier procesador; `openstentor-<version>-windows-x86_64-portable.exe` y `openstentor-<version>-windows-x86_64.zip`, nada que instalar |
| Windows 11 | ARM64 | `openstentor-<version>-windows-aarch64.msi` | el mismo `-windows-setup.exe`; `-windows-aarch64-portable.exe` y `-windows-aarch64.zip` |
| Windows 10 | x86 de 32 bits | `openstentor-<version>-windows-i686.msi` | el mismo `-windows-setup.exe`; `-windows-i686-portable.exe` y `-windows-i686.zip` |
| Windows 10, 11 | los tres | `openstentor-<version>-windows.msixbundle`, solo cuando esté firmado | `openstentor-<version>-windows.appinstaller` al lado |
| macOS 12 y posteriores | Apple silicon e Intel | `openstentor-<version>-macos-universal.dmg` | |
| Linux, glibc 2.35 y posteriores | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.fc44.x86_64.rpm`, `openstentor-<version>-1.el10.x86_64.rpm`, `openstentor-<version>-1.suse.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst`, `OpenStentor-<version>-x86_64.flatpak`, `openstentor_<version>_amd64.snap`, `openstentor-<version>_1.x86_64.xbps`, `openstentor-<version>_1.x86_64-musl.xbps`, `openstentor-<version>-x86_64-1_bg.txz` |
| Linux, glibc 2.35 y posteriores | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.fc44.aarch64.rpm`, `openstentor-<version>-1.el10.aarch64.rpm`, `openstentor-<version>-1.suse.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst`, `OpenStentor-<version>-aarch64.flatpak`, `openstentor_<version>_arm64.snap`, `openstentor-<version>_1.aarch64.xbps`, `openstentor-<version>_1.aarch64-musl.xbps` |
| Linux, glibc 2.35 y posteriores | ARMv7 con coma flotante por hardware | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 y posteriores | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 y posteriores | x86 de 32 bits | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 y posteriores) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | `openstentor-<version>-r0.x86_64.apk`, `openstentor-openrc-<version>-r0.x86_64.apk` |
| Linux, musl (Alpine 3.24 y posteriores) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | `openstentor-<version>-r0.aarch64.apk`, `openstentor-openrc-<version>-r0.aarch64.apk` |
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` y `-dragonfly-` en lugar de `-openbsd-` |

`<version>` no lleva una `v` delante. Los archivos comprimidos de Linux contienen una carpeta `usr` que se descomprime en la raíz:
`sudo tar -xzf openstentor-<version>-linux-<processor>.tar.gz -C /`.

## Windows

Windows 10 y 11 son las únicas versiones de Windows para las que se compila OpenStentor: Rust exige Windows 10 desde la 1.78, y el
programa nunca se ha probado en nada más antiguo.

Hay tres maneras de instalarlo, con el mismo aspecto y el mismo resultado:

- **El `.msi`** (recomendado): ábrelo y sigue el asistente. Pregunta la carpeta y si se añade un acceso directo en el menú
  Inicio y en el escritorio y el comando `openstentor` en las terminales nuevas, y al final ofrece abrir OpenStentor.
  Habla el idioma de Windows: inglés, francés, alemán, español, italiano, neerlandés, ruso, chino (simplificado) y
  danés. Una versión anterior, incluida la 0.1.0, se reemplaza y Aplicaciones instaladas conserva una sola entrada.
- **El `-windows-setup.exe`**: un solo archivo para los tres procesadores. Elige el MSI correcto, muestra las mismas páginas en los
  mismos idiomas y lo instala. Se desinstala en Aplicaciones instaladas, como el MSI, que queda como única entrada.
  Pesa unas tres veces más, porque lleva los tres.

Otros dos no necesitan instalación, para una memoria USB o un ordenador donde no se puede instalar:

- **El programa portátil**, `openstentor-<version>-windows-<processor>-portable.exe`: un solo archivo, para quien no quiere nada más. Ábrelo donde está. Guarda sus ajustes, shows, grabaciones y caché en una carpeta `OpenStentor-data` a su lado, y no escribe nada en `%APPDATA%`, `%LOCALAPPDATA%` ni en el registro. Lo que borras va a la carpeta `Trash` que hay dentro, y la vacías tú. Si no puede escribir ahí (unidad de solo lectura, Program Files), lo dice y usa las carpetas habituales. Si ya se está ejecutando otra copia de OpenStentor, responde ella y el programa portátil lo dice: cierra primero la otra por completo. No puede arrancar con Windows, sus notificaciones salen con el nombre de Windows PowerShell, y Windows lo bloquea como los demás archivos, porque no está firmado (véase más abajo).
- **El `.zip`**: descomprímelo donde quieras y abre `OpenStentor.exe`; incluye también el programa de línea de comandos, `bin\openstentor.exe`. Usa `%APPDATA%\openstentor` como el MSI, salvo que haya una carpeta llamada `OpenStentor-data` junto a `OpenStentor.exe`: crea una para hacerlo portátil también, y el programa de línea de comandos la sigue.

Instalaciones silenciosas, para scripts y para una flota de equipos:

```
msiexec /i openstentor-<version>-windows-x86_64.msi /qn
msiexec /i openstentor-<version>-windows-x86_64.msi /qn DESKTOPSHORTCUT=1 STARTMENUSHORTCUT=0 ADDTOPATH=0 INSTALLFOLDER="D:\OpenStentor"
openstentor-<version>-windows-setup.exe /VERYSILENT /SUPPRESSMSGBOXES /TASKS="desktop,startmenu,path" /DIR="D:\OpenStentor"
msiexec /x openstentor-<version>-windows-x86_64.msi /qn
```

Desinstalar OpenStentor nunca borra tus shows, tus sonidos ni tus ajustes: se quedan en `%APPDATA%\openstentor`,
y el asistente lo dice antes de quitar nada.

Los archivos aún no están firmados: Windows muestra «Windows protegió su PC»; elige «Más
información» y después «Ejecutar de todos modos».

**MSIX.** El `.msixbundle` es el formato de Microsoft Store y del botón «Instalar» de Windows 11. No se
ofrece a nadie hasta que esté firmado, porque Windows rechaza un paquete sin firmar o firmado por un desconocido.
Cuando haya un certificado (secretos `MSIX_CERTIFICATE` y `MSIX_CERTIFICATE_PASSWORD`, variables `MSIX_IDENTITY_NAME`
y `MSIX_PUBLISHER`), el paquete se firma y viene con un `.appinstaller` que sirve el sitio; un doble clic en él
instala el paquete y lo mantiene actualizado. En la Store lo firma Microsoft. Lo que cambia respecto al MSI:

| | MSI, setup, zip | MSIX |
|-|-----------------|------|
| Dónde vive el programa | `C:\Program Files\OpenStentor` | `C:\Program Files\WindowsApps`, de solo lectura |
| Shows, sonidos, biblioteca | `%APPDATA%\openstentor` | `Documents\openstentor`, para que quitar el paquete los conserve |
| Ajustes y cachés | `%APPDATA%`, `%LOCALAPPDATA%` | las mismas carpetas, pero privadas del paquete y eliminadas con él |
| Inicio al iniciar sesión | clave `Run` del registro | la tarea de inicio del paquete (Configuración, Aplicaciones, Inicio) |
| Comando `openstentor` | `PATH` | un alias de ejecución, sin cambiar `PATH` |

La primera vez que se ejecuta el MSIX, copia los shows y la biblioteca de `%APPDATA%\openstentor` en `Documents\openstentor`
y deja los originales donde estaban. Los dos formatos se pueden instalar a la vez; quédate con uno.

Para convertir sonidos hace falta ffmpeg: `winget install Gyan.FFmpeg`.

## macOS

Abre el `.dmg` y arrastra OpenStentor a Aplicaciones. La aplicación aún no está notarizada: la primera
vez, macOS se niega a abrirla; ve a Ajustes del Sistema, Privacidad y seguridad, y elige «Abrir de todos
modos».

Los medidores de nivel escuchan el audio USB de la consola, así que macOS pide acceso al micrófono.
No se graba ni se envía nada; si lo rechazas, todo funciona salvo los medidores. Para convertir sonidos hace falta
ffmpeg: `brew install ffmpeg`.

## FreeBSD

Toma el `.pkg` de tu versión, 14 o 15: un paquete solo se instala en la versión para la que se hizo.

```
sudo pkg add ./openstentor-<version>-freebsd14-amd64.pkg
sudo pkg install libxkbcommon dejavu ffmpeg pipewire
```

Crea el grupo `openstentor`. Para llegar a una consola, carga el controlador, únete al grupo y deja que la regla le dé la consola. Una consola que se conecta recibe el grupo sola; el script sirve para las que ya estaban cuando arrancó la máquina:

```
sudo kldload hidraw
sudo sysrc -f /boot/loader.conf hidraw_load=YES
sudo pw groupmod openstentor -m "$USER"
sudo sysrc openstentor_hidraw_enable=YES
sudo service devd restart
sudo service openstentor_hidraw start
```

Vuelve a iniciar sesión para que el grupo cuente. Si OpenStentor dice que no tiene permiso para abrir la consola, los mismos pasos están en su página. La ventana necesita una fuente, una sesión X11 o Wayland y `libxkbcommon`; convertir sonidos necesita ffmpeg y la escucha previa necesita `pw-play`. El almacenamiento de los pads se usa cuando lo montas, por ejemplo con `sudo mount -t msdosfs /dev/da0s1 /mnt`, o cuando lo hace tu escritorio; OpenStentor nunca monta ni formatea un disco. Probado en una máquina virtual, sin consola: [platforms.md](platforms.md#freebsd).

## OpenBSD, NetBSD y DragonFly

Descomprime el archivo en la raíz, lo que deja los ficheros en `/usr/local`: `sudo tar -xzf openstentor-<version>-openbsd-x86_64.tar.gz -C /`. La ventana necesita una fuente, libxkbcommon y una sesión X11. Estos sistemas solo abren la interfaz con la consola simulada (`openstentor --demo`): no tienen acceso a la consola, y [platforms.md](platforms.md#openbsd-netbsd-and-dragonfly) explica por qué. Probado en una máquina virtual, sin consola.

## Linux

Objetivo: de la descarga a una consola conectada en dos minutos. Dos pasos:

1. instala el paquete (camino corto, más abajo);
2. conecta la consola y abre OpenStentor.

El AppImage y el Flatpak necesitan un tercer paso, mira [la protección contra bloqueos](#freeze-protection).

Los paquetes están en la [página de versiones](https://github.com/BaptGosse/OpenStentor/releases). Fedora, Debian, Ubuntu y Arch
tienen además un [repositorio](#repositories): lo añades una vez y el sistema actualiza OpenStentor junto con todo lo demás.
Cada archivo figura en `SHA256SUMS` y lleva una atestación de procedencia de compilación:

```
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify <file> --repo BaptGosse/OpenStentor
```

## Repositorios

Dos comandos por sistema; después, `dnf upgrade`, `apt upgrade` o `pacman -Syu` mantienen OpenStentor al día. Los
repositorios están firmados. La clave del proyecto tiene esta huella digital, que debes comparar antes de fiarte de ella:

```
81F9713FF802032E525D7450016A27829811841F
```

El repositorio es común a los programas de BaptGosse: [BaptGosse/linux-packages](https://github.com/BaptGosse/linux-packages). El paquete de este
se llama `openstentor`. Los archivos de repositorio son pequeños: la dirección y la clave están en un paquete, `baptgosse-release`, que
los comandos de abajo instalan junto con la aplicación, de modo que un cambio posterior de dirección o de clave te llega con
una actualización normal. Para saber cómo se construye y se publica esto, mira [repositories.md](repositories.md).

**Si añadiste el repositorio de OpenStentor para la 0.2.0**, no tienes que hacer nada: tu próxima actualización normal pasa el
ordenador a este. `dnf` pide una vez más que aceptes la clave, que es la misma, porque guarda una respuesta por dirección.
En Debian y Arch, el paquete que lleva la dirección conserva su nombre, `openstentor-release`, igual que la sección
`[openstentor]` de `pacman.conf`.

### Fedora, Nobara, Bazzite y otros sistemas rpm (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://packages.baptgosse.eu/rpm/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

`dnf` muestra la clave y su huella digital la primera vez y pide importarla: compárala con la de arriba.
Con dnf 4 (Fedora 40 y anteriores), el primer comando es
`sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm/baptgosse.repo`.
En Silverblue, Kinoite y Bazzite:
`sudo curl -fsSLo /etc/yum.repos.d/baptgosse.repo https://packages.baptgosse.eu/rpm/baptgosse.repo && rpm-ostree install baptgosse-release openstentor`,
y reinicia.

Para comprobar la clave sin instalar nada:
`curl -fsSL https://packages.baptgosse.eu/rpm/baptgosse.asc | gpg --show-keys --fingerprint`.

Para desinstalar: `sudo dnf remove openstentor baptgosse-release`. La clave se queda en la base de datos de rpm; para quitarla también, búscala
con `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` y pasa su nombre a `sudo rpm -e`.

### Debian, Ubuntu, Mint, Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/baptgosse.gpg https://packages.baptgosse.eu/deb/baptgosse.gpg -o /etc/apt/sources.list.d/baptgosse.sources https://packages.baptgosse.eu/deb/baptgosse.sources
sudo apt update && sudo apt install baptgosse-release openstentor
```

La clave se usa solo para este repositorio (`Signed-By` en el archivo `.sources`), nunca con `apt-key`. Si falta `curl`, se instala con
`sudo apt install curl`. Para comprobar la clave: `gpg --show-keys --fingerprint /etc/apt/keyrings/baptgosse.gpg`.

Para desinstalar: `sudo apt purge openstentor baptgosse-release`. Si `baptgosse-release` nunca se instaló, ejecuta también
`sudo rm /etc/apt/sources.list.d/baptgosse.sources /etc/apt/keyrings/baptgosse.gpg`.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://packages.baptgosse.eu/arch/baptgosse.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://packages.baptgosse.eu/arch/baptgosse-release.pkg.tar.zst
printf '\n[baptgosse]\nInclude = /etc/pacman.d/baptgosse-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

El primer comando confía solo en la clave cuya huella digital indicas: falla si la clave descargada es otra.
Un paquete no puede modificar `pacman.conf`, así que este solo apunta a `/etc/pacman.d/baptgosse-mirrorlist`, un archivo
que pertenece a `baptgosse-release` y que este paquete actualiza.

Para desinstalar: `sudo pacman -Rns openstentor baptgosse-release`, borra las dos líneas `[baptgosse]` de
`/etc/pacman.conf` y después `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`.

### openSUSE Leap 16.0, Tumbleweed (x86-64, ARM64)

```
sudo zypper addrepo https://packages.baptgosse.eu/rpm-suse/baptgosse.repo
sudo zypper install baptgosse-release openstentor
```

La primera vez `zypper` muestra la clave con su huella y pregunta si confías en ella: compárala con la de arriba.
Comprobar la clave sin instalar nada: `curl -fsSL https://packages.baptgosse.eu/rpm-suse/baptgosse.asc | gpg --show-keys --fingerprint`.

Quitar: `sudo zypper remove openstentor baptgosse-release`.

### AlmaLinux, Rocky Linux, CentOS Stream, RHEL 10 (x86-64, ARM64)

```
sudo dnf config-manager --add-repo https://packages.baptgosse.eu/rpm-el10/baptgosse.repo
sudo dnf install baptgosse-release openstentor
```

Si `dnf` no conoce `config-manager`, ejecuta antes `sudo dnf install dnf-plugins-core`. Después `dnf` pide importar la clave:
compara su huella con la de arriba. ffmpeg, que convierte los sonidos, viene de EPEL: `sudo dnf install epel-release`
antes del segundo comando. Comprobar la clave sin instalar nada: `curl -fsSL https://packages.baptgosse.eu/rpm-el10/baptgosse.asc | gpg --show-keys --fingerprint`.

Quitar: `sudo dnf remove openstentor baptgosse-release`.

### Otras distribuciones

AppImage, archivos comprimidos, Nix y Flatpak: mira las secciones siguientes.

## Tu distribución

Un solo paquete sirve a toda una familia: Ubuntu, Zorin OS y Pop!_OS usan el mismo deb, AlmaLinux y Rocky Linux el mismo rpm. La [página de descargas](https://openstentor.baptgosse.eu/downloads/) encuentra tu distribución por su nombre y da el archivo y el comando de su familia; esta tabla es la misma lista. «Basada en» es la base más antigua en la que se instala el archivo: el deb necesita glibc 2.35 (Debian 12, Ubuntu 22.04), el rpm de Fedora se compila en Fedora 44, el de RHEL en RHEL 10 y el de openSUSE en Leap 16.0. Una base más antigua no puede instalar el archivo, y el AppImage necesita la misma glibc: usa el Flatpak, con sus límites, o compila desde el código fuente.

<!-- distributions -->
| Distribución | Paquete | Instalar el archivo | Basada en |
|--------------|---------|------------------|----------|
| Debian | Debian | `sudo apt install ./<file>` | Debian 12+ |
| Ubuntu | Debian | `sudo apt install ./<file>` | Ubuntu 22.04+ |
| Linux Mint | Debian | `sudo apt install ./<file>` | Linux Mint 21+ |
| Zorin OS | Debian | `sudo apt install ./<file>` | Zorin OS 17+ |
| Pop!_OS | Debian | `sudo apt install ./<file>` | Ubuntu 22.04+ |
| elementary OS | Debian | `sudo apt install ./<file>` | elementary OS 7+ |
| KDE neon | Debian | `sudo apt install ./<file>` |  |
| MX Linux | Debian | `sudo apt install ./<file>` | MX Linux 23+ |
| Kali Linux | Debian | `sudo apt install ./<file>` |  |
| Raspberry Pi OS | Debian | `sudo apt install ./<file>` | Raspberry Pi OS 12 (Bookworm)+ |
| Deepin | Debian | `sudo apt install ./<file>` | Deepin 23+ |
| Fedora | Fedora | `sudo dnf install ./<file>` | Fedora 44+ |
| Nobara | Fedora | `sudo dnf install ./<file>` | Fedora 44+ |
| Ultramarine | Fedora | `sudo dnf install ./<file>` | Fedora 44+ |
| Bazzite | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Fedora Silverblue | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Fedora Kinoite | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Bluefin | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| Aurora | Fedora | `rpm-ostree install ./<file>` | Fedora 44+ |
| AlmaLinux | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| Rocky Linux | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| RHEL | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| CentOS Stream | RHEL | `sudo dnf install ./<file>` | RHEL 10+ |
| openSUSE Tumbleweed | openSUSE | `sudo zypper install --allow-unsigned-rpm ./<file>` |  |
| openSUSE Leap | openSUSE | `sudo zypper install --allow-unsigned-rpm ./<file>` | openSUSE Leap 16.0+ |
| openSUSE MicroOS | openSUSE | `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>` |  |
| Arch Linux | Arch | `sudo pacman -U ./<file>` |  |
| Manjaro | Arch | `sudo pacman -U ./<file>` |  |
| EndeavourOS | Arch | `sudo pacman -U ./<file>` |  |
| CachyOS | Arch | `sudo pacman -U ./<file>` |  |
| Garuda Linux | Arch | `sudo pacman -U ./<file>` |  |
| SteamOS | AppImage | `chmod +x ./<file>.AppImage && ./<file>.AppImage` |  |
| Alpine Linux | Alpine | `sudo apk add --allow-untrusted ./<file>` | Alpine 3.24+ |
| postmarketOS | Alpine | `sudo apk add --allow-untrusted ./<file>` | Alpine 3.24+ |
| NixOS | Nix | `nix run github:BaptGosse/OpenStentor` |  |
| Void Linux | Void | `xbps-rindex -a ./<file>.xbps && sudo xbps-install --repository=. openstentor` |  |
| Gentoo | AppImage, overlay | `chmod +x ./<file>.AppImage && ./<file>.AppImage` |  |
| Slackware | Slackware | `sudo upgradepkg --install-new ./<file>` | Slackware -current+ |
<!-- /distributions -->

En Bazzite, Silverblue, Kinoite, Bluefin y Aurora el comando superpone el paquete con `rpm-ostree`: reinicia para usarlo. En openSUSE MicroOS, Aeon y Kalpa el archivo entra en la siguiente instantánea y el sistema debe reiniciarse. En SteamOS las carpetas del sistema son de solo lectura y una actualización de SteamOS borra lo que se puso allí: usa el AppImage desde tu carpeta personal. La regla udev y la protección contra el bloqueo necesitan el sistema, y no se probaron allí.

Probado en un contenedor, sin consola: openSUSE Leap y Tumbleweed (zypper), AlmaLinux, Rocky Linux y CentOS Stream (dnf), Alpine (apk), NixOS (una máquina virtual) y el Flatpak (su propio sandbox). Cada prueba instala el archivo, ejecuta `openstentor --version`, abre cada página con la consola simulada sin tarjeta gráfica, actualiza desde la versión anterior cuando tiene el mismo tipo de archivo, y lo desinstala. No probados: RHEL en sí, postmarketOS, openSUSE MicroOS, SteamOS y los sistemas que usan el paquete de otro.

### openSUSE (Tumbleweed, Leap, MicroOS)

El rpm `openstentor-<version>-1.suse.<processor>.rpm` se compila en Leap 16.0 y también se instala en Tumbleweed. `sudo zypper install --allow-unsigned-rpm ./<file>` lo instala con lo que necesita: `pipewire-tools`, `udisks2`, `xdg-utils`, un diálogo de archivos (`zenity` o `kdialog`) y un `ffmpeg` (el `ffmpeg-7` de los repositorios del sistema, o el de Packman). La opción hace falta porque el paquete aún no está firmado. Para actualizar, instala el siguiente archivo del mismo modo: el guardián no se reinicia. Desinstalar: `sudo zypper remove openstentor`. En MicroOS: `sudo transactional-update pkg install --allow-unsigned-rpm ./<file>` y reinicia (no probado).

### RHEL 10, AlmaLinux, Rocky Linux, CentOS Stream

El rpm `openstentor-<version>-1.el10.<processor>.rpm` se compila en AlmaLinux 10, con las bibliotecas de RHEL 10. RHEL no incluye ffmpeg, que convierte los sonidos: viene de EPEL (`sudo dnf install epel-release` y luego `sudo dnf install ffmpeg-free`) o de RPM Fusion, así que el paquete solo lo recomienda, y todo funciona sin él salvo la conversión de sonidos y grabaciones. Instalar: `sudo dnf install ./<file>`; desinstalar: `sudo dnf remove openstentor`. RHEL 9 y anteriores (glibc 2.34) no pueden ejecutar el archivo: usa el Flatpak o compila desde el código fuente. RHEL en sí no se probó: necesita una suscripción, y el archivo se compila con las mismas fuentes y bibliotecas que el de AlmaLinux.

### Alpine y postmarketOS

Dos paquetes apk por procesador, hechos a partir del archivo musl sin volver a compilar: `openstentor` y `openstentor-openrc`, el servicio de la protección contra el bloqueo, que se instala con OpenRC. Hasta que exista el repositorio firmado: `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk`. Traen `ffmpeg`, `pipewire-tools`, `udisks2`, `xdg-utils` y `zenity`. Arranca el guardián con `sudo rc-update add openstentor-guard default && sudo rc-service openstentor-guard start`: corre un guardián por cada consola conectada, y detener el servicio los deja funcionando hasta que se desconecta la consola. La regla udev da acceso a la consola al usuario que está ante la pantalla con udev (eudev) y elogind; con mdev solo, únicamente root puede abrirla. Desinstalar: `sudo apk del openstentor-openrc openstentor`. postmarketOS usa los mismos paquetes; no se probó, la prueba se hace en Alpine.

### Void, Gentoo, Slackware, Snap

**Void Linux.** `openstentor-<version>_1.<processor>.xbps` (`x86_64` o `aarch64`, y `-musl` para la variante musl), hecho a partir del archivo de la misma libc: `xbps-rindex -a ./openstentor-<version>_1.x86_64.xbps && sudo xbps-install --repository=. openstentor`. Trae `ffmpeg`, `pipewire`, `udisks2`, `xdg-utils` y `zenity`, y un servicio runit para el guardián: `sudo ln -s /etc/sv/openstentor-guard /var/service/`. `packaging/linux/void/srcpkgs/openstentor/template` es la plantilla para void-packages, aún sin compilar. Los paquetes xbps se probaron en un contenedor, sin consola.

**Gentoo.** El overlay es la carpeta `packaging/gentoo`: `media-sound/openstentor` se compila desde el código fuente con los crates incluidos (Rust 1.92), `media-sound/openstentor-bin` toma el archivo de la versión. Pon la carpeta donde Portage lee un overlay, genera el `Manifest` con `pkgdev manifest` cuando la versión esté publicada y después `sudo emerge media-sound/openstentor-bin`. Con OpenRC, arranca el guardián con `rc-update add openstentor-guard default`. No probado: hace falta el árbol de Portage.

**Slackware.** `openstentor-<version>-x86_64-1_bg.txz`, hecho por `packaging/slackware/openstentor.SlackBuild` a partir del archivo glibc. Es para Slackware -current: el programa necesita glibc 2.35 y Slackware 15.0 tiene la 2.33. `sudo upgradepkg --install-new ./<file>` y luego arranca `/etc/rc.d/rc.openstentor-guard` desde `rc.local`. Solo se probaron la instalación, la actualización y la eliminación, en una imagen base sin escritorio, y allí no se ejecutó el programa.

**Snap.** `snap/snapcraft.yaml` compila `openstentor_<version>_<arch>.snap`: `sudo snap install --dangerous ./<file>` y después conecta a mano `sudo snap connect openstentor:raw-usb`, o la consola queda fuera de alcance. El guardián y el almacenamiento de la consola no funcionan en un snap. Publicar en la Snap Store necesita una cuenta y queda en manos del mantenedor.

**GNU Guix y Solus** no tienen paquete: ambos compilan desde el código fuente en su propio repositorio, con su propio Rust, y el AppImage, el Flatpak y el archivo ya funcionan allí.

## Camino corto por distribución

La tabla instala un archivo que has descargado; no se actualiza solo. Si tu sistema tiene un repositorio, mejor usa los de arriba.

| Distribución | Comando |
|--------------|---------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.fc44.x86_64.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.fc44.x86_64.rpm`, y reinicia |
| openSUSE Tumbleweed, Leap | `sudo zypper install --allow-unsigned-rpm ./openstentor-<version>-1.suse.x86_64.rpm` |
| AlmaLinux, Rocky Linux, RHEL, CentOS Stream 10 | `sudo dnf install ./openstentor-<version>-1.el10.x86_64.rpm` |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` en ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` en ARM) |
| NixOS | mira [Nix](#nix) |
| Cualquier otra distribución | AppImage: `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add --allow-untrusted ./openstentor-<version>-r0.x86_64.apk ./openstentor-openrc-<version>-r0.x86_64.apk` |
| Inmutables o solo con sandbox | Flatpak, con límites: mira [Flatpak](#flatpak) |

El RPM y el deb instalan solos las herramientas que necesitan para funcionar. El AppImage, el Flatpak y Nix
(fuera de NixOS) necesitan las herramientas que se indican más abajo en el sistema anfitrión.

La aplicación habla nueve idiomas. El chino necesita en el sistema una fuente con los caracteres han: la mayoría de los escritorios ya tienen una, y los paquetes solo la sugieren. Sin una fuente así, los caracteres chinos pueden verse como cuadrados vacíos: instala una, por ejemplo Noto Sans CJK.

## Desde una versión con el nombre anterior

La aplicación se llamaba OpenCaster antes de su primera versión pública. <!-- FORMER name -->

1. Instala OpenStentor. Sus paquetes rpm, deb y de Arch eliminan solos un paquete con el nombre anterior; en
   Windows, el nuevo `.msi` sustituye al antiguo. En macOS, tira la aplicación antigua a la papelera.
2. Si la versión antigua se instaló a mano, ejecuta `packaging/linux/remove-former.sh` desde el árbol del código fuente, una vez
   con `sudo` para los archivos de todo el sistema y otra sin él para los de tu carpeta personal. Muestra la
   lista y pregunta. Pueden estar instaladas las dos mientras tanto: dos guardianes que leen la misma consola no hacen ningún daño.
3. Desconecta la consola y vuelve a conectarla, cuando no la necesites: el guardián antiguo termina ahí. No lo detengas
   mientras la consola esté conectada.

En su primer arranque, OpenStentor copia los shows, los ajustes y el estado de la versión antigua, y deja los originales
donde están. Abre los shows, tableros y ajustes de voz guardados por ella. Un parámetro del kernel establecido por el antiguo asistente
sigue funcionando: `openstentor-protect` lo reconoce. Dos cosas no se traspasan: «Iniciar al iniciar sesión», que hay que volver a
activar en Ajustes, y las fuentes de micrófono creadas en la página PC, que siguen funcionando pero ya no
aparecen en la lista (archivos `60-*.conf` de `~/.config/pipewire/pipewire.conf.d`, que hay que borrar a mano).

## Herramientas de ejecución

OpenStentor llama a estos programas; los paquetes nativos dependen de ellos.

| Herramienta | Paquete (Fedora / Debian / Arch) | Para qué sirve |
|-------------|----------------------------------|----------------|
| `ffmpeg` | ffmpeg-free o ffmpeg / ffmpeg / ffmpeg | convertir grabaciones y sonidos de los pads |
| `pw-dump`, `pw-record`, `pw-play` | pipewire-utils / pipewire-bin / pipewire | dispositivos de audio de la consola y medidores |
| `udisksctl` | udisks2 / udisks2 / udisks2 | montar el almacenamiento de la consola |
| `zenity` o `kdialog` | zenity o kdialog | cuadros de diálogo de archivos |
| `xdg-open` | xdg-utils | abrir enlaces y carpetas |

## Acceso a la consola (udev)

Los paquetes instalan `70-openstentor.rules`, que marca el nodo `hidraw` de la consola con `uaccess` para que
el usuario con sesión iniciada pueda abrirlo sin ser root. El paquete lo aplica de inmediato, también a una consola
que ya esté conectada. Para el AppImage y el Flatpak, instálala una vez a mano:

```
sudo install -Dm644 70-openstentor.rules /etc/udev/rules.d/70-openstentor.rules
sudo udevadm control --reload-rules
```

(el archivo está en `packaging/linux/` del código fuente, y en `share/openstentor/udev/` en el Flatpak).

## Protección contra bloqueos

Cuando un programa ha hablado con la consola, esta informa al ordenador de cada cambio y espera
a que se lea el aviso. Si ya nada lee su interfaz de control, espera indefinidamente: los faders y
los botones dejan de responder hasta que la reinicias. Algo tiene que seguir leyendo.

### El guardián

Los paquetes lo instalan y no hay nada que configurar: ni un comando, ni un reinicio, ni un parámetro de arranque.

1. `openstentor-guard` es un programa pequeño que hace una sola cosa: lee la interfaz de control de una
   consola y lo descarta todo. Nunca escribe en ella.
2. Una regla de udev lo inicia como servicio en cuanto se conecta una consola de RØDE, sea cual sea su modelo y su modo
   USB: `openstentor-guard@hidraw12.service`, uno por consola.
3. Linux da a cada programa su propia copia de lo que envía la consola, así que el guardián no quita nada a
   OpenStentor. Duerme entre un aviso y el siguiente, sin temporizador.
4. Funciona sin ninguno de los poderes de root: sin red, con un solo dispositivo y en solo lectura.
5. Antes de abrir una consola, OpenStentor comprueba que un guardián escucha esa misma consola, o que el
   kernel lo hace (mira más abajo). Si no, no la abre y dice qué hay que hacer.
6. El guardián termina cuando se desconecta la consola, y nunca antes: una actualización no lo reinicia, y
   desinstalar el paquete no lo detiene.

En qué se apoya, momento a momento: [docs/architecture/freeze-guard.md](architecture/freeze-guard.md).

Para comprobarlo:

```
openstentor info                                  # Protection:  active (the guard is listening to the console)
systemctl list-units 'openstentor-guard@*'        # una línea por consola, active (running)
```

Para quitarlo, desinstala el paquete y desconecta la consola una vez. Para conservar el paquete sin el guardián:
`sudo systemctl mask openstentor-guard@.service`, y después desconecta la consola y vuelve a conectarla. No detengas
el servicio mientras la consola esté conectada: si un programa ha hablado con la consola, esta se bloquea en el
siguiente cambio.

| Instalado desde | Guardián |
|-----------------|----------|
| rpm, deb, Arch | sí, también para una consola que ya esté conectada |
| módulo de NixOS | sí (`freezeProtection`) |
| archivo comprimido `openstentor-<version>-linux-<arch>.tar.gz` | `sudo tar -xzf openstentor-*-linux-*.tar.gz -C /`, y después `sudo /usr/libexec/openstentor/openstentor-guard-reload` |
| código fuente | `just install`, y `just uninstall` para quitarlo |
| apk (Alpine, postmarketOS) | con OpenRC: `rc-update add openstentor-guard default` (ver arriba) |
| AppImage, Flatpak | no: no pueden instalar un servicio. Instala a su lado el archivo comprimido de arriba, o establece el parámetro del kernel |

### Sin systemd

udev no puede ejecutar un programa de larga duración, así que tu gestor de servicios tiene que iniciar el guardián. Lo más sencillo es el
parámetro del kernel que se describe más abajo. O bien toma el guardián del archivo comprimido y ejecuta este script como servicio que
se vuelve a iniciar cuando termina, por ejemplo como `/etc/sv/openstentor-guard/run` con runit, o con
`supervisor=supervise-daemon` y `respawn_delay=2` con OpenRC:

```sh
#!/bin/sh
# Vigila la primera consola de RØDE que encuentre.
for uevent in /sys/class/hidraw/hidraw*/device/uevent; do
    grep -qs '^HID_ID=0003:000019F7:' "$uevent" || continue
    node=${uevent#/sys/class/hidraw/}
    exec /usr/libexec/openstentor/openstentor-guard "/dev/${node%%/*}"
done
sleep 2
```

OpenStentor reconoce ese guardián igual que el otro. Nadie lo ha probado todavía en estos sistemas.

### Parámetro del kernel

El kernel puede leer la consola por sí mismo. Hace falta un parámetro de arranque y un reinicio. Para una Pro II:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400
```

para una Duo:

```
usbhid.quirks=0x19f7:0x0095:0x00000400,0x19f7:0x0050:0x00000400,0x19f7:0x0093:0x00000400,0x19f7:0x0079:0x00000400
```

y para las dos en un mismo ordenador, que comparten los lugares, dos modos USB cada una:

```
usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0095:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0050:0x00000400
```

Al establecer el parámetro se sustituye todo lo anterior: no uses nunca la línea de un modelo en un ordenador que tenga los dos. El
guardián cubre todos los modos de todas las consolas.

El kernel admite **cuatro entradas en total**, sumados todos los dispositivos. Ignora el resto, y donde `usbhid` es
un módulo (Debian, Ubuntu), una lista más larga impide que el controlador arranque: los teclados y ratones USB dejan de
funcionar, con guardián o sin él. Las versiones anteriores de esta página daban de siete a catorce entradas: si
las copiaste, ejecuta el asistente de abajo antes de reiniciar. OpenStentor avisa de una lista así. Un segundo `usbhid.quirks` se escribe encima del primero: deja solo uno.

Los cuatro ID son los modos USB normales del modelo. El segundo puerto USB, que no acepta órdenes, y el
modo de actualización del firmware se dejan fuera.

**Ningún paquete cambia los parámetros de arranque.** Lo haces tú, con la consola conectada y con un asistente que muestra antes
su plan:

```
sudo /usr/libexec/openstentor/openstentor-protect            # muestra el plan, no cambia nada
sudo /usr/libexec/openstentor/openstentor-protect apply      # muestra el plan, pregunta y aplica
sudo /usr/libexec/openstentor/openstentor-protect undo       # quita solo nuestras entradas
```

Conserva las entradas de tus otros dispositivos y da a la consola los lugares que quedan, empezando por su ID USB
actual. Una Pro II y una Duo comparten esos lugares, también cuando una de las dos está desconectada. Si ya hay cuatro entradas de otros dispositivos, no queda sitio para la consola, y lo dice: usa el guardián.

Detecta rpm-ostree, grubby, GRUB (`/etc/default/grub`) y systemd-boot (`/etc/kernel/cmdline`),
no hace nada si ya está aplicado, nunca borra un archivo (los archivos editados reciben una copia `.openstentor.bak`)
y pregunta antes de actuar (`--yes` para saltarse la pregunta, `--method` para forzar una detección, `--console
pro-ii` o `--console duo` cuando la consola no está conectada). Reinicia después: el kernel lee el
parámetro solo mientras arranca, y nada lo aplica antes. `openstentor info` indica si la
protección está activa y avisa cuando el próximo reinicio la perdería. El script también está en el árbol
del código fuente (`packaging/linux/openstentor-protect`), para el AppImage, el Flatpak y las instalaciones manuales.

El parámetro y el guardián pueden usarse a la vez. Si tienes el guardián, puedes quitar el parámetro con
`undo`.

## Nix

```
nix run github:BaptGosse/OpenStentor          # pruébalo
nix develop github:BaptGosse/OpenStentor      # entorno de desarrollo
```

En NixOS, añade el flake como entrada y activa el módulo. Instala el paquete, las reglas de udev y
el guardián contra bloqueos (se desactiva con `freezeProtection = false`). `kernelParameter = true` añade el parámetro del
kernel, para una Pro II; para una Duo con `console = "duo"` o para las dos con `console = "both"`; las entradas de otros dispositivos van entonces en
`otherQuirks`, no en un segundo `usbhid.quirks`:

```nix
{
  imports = [ openstentor.nixosModules.default ];
  programs.openstentor.enable = true;
}
```

El flake está bloqueado: `flake.lock` fija la versión de nixpkgs. El workflow Builds lo compila en x86-64 y ARM64, lo ejecuta, abre cada página, lo instala y lo quita desde un perfil, y arranca una máquina virtual NixOS con el módulo activado, donde se buscan el programa, la regla udev y la unidad del guardián.

## Flatpak

El bundle `OpenStentor-<version>-<processor>.flatpak` está en cada versión: `flatpak install --user ./OpenStentor-<version>-x86_64.flatpak` (el runtime viene de Flathub). Se compila sin conexión a partir de `Cargo.lock` con el manifiesto `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. Enviarlo a Flathub queda en manos del mantenedor: `packaging/linux/flatpak/flathub-manifest.sh` genera el manifiesto, con el archivo fuente de la versión, y la lista de crates que hay que entregar.

Lo que recibe el sandbox, y nada más: `--device=all` (la única forma de llegar a `/dev/hidraw*`, y expone todos los dispositivos), la ventana (Wayland o X11 y la tarjeta gráfica), el socket de PipeWire, vistas de solo lectura de `/run/openstentor-guard` y `/sys/module/usbhid`, y los servicios de notificaciones y de la bandeja. No tiene acceso a tus archivos, a los discos USB ni al bus del sistema: `flatpak override --user --filesystem=<folder>` le da una carpeta.

Lo que no funciona dentro: el sandbox no puede instalar ni la regla udev ni la protección contra el bloqueo (haz ambas en el anfitrión, ver arriba, y vuelve a lanzar el Flatpak), y el runtime no tiene `pw-dump`, `pw-record`, `pw-play`, `udisksctl`, `ffmpeg`, `zenity` ni `kdialog`. Los dispositivos de audio de la consola, grabar y reproducir, las transferencias desde la tarjeta SD y el almacenamiento de los pads, la conversión de sonidos y los diálogos de archivos no están disponibles. Prefiere un paquete nativo o el AppImage cuando puedas. El bundle se probó en un sandbox de Flatpak, sin consola.

## Compilar desde el código fuente

Rust 1.92 o posterior, más los archivos de desarrollo de fontconfig y xkbcommon:

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # opcional, coloca los archivos
```

El perfil release usa LTO completo, una sola unidad de generación de código y símbolos eliminados: el enlazado
tarda de unos minutos a media hora y necesita unos 7 GB de memoria libre. Para compilaciones locales rápidas usa
`cargo build -p openstentor`.

## Actualizar

Un paquete de uno de nuestros repositorios se actualiza con el sistema. Con Nix, actualiza el flake (`nix flake update`) y vuelve a construir. Un archivo instalado a mano (rpm, deb, Flatpak, AppImage, archivo comprimido, instalador de Windows o macOS) no: instala la versión siguiente encima. Tus shows y tus ajustes se quedan.

OpenStentor puede avisarte de que hay una versión nueva. En Ajustes, Acerca de, **Buscar una versión nueva** pregunta una vez y da el resultado en una frase: tienes la última versión, hay una versión disponible, o por qué no pudo buscar. **Buscar una vez al día** está desactivado hasta que lo actives. Una búsqueda es una petición normal a `openstentor.baptgosse.eu`, para un archivo de unos pocos bytes que nombra la última versión publicada (`https://openstentor.baptgosse.eu/version.json`). Lleva el nombre `OpenStentor` y nada más: ni versión, ni sistema, ni identificador. No se descarga ni se instala nada.

Con el interruptor activado, la aplicación busca como máximo una vez al día, un minuto o más después de arrancar, nunca mientras se graba, y solo dice algo cuando hay una versión nueva: una línea discreta, una vez por versión, que «Ahora no» oculta. Si OpenStentor viene de uno de nuestros repositorios (dnf, zypper, apt o pacman), la línea dice que el gestor de paquetes traerá la versión nueva; si no, también con Nix, abre la página de descargas. Sin ventana, `openstentor check-update` (o `openstentor --check-update`) muestra el resultado y termina con 0 haya o no algo nuevo, y con un error solo si no pudo buscar. El Flatpak no tiene acceso a la red, así que no puede buscar: la última versión está en la página de descargas.

## Desinstalar

Usa tu gestor de paquetes (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`, `zypper remove openstentor`, `apk del openstentor-openrc openstentor`, `pkg delete openstentor` en FreeBSD). Los archivos comprimidos de los demás BSD no tienen desinstalador: borra los archivos que lista `tar -tzf`.
El guardián de una consola conectada sigue funcionando hasta que la desconectes, para que la consola no
se bloquee. Si habías establecido el parámetro del kernel, ejecuta `openstentor-protect undo` antes de desinstalar el paquete, o
desde el árbol del código fuente después. Las preferencias y los shows se quedan en `~/.config/openstentor` y
`~/.local/share/openstentor`; bórralos a mano si quieres.
