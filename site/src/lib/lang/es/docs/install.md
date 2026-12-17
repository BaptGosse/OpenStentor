# Instalar OpenStentor

**Esta es una versión beta (0.3.0).** Los paquetes ya han salido, pero se ha confirmado poco en una consola real, y los archivos de Windows, macOS y BSD solo se han abierto en máquinas de prueba, sin consola. No la uses por primera vez durante un directo, y guarda antes tu configuración. Lo más corto es el repositorio rpm, deb o Arch descrito más abajo: OpenStentor se actualiza entonces con el sistema. Todos los archivos están también en la [página de versiones](https://github.com/BaptGosse/OpenStentor/releases).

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
| FreeBSD 14 | x86-64 | `openstentor-<version>-freebsd14-amd64.pkg` | |
| FreeBSD 14 | ARM64 | `openstentor-<version>-freebsd14-aarch64.pkg` | |
| FreeBSD 15 | x86-64 | `openstentor-<version>-freebsd15-amd64.pkg` | |
| OpenBSD, NetBSD, DragonFly | x86-64 | `openstentor-<version>-openbsd-x86_64.tar.gz` | `-netbsd-` y `-dragonfly-` en lugar de `-openbsd-` |
| Linux, glibc 2.35 y posteriores | x86-64 | `OpenStentor-<version>-x86_64.AppImage` | `openstentor_<version>_amd64.deb`, `openstentor-<version>-1.*.x86_64.rpm`, `openstentor-<version>-linux-x86_64.tar.gz`, `openstentor-<version>-1-x86_64.pkg.tar.zst` |
| Linux, glibc 2.35 y posteriores | ARM64 | `OpenStentor-<version>-aarch64.AppImage` | `openstentor_<version>_arm64.deb`, `openstentor-<version>-1.*.aarch64.rpm`, `openstentor-<version>-linux-aarch64.tar.gz`, `openstentor-<version>-1-aarch64.pkg.tar.zst` |
| Linux, glibc 2.35 y posteriores | ARMv7 con coma flotante por hardware | `openstentor_<version>_armhf.deb` | `openstentor-<version>-linux-armv7.tar.gz` |
| Linux, glibc 2.35 y posteriores | RISC-V 64 | `openstentor_<version>_riscv64.deb` | `openstentor-<version>-linux-riscv64.tar.gz` |
| Linux, glibc 2.35 y posteriores | x86 de 32 bits | `openstentor_<version>_i386.deb` | `openstentor-<version>-linux-i686.tar.gz` |
| Linux, musl (Alpine 3.24 y posteriores) | x86-64 | `openstentor-<version>-linux-musl-x86_64.tar.gz` | |
| Linux, musl (Alpine 3.24 y posteriores) | ARM64 | `openstentor-<version>-linux-musl-aarch64.tar.gz` | |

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

- **El programa portátil**, `openstentor-<version>-windows-<processor>-portable.exe`: un solo archivo, para quien no quiere nada más. Ábrelo donde está. Guarda sus ajustes, shows, grabaciones y caché en una carpeta `OpenStentor-data` a su lado, y no escribe nada en `%APPDATA%`, `%LOCALAPPDATA%` ni en el registro. Si no puede escribir ahí (unidad de solo lectura, Program Files), lo dice y usa las carpetas habituales. No puede arrancar con Windows, sus notificaciones salen con el nombre de Windows PowerShell, y Windows lo bloquea como los demás archivos, porque no está firmado (véase más abajo).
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

Los paquetes de los repositorios se llaman `openstentor`. Los archivos de repositorio son pequeños: la dirección
y la clave están en un paquete, `openstentor-release`, que viene con la aplicación, de modo que un cambio posterior de
dirección o de clave te llega con una actualización normal. Para saber cómo se construye y se publica esto, mira
[repositories.md](repositories.md).

### Fedora, Nobara, Bazzite y otros sistemas rpm (x86-64, ARM64)

```
sudo dnf config-manager addrepo --from-repofile=https://openstentor.baptgosse.eu/rpm/openstentor.repo
sudo dnf install openstentor
```

`dnf` muestra la clave y su huella digital la primera vez y pide importarla: compárala con la de arriba.
Con dnf 4 (Fedora 40 y anteriores, familia Red Hat), el primer comando es
`sudo dnf config-manager --add-repo https://openstentor.baptgosse.eu/rpm/openstentor.repo`.
En Silverblue, Kinoite y Bazzite:
`sudo curl -fsSLo /etc/yum.repos.d/openstentor.repo https://openstentor.baptgosse.eu/rpm/openstentor.repo && rpm-ostree install openstentor`,
y reinicia.

Para comprobar la clave sin instalar nada:
`curl -fsSL https://openstentor.baptgosse.eu/rpm/openstentor.asc | gpg --show-keys --fingerprint`.

Para desinstalar: `sudo dnf remove openstentor openstentor-release`. La clave se queda en la base de datos de rpm; para quitarla también, búscala
con `rpm -qa gpg-pubkey --qf '%{NAME}-%{VERSION}-%{RELEASE} %{SUMMARY}\n'` y pasa su nombre a `sudo rpm -e`.

### Debian, Ubuntu, Mint, Pop!_OS (amd64, arm64, armhf, riscv64, i386)

```
sudo curl -fsSL --create-dirs -o /etc/apt/keyrings/openstentor.gpg https://openstentor.baptgosse.eu/deb/openstentor.gpg -o /etc/apt/sources.list.d/openstentor.sources https://openstentor.baptgosse.eu/deb/openstentor.sources
sudo apt update && sudo apt install openstentor
```

La clave se usa solo para este repositorio (`Signed-By` en el archivo `.sources`), nunca con `apt-key`. Si falta `curl`, se instala con
`sudo apt install curl`. Para comprobar la clave: `gpg --show-keys --fingerprint /etc/apt/keyrings/openstentor.gpg`.

Para desinstalar: `sudo apt purge openstentor openstentor-release`. Si `openstentor-release` nunca se instaló, ejecuta también
`sudo rm /etc/apt/sources.list.d/openstentor.sources /etc/apt/keyrings/openstentor.gpg`.

### Arch, Manjaro, EndeavourOS (x86-64, ARM64)

```
curl -fsSL https://openstentor.baptgosse.eu/arch/openstentor.asc | sudo pacman-key --add - && sudo pacman-key --lsign-key 81F9713FF802032E525D7450016A27829811841F && sudo pacman -U https://openstentor.baptgosse.eu/arch/openstentor-release.pkg.tar.zst
printf '\n[openstentor]\nInclude = /etc/pacman.d/openstentor-mirrorlist\n' | sudo tee -a /etc/pacman.conf >/dev/null && sudo pacman -Syu openstentor
```

El primer comando confía solo en la clave cuya huella digital indicas: falla si la clave descargada es otra.
Un paquete no puede modificar `pacman.conf`, así que este solo apunta a `/etc/pacman.d/openstentor-mirrorlist`, un archivo
que pertenece a `openstentor-release` y que este paquete actualiza.

Para desinstalar: `sudo pacman -Rns openstentor openstentor-release`, borra las dos líneas `[openstentor]` de
`/etc/pacman.conf` y después `sudo pacman-key --delete 81F9713FF802032E525D7450016A27829811841F`.

### Otras distribuciones

AppImage, archivos comprimidos, Nix y Flatpak: mira las secciones siguientes.

## Camino corto por distribución

La tabla instala un archivo que has descargado; no se actualiza solo. Si tu sistema tiene un repositorio, mejor usa los de arriba.

| Distribución | Comando |
|--------------|---------|
| Fedora, Nobara, Bazzite (RPM) | `sudo dnf install ./openstentor-<version>-1.*.rpm` |
| Fedora Silverblue, Kinoite, Bazzite | `rpm-ostree install ./openstentor-<version>-1.*.rpm`, y reinicia |
| Debian, Ubuntu, Mint, Pop!_OS | `sudo apt install ./openstentor_<version>_amd64.deb` (`arm64` en ARM) |
| Arch, Manjaro, EndeavourOS | `sudo pacman -U ./openstentor-<version>-1-x86_64.pkg.tar.zst` (`aarch64` en ARM) |
| NixOS | mira [Nix](#nix) |
| Cualquier otra distribución | AppImage: `chmod +x OpenStentor-<version>-x86_64.AppImage && ./OpenStentor-<version>-x86_64.AppImage` |
| Alpine, postmarketOS | `sudo apk add fontconfig libxkbcommon mesa-gles ffmpeg pipewire-tools udisks2 xdg-utils zenity`, y descomprime el archivo `linux-musl` |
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

## Flatpak

El manifiesto es `packaging/linux/flatpak/io.github.baptgosse.OpenStentor.yml`. Por ahora se compila
en local (la lista de crates se genera, no se sube al repositorio):

```
git clone https://github.com/flatpak/flatpak-builder-tools
packaging/linux/flatpak/generate-sources.sh flatpak-builder-tools/cargo/flatpak-cargo-generator.py
cd packaging/linux/flatpak
flatpak-builder --user --install --force-clean build-dir io.github.baptgosse.OpenStentor.yml
```

Lo que concede el sandbox: `--device=all` (la única forma de llegar a `/dev/hidraw*`, y expone todos los
dispositivos), Wayland/X11, GPU, el socket de PipeWire, el bus del sistema de UDisks2 y `/run/media`.

Lo que no funciona: el sandbox no puede instalar la regla de udev ni el guardián contra bloqueos (haz las dos cosas en el sistema anfitrión,
mira más arriba; vuelve a iniciar el Flatpak después de instalar el guardián), y el entorno de ejecución no tiene `pw-dump`, `pw-record`, `pw-play`, `udisksctl`,
`ffmpeg`, `zenity` ni `kdialog`, así que la captura y la reproducción de audio, la importación de grabaciones y los cuadros de diálogo
que dependen de esas herramientas no están disponibles. Si puedes, elige un paquete nativo o el AppImage.

## Compilar desde el código fuente

Rust 1.92 o posterior, más los archivos de desarrollo de fontconfig y xkbcommon:

```
cargo build --release --locked -p openstentor -p openstentor-device
packaging/linux/stage.sh target/release/openstentor "$PWD/stage" /usr   # opcional, coloca los archivos
```

El perfil release usa LTO completo, una sola unidad de generación de código y símbolos eliminados: el enlazado
tarda de unos minutos a media hora y necesita unos 7 GB de memoria libre. Para compilaciones locales rápidas usa
`cargo build -p openstentor`.

## Desinstalar

Usa tu gestor de paquetes (`dnf remove openstentor`, `apt remove openstentor`, `pacman -R openstentor`, `pkg delete openstentor` en FreeBSD). Los archivos comprimidos de los demás BSD no tienen desinstalador: borra los archivos que lista `tar -tzf`.
El guardián de una consola conectada sigue funcionando hasta que la desconectes, para que la consola no
se bloquee. Si habías establecido el parámetro del kernel, ejecuta `openstentor-protect undo` antes de desinstalar el paquete, o
desde el árbol del código fuente después. Las preferencias y los shows se quedan en `~/.config/openstentor` y
`~/.local/share/openstentor`; bórralos a mano si quieres.
