# Sistemas y procesadores

La misma aplicación y las mismas páginas en todas partes. Lo que cambia depende de lo que cada sistema deja
hacer a un programa, y se enumera aquí.

El flujo de trabajo `Builds` compila y empaqueta todas las líneas de la primera tabla. Compilar no demuestra nada
sobre la consola: hasta ahora solo se ha probado con una consola real Linux en x86-64. Todo lo demás está a la espera
de las comprobaciones de [tests/15-platforms.md](tests/15-platforms.md).

## Plataformas de destino

| Sistema | Procesador | Target de Rust | Cómo se compila |
|---------|------------|----------------|-----------------|
| Linux, glibc 2.35 | x86-64 | `x86_64-unknown-linux-gnu` | de forma nativa en Ubuntu 22.04 |
| Linux, glibc 2.35 | ARM64 | `aarch64-unknown-linux-gnu` | de forma nativa en Ubuntu 22.04 para ARM |
| Linux, glibc 2.35 | ARMv7, coma flotante por hardware | `armv7-unknown-linux-gnueabihf` | compilación cruzada, se ejecuta con QEMU |
| Linux, glibc 2.35 | RISC-V 64 | `riscv64gc-unknown-linux-gnu` | compilación cruzada, se ejecuta con QEMU |
| Linux, glibc 2.35 | x86 de 32 bits con SSE2 | `i686-unknown-linux-gnu` | compilación cruzada, se ejecuta en la máquina de compilación |
| Linux, musl | x86-64 y ARM64 | el propio de Alpine | de forma nativa en Alpine 3.24 |
| Linux, openSUSE Leap 16.0 y Tumbleweed | x86-64 y ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm compilado en un contenedor Leap 16.0, probado en contenedores Leap y Tumbleweed, sin consola |
| Linux, RHEL 10 y su familia | x86-64 y ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm compilado en un contenedor AlmaLinux 10, probado en contenedores AlmaLinux, Rocky Linux y CentOS Stream, sin consola |
| Linux, Alpine 3.24 (apk) | x86-64 y ARM64 | el propio de Alpine | apk hecho a partir de la versión musl, probado en un contenedor Alpine, sin consola |
| NixOS, Nix | x86-64 y ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | compilado por Nix desde `flake.nix`, probado en un equipo con Nix y en una máquina virtual NixOS, sin consola |
| Flatpak | x86-64 y ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | compilado en el sandbox de Flatpak a partir de `Cargo.lock`, probado en ese sandbox, sin consola |
| Linux, Void (xbps) | x86-64 y ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | xbps hecho a partir de los archivos glibc y musl, probado en contenedores Void, sin consola |
| Linux, Slackware -current | x86-64 | `x86_64-unknown-linux-gnu` | SlackBuild que reempaqueta el archivo glibc (Slackware -current), solo instalado, actualizado y eliminado en un contenedor |
| Linux, Gentoo | x86-64 y ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | overlay con un ebuild de código fuente y otro binario, no probado |
| Snap | x86-64 y ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | receta de snapcraft compilada en GitHub, instalada y ejecutada en la máquina, sin consola |
| Windows 10 y 11 | x86-64 | `x86_64-pc-windows-msvc` | en Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | compilación cruzada en Windows Server 2025 |
| Windows 10 | x86 de 32 bits | `i686-pc-windows-msvc` | compilación cruzada en Windows Server 2025 |
| macOS 12 y posteriores | Apple silicon e Intel | los dos en una sola aplicación | en macOS 15 |
| FreeBSD 14 y 15 | x86-64 | `x86_64-unknown-freebsd` | en una máquina virtual de cada versión, como `.pkg` |
| FreeBSD 14 | ARM64 | `aarch64-unknown-freebsd` | compilado de forma cruzada en Linux, instalado en una máquina virtual ARM64 |
| OpenBSD 8.0, NetBSD 11.1, DragonFly 6.4 | x86-64 | `x86_64-unknown-openbsd`, `-netbsd`, `-dragonfly` | en una máquina virtual, como archivo comprimido; un fallo ahí no detiene nada más |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | solo comprobado por el compilador, sin paquete |

