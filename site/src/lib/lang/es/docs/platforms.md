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
| Linux, Mageia 10 | x86-64 y ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | el rpm de Fedora, probado en un contenedor Mageia 10, sin consola |
| Snap | x86-64 y ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | receta de snapcraft compilada en GitHub, instalada y ejecutada en la máquina, sin consola |
| Windows 10 y 11 | x86-64 | `x86_64-pc-windows-msvc` | en Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | compilación cruzada en Windows Server 2025 |
| Windows 10 | x86 de 32 bits | `i686-pc-windows-msvc` | compilación cruzada en Windows Server 2025 |
| macOS 12 y posteriores | Apple silicon e Intel | los dos en una sola aplicación | en macOS 15 |
| FreeBSD, NetBSD | x86-64 | `x86_64-unknown-freebsd`, `x86_64-unknown-netbsd` | solo comprobado por el compilador, sin paquete |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | solo comprobado por el compilador, sin paquete |

Ningún código depende de SSE, de NEON ni del orden de los bytes en la memoria. Los procesadores de 32 bits necesitan instrucciones
atómicas de 64 bits, que tienen ARMv7 y todos los x86 desde el Pentium; ARMv6 (Raspberry Pi 1 y Zero) no
es compatible.

## Qué funciona dónde

«Escrito» significa que el código existe y compila, pero nunca se ha probado con una consola.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Consola: faders, pads, ajustes, shows | funciona | escrito | escrito | sin acceso a la consola; la demostración funciona |
| Conectar y desconectar | lo avisa el sistema | se consulta cada segundo | se consulta cada segundo | no |
| Protección contra bloqueos | guardián o kernel, se comprueba antes de abrir | mira [más abajo](#freeze-protection) | mira más abajo | no procede |
| Varias consolas | sí | sí, se rechaza el almacenamiento mientras haya dos conectadas | igual que Windows | no |
| Almacenamiento de pads y tarjeta SD | udisks | escrito | escrito | no |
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

## Almacenamiento de la consola

La consola presta su almacenamiento de pads y su tarjeta SD como discos USB. OpenStentor los reconoce por su
identidad y por sus carpetas, y nunca toca otro disco.

- Linux: `lsblk` y `udisksctl`.
- Windows: el disco se encuentra con WMI. Después se bloquea y se desmonta con los controles de volumen
  documentados, que fallan si un programa aún tiene un archivo abierto. OpenStentor no usa «Expulsar»: el
  almacenamiento forma parte del mismo dispositivo USB que la interfaz de control y la tarjeta de sonido, y Windows
  lo apagaría todo. Esto pasa por Windows PowerShell; un ordenador cuya política prohíba
  `Add-Type` (modo de lenguaje restringido, Windows en modo S) no puede usar las transferencias.
- macOS: `diskutil`, y `system_profiler` para la identidad USB de cada disco. Cuando no dice nada, la tarjeta
  SD se reconoce solo por su nombre y su carpeta.

La consola nunca recupera su almacenamiento mientras este ordenador lo siga usando: OpenStentor lo desmonta primero,
también cuando lo montó una ejecución anterior o el sistema, y pregunta cuando no puede. macOS monta la tarjeta SD con
escritura; OpenStentor la vuelve a montar en solo lectura antes de leerla. Windows no puede: allí la tarjeta sigue
siendo escribible para los demás programas durante una copia, y OpenStentor solo la lee.

Con dos consolas conectadas, Windows y macOS rechazan cualquier almacenamiento mientras no se haya probado allí: mira
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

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

## Dónde está el código

`crates/device/src/platform`, `app/src/platform` y `crates/computer/src/system` contienen un archivo por
sistema con los mismos elementos en cada uno. Un sistema nuevo es un archivo nuevo ahí; el resto del código nunca pregunta
en qué sistema se ejecuta. Lo que le falta a un sistema es un error cuyo texto muestra la interfaz.