Ningún código depende de SSE, de NEON ni del orden de los bytes en la memoria. Los procesadores de 32 bits necesitan instrucciones
atómicas de 64 bits, que tienen ARMv7 y todos los x86 desde el Pentium; ARMv6 (Raspberry Pi 1 y Zero) no
es compatible.

## Qué funciona dónde

«Escrito» significa que el código existe y compila, pero nunca se ha probado con una consola.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Consola: faders, pads, ajustes, shows | funciona | escrito | escrito | FreeBSD: escrito. Los demás: sin acceso a la consola, la demo funciona |
| Conectar y desconectar | lo avisa el sistema | se consulta cada segundo | se consulta cada segundo | FreeBSD: buscado cada dos segundos. Los demás: no |
| Protección contra bloqueos | guardián o kernel, se comprueba antes de abrir | mira [más abajo](#freeze-protection) | mira más abajo | FreeBSD: véase más abajo. Los demás: sin consola |
| Varias consolas | sí | sí, se rechaza el almacenamiento mientras haya dos conectadas | igual que Windows | FreeBSD: sí, almacenamiento rechazado mientras haya dos conectadas. Los demás: no |
| Almacenamiento de pads y tarjeta SD | udisks | escrito | escrito | FreeBSD: el almacenamiento de los pads cuando está montado, no la tarjeta. Los demás: no |
| Medidores de nivel | PipeWire | WASAPI, escrito | Core Audio, escrito | no |
| Grabar en el ordenador el sonido de la consola | PipeWire | no | no | no |
| Reproducir grabaciones | `pw-play` | la propia aplicación | la propia aplicación | `pw-play` si está instalado |
| Previsualizaciones | `pw-play` | la propia aplicación | `afplay` | `pw-play` si está instalado |
| Mover aplicaciones entre canales de la consola | sí | solo desde los ajustes de Windows | macOS no lo ofrece | no |
| Fuentes combinadas | sí | no | no | no |
| Asignaciones MIDI | ALSA | WinMM, escrito | Core MIDI, escrito | no |
| Socket de automatización, instancia única | socket Unix | canal con nombre | socket Unix | socket Unix |
| WebSocket y OSC | sí | sí | sí | sí |
| Cuadro de diálogo de archivos | zenity o kdialog | Windows | macOS | zenity o kdialog |
| Papelera | freedesktop | Papelera de reciclaje | Papelera | freedesktop |
| Iniciar al abrir sesión | entrada de escritorio | clave `Run` del registro | agente de arranque | entrada de escritorio |
| Icono en el área de notificación, para seguir abierta sin ventana | sí | no | no | no |
| Notificaciones del escritorio | el servicio del escritorio | un toast hecho por PowerShell, sin botón | `osascript`, sin botón | el servicio del escritorio |
| Atajos de teclado globales | el portal GlobalShortcuts, donde el escritorio lo tiene | ninguno: la página da el comando que hay que asociar | ninguno: la página da el comando que hay que asociar | el portal GlobalShortcuts, donde el escritorio lo tiene |
| Sonidos reproducidos por un pad | `pw-play`, en la salida habitual o en un canal de la consola | la propia aplicación | `afplay` | `pw-play` si está instalado |
| Atajos de teclado pulsados por un pad | el portal RemoteDesktop, donde el escritorio lo tiene | ninguno: la página lo dice | ninguno: la página lo dice | el portal RemoteDesktop, donde el escritorio lo tiene |
| Conversión de sonido | ffmpeg | ffmpeg | ffmpeg | ffmpeg |

## Protección contra bloqueos

Cuando hay una sesión abierta, la consola envía sus actualizaciones y espera a que el ordenador las recoja. Si
ya nada lee, sus faders y sus botones dejan de responder hasta que se reinicia.

En Linux esto se ha observado. Un pequeño guardián que instalan los paquetes sigue leyendo, o lo hace el propio kernel con
un parámetro de arranque; OpenStentor comprueba, para cada consola, que uno de los dos lo hace antes de abrirla
([install.md](install.md#freeze-protection)).

En Windows y macOS:

- se sabe que la aplicación oficial funciona allí y que se puede cerrar, y que ninguno de los dos sistemas tiene un ajuste como
  el de Linux;
- no se sabe si el sistema sigue leyendo una interfaz definida por el fabricante que ningún programa tiene abierta.
  Ni Microsoft ni Apple lo documentan, y no se ha probado;
- lo que hace OpenStentor: la primera conexión inicia un lector que se queda hasta que se desconecta la consola
  o se cierra OpenStentor. Volver a conectar, enviar sonidos o cambiar de show nunca deja a la consola sin
  lector. Cerrar la aplicación sí lo deja, igual que cerrar la aplicación oficial.

La comprobación E15-30 resolverá la cuestión. Si la consola se bloquea cuando se cierra OpenStentor, el remedio es mantener
OpenStentor en ejecución.

En FreeBSD, `hidraw(4)` solo lee la tubería de interrupciones mientras su nodo está abierto, y se rechaza una segunda apertura (`EBUSY`). No se observó allí si la consola se congela cuando nada la lee. OpenStentor hace lo que en Windows y macOS: la primera conexión arranca un lector que se queda hasta que se desconecta la consola o se cierra OpenStentor, de modo que ningún otro programa puede abrir el nodo entretanto. La comprobación E15-72 resuelve la cuestión.

## Almacenamiento de la consola

La consola presta su almacenamiento de pads y su tarjeta SD como discos USB. OpenStentor los reconoce por su
identidad y por sus carpetas, y nunca toca otro disco.

- Linux: `lsblk` y `udisksctl`.
- Windows: el disco se encuentra con WMI. Después se bloquea y se desmonta con los controles de volumen
  documentados, que fallan si un programa aún tiene un archivo abierto. OpenStentor no usa «Expulsar»: el
  almacenamiento forma parte del mismo dispositivo USB que la interfaz de control y la tarjeta de sonido, y Windows
  lo apagaría todo. Esto pasa por Windows PowerShell; un ordenador cuya política prohíba
  `Add-Type` (modo de lenguaje restringido, Windows en modo S) no puede usar las transferencias.
- FreeBSD: `geom disk list` y `mount -p`; véase [BSD](#bsd).
- macOS: `diskutil`, y `system_profiler` para la identidad USB de cada disco. Cuando no dice nada, la tarjeta
  SD se reconoce solo por su nombre y su carpeta.

La consola nunca recupera su almacenamiento mientras este ordenador lo siga usando: OpenStentor lo desmonta primero,
también cuando lo montó una ejecución anterior o el sistema, y pregunta cuando no puede. macOS monta la tarjeta SD con
escritura; OpenStentor la vuelve a montar en solo lectura antes de leerla. Windows no puede: allí la tarjeta sigue
siendo escribible para los demás programas durante una copia, y OpenStentor solo la lee.

Con dos consolas conectadas, Windows y macOS rechazan cualquier almacenamiento mientras no se haya probado allí: mira
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

### Expulsar la tarjeta SD

Cuando la tarjeta se presta al ordenador y no hay ninguna copia en marcha, la página Grabaciones ofrece «Expulsar la tarjeta». Solo se puede expulsar la tarjeta SD, nunca el almacenamiento de los pads. Linux: `udisksctl unmount` y luego `udisksctl power-off`; si el sistema responde «ocupado», OpenStentor nombra los programas que tienen un archivo en la tarjeta. macOS: `diskutil eject`. Windows: el verbo «Expulsar» del Shell y una espera de diez segundos. Después la tarjeta se devuelve a la consola, y nunca se escribe nada en la tarjeta.

### Estado de la tarjeta

La línea sobre las grabaciones dice cuánto espacio queda y, cuando el ordenador tiene la tarjeta, lo que puede leer sin escribir: el sistema de archivos, el tamaño de la partición, el bloqueo y los indicadores «no cerrada correctamente» y «errores» del sector de arranque. El sector de arranque solo se lee si el sistema deja al usuario leer el disco y ningún programa tiene la tarjeta montada para escribir; si no, la línea se apoya en lo que dice la consola. Los tamaños se comparan con una tolerancia del 15 %.

## Medidores de nivel

En Linux, la tarjeta de sonido da el ID de producto USB y la disposición de canales. Windows y macOS solo dan un
nombre, así que la consola se reconoce por `RODECaster` en él, apartando el dispositivo de chat. Con el dispositivo multipista
de 20 canales, cada fader tiene su medidor; con el dispositivo estéreo, solo la mezcla principal. El
dispositivo multipista de Windows puede necesitar el controlador oficial; no se ha comprobado.

macOS pregunta al usuario antes de que una aplicación pueda escuchar un dispositivo de sonido.

## Sonido de las aplicaciones

- Linux: OpenStentor mueve las aplicaciones mediante PipeWire.
- Windows: el usuario puede dar a cada aplicación su propia salida en Configuración, Sistema, Sonido, Mezclador de volumen,
  y Windows la recuerda. Ninguna interfaz documentada permite que lo haga un programa.
- macOS: una sola salida para todo el ordenador. Solo las aplicaciones con sus propios ajustes de sonido pueden usar
  otro dispositivo. Para hacer más haría falta un controlador de sonido virtual; OpenStentor no instala ninguno.

`openstentor_computer::system::ROUTING` contiene estas explicaciones, los pasos y la dirección de la página
de ajustes, para que la página PC las muestre.

## Canales ofrecidos a otros programas

En Windows y macOS, el controlador de RØDE ofrece los canales de la consola como dispositivos. En Linux, el interruptor «Ofrecer cada canal a otros programas» (página PC, al pie de Canales virtuales) crea un micrófono virtual para la mezcla principal y para cada fader que lleva una fuente, por ejemplo «RØDECaster: Alice», con un proceso `pw-loopback` cada uno; hace falta `pw-loopback`. Escrito, aún sin probar en OBS ni en un DAW.

### Canales virtuales

Un [canal virtual](https://github.com/BaptGosse/OpenStentor/blob/main/docs/virtual-channels.md) ofrecido es una fuente propia, independiente del interruptor de arriba. Windows y macOS solo dejan que un controlador añada un micrófono, y OpenStentor no instala ninguno: cada dos segundos busca un cable virtual (CABLE Input, BlackHole, Loopback Audio, Soundflower) y reproduce en él cada canal ofrecido; el otro programa elige el otro lado del cable. El cable debe funcionar a 48 kHz. Escrito sin un ordenador Windows ni macOS, nunca probado.

## Dibujar la ventana

La tarjeta gráfica dibuja la ventana mediante OpenGL (basta con ES 2.0). Cuando no puede, OpenStentor se inicia
de nuevo por sí mismo con el renderizador por software. Elígelo directamente con una tarjeta gráfica antigua, en una máquina
virtual, en un escritorio remoto o donde el propio OpenGL esté emulado, lo cual es más lento que el renderizador
por software:

```
openstentor --renderer software
```

`--renderer gpu` prohíbe la alternativa. La variable `SLINT_BACKEND` (`winit-software`,
`winit-femtovg`) hace lo mismo y desactiva la alternativa automática.

## BSD

Cada archivo BSD se probó en una máquina virtual, sin consola: instalado, iniciado con `--version`, todas las páginas dibujadas con la consola simulada y sin tarjeta gráfica, actualizado y retirado (`.github/workflows/bsd.yml`). Ningún BSD ha visto una consola real.

### FreeBSD

La consola pasa por `hidraw(4)`, leído en `sys/dev/hid/hidraw.c` de FreeBSD 15.

- El módulo `hidraw` debe estar cargado (`kldload hidraw`). El núcleo de la 14.2 en adelante incluye la parte USB de la pila HID (`usbhid`); los anteriores no se miraron.
- `/dev/hidrawN` se abre una sola vez (una segunda apertura da `EBUSY`) y pertenece a root, grupo `operator`, modo 0600. El paquete crea el grupo `openstentor`, y una regla `devd` le da los nodos del fabricante `19f7`. Un script hace lo mismo con los nodos que ya están cuando arranca la máquina ([install.md](install.md#freebsd)).
- Los informes se leen y se escriben como en Linux: un `read(2)` por informe, y el primer byte de una escritura es el número del informe. Las escrituras hacia la consola son las de Linux, del mismo código, en el mismo orden y al mismo ritmo.
- FreeBSD rechaza una escritura antes de enviarla cuando tiene más bytes de los que cabe en el informe de salida (`ENOBUFS`) o cuando la interfaz no tiene tubería de interrupciones de salida (`ENODEV`); no recurre a una transferencia de control como hace Linux. Entonces nada llega a la consola, y OpenStentor lo dice.
- Las consolas salen del árbol de dispositivos (`sysctl dev.hidraw dev.hidbus dev.usbhid`): identificador USB, número de serie, versión y puerto. El descriptor de informe no se lee, lo que exige una `ioctl`: solo se reconocen los identificadores USB de la tabla, y un dispositivo USB que muestra varias interfaces HID se rechaza en lugar de adivinarse. Los nodos de `/dev` se miran cada dos segundos. Desconectar termina las lecturas con `EIO`; OpenStentor se reconecta cuando la consola vuelve.
- Almacenamiento de los pads: se usa cuando está montado, por ti (`mount -t msdosfs`) o por tu escritorio. OpenStentor nunca monta un disco, nunca formatea ninguno, y solo desmonta el volumen que se le dio (`umount`, que exige el permiso). El disco se reconoce por su descripción en `geom disk list` y por su carpeta, nunca por su identificador USB: el almacenamiento se rechaza mientras haya dos consolas conectadas. La tarjeta SD es exFAT, que FreeBSD solo lee con un port, y no da etiqueta: no se ofrece.
- Sonido: la escucha previa y los sonidos de los pads pasan por `pw-play` cuando PipeWire está instalado. Los medidores de nivel, la grabación del sonido de la consola y el traslado de aplicaciones entre canales exigen lo que PipeWire solo dice con ALSA, en Linux: las páginas dicen que no está disponible en este sistema. El complemento OSS de PipeWire no se probó.
- Carpetas, papelera, notificaciones y portales siguen las convenciones de freedesktop, por D-Bus donde el escritorio lo ofrece.

### OpenBSD, NetBSD y DragonFly

Compilan, y la ventana se abre con la consola simulada (`openstentor --demo`). La consola en sí no se ofrece; la aplicación dice «Este sistema todavía no puede acceder a la consola.» No se empezó, porque una suposición errónea escribe en una consola real:

- OpenBSD y NetBSD (`sys/dev/usb/uhid.c`, `sys/dev/hid/uhid.c`) conectan un nodo `uhid` por cada número de informe de una interfaz. La consola usa cuatro (de 1 a 4): un transporte abriría cuatro nodos y escribiría sin el número del informe, que el nodo añade por sí mismo. Nada de esto se probó, y sin `ioctl` nada dice qué nodo es qué consola.
- DragonFly conserva el antiguo `uhid(4)` de FreeBSD, que aquí no se leyó.

## Dónde está el código

`crates/device/src/platform`, `app/src/platform` y `crates/computer/src/system` contienen un archivo por
sistema con los mismos elementos en cada uno. Un sistema nuevo es un archivo nuevo ahí; el resto del código nunca pregunta
en qué sistema se ejecuta. Lo que le falta a un sistema es un error cuyo texto muestra la interfaz.
