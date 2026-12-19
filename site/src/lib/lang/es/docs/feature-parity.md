# Equivalencia de funciones con las herramientas oficiales de la RØDECaster

Esta página enumera lo que puede hacer la RØDECaster Pro II (y su hermana pequeña, la RØDECaster Duo), con su propia
pantalla táctil y con el software de escritorio de RØDE, y cuánto de eso cubre OpenStentor hoy. Está escrita a partir de
las guías de usuario públicas de RØDE, de sus artículos de ayuda y de las notas de las versiones del firmware (las fuentes y los detalles numéricos están en
[reference-values.md](reference-values.md)). No reproduce el texto de RØDE.

Cómo leer las columnas:

- **Dónde, oficialmente**: `console` (solo la pantalla táctil y los botones), `app` (solo la aplicación de escritorio oficial), `both`.
- **Desde FW**: primer firmware que ofrece la función, cuando RØDE lo documenta; `1.0.0` significa «desde el lanzamiento»;
  un guion significa que las fuentes no lo dicen.
- **OpenStentor hoy**: `yes`, `yes (sim)`, `partial`, `no`, `out of scope` o `n/a`, según el código y el libro de pruebas.
  `yes` significa visto funcionando en una consola real. `yes (sim)` significa escrito
  y utilizable con la consola simulada integrada, pero aún sin confirmar en una real. Las pruebas están escritas pero todavía no se han
  ejecutado, así que `(sim)` no significa probado. `partial` indica en las Notas qué falta. Toma esta columna como una instantánea: el código cambia rápido.
- Los elementos que por su naturaleza solo puede hacer la herramienta oficial se marcan como **fuera del alcance**, con una referencia a la herramienta oficial.

Nombres: RØDE llama ahora a su aplicación de escritorio «RØDECaster App» (introducida con la aplicación 2.0.94, en mayo de 2025). Las guías más antiguas
y algunas páginas aún dicen «RØDE Central», que hoy es el nombre de la aplicación multiproducto independiente de RØDE.

## 1. Entradas y micrófonos

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Cuatro entradas combo XLR/TRS (micrófono, línea, instrumento) | both | 1.0.0 | yes (sim) | Se leen la lista de entradas y el estado de cada una; en las filas siguientes se indica qué se puede escribir. |
| Ganancia del micrófono en dB (pasos + y -) | both | 1.0.0 | yes (sim) | El rango del previo es de 0 a 76 dB. |
| Alimentación phantom (48 V) activada o desactivada | both | 1.0.0 | yes (sim) | |
| Tipo de micrófono («mic locker»: nivel y voz de cada micrófono) | both | 1.0.0 | yes (sim) | Se pueden elegir los once tipos que ofrece la consola. |
| Modos de entrada: dinámico o de condensador universal, línea, instrumento | both | 1.0.0 | yes (sim) | La ganancia y el estado del procesamiento se recuerdan para cada tipo de entrada desde la 1.2.0. |
| Inversión de fase (polaridad) | console | - | yes (sim) | No documentado en la guía pública. |
| Enlace estéreo de entradas contiguas (1-2, 2-3, 3-4) | both | 1.0.0 | yes (sim) | El par enlazado se panoramiza a la izquierda y a la derecha por completo, con dos medidores por fader. |
| Color del canal | both | 1.0.0 | yes (sim) | |
| Nombres de canal personalizados | console | - | partial | Puedes poner nombre a un canal desde el título de la página Canales; el nombre se queda en este PC, para cada consola y cada canal, y nunca se escribe en la consola. Se muestra mientras el canal reproduce la fuente para la que se dio; si lo vacías, vuelve el nombre de la fuente. |
| Canal Bluetooth (un dispositivo a la vez) | both | 1.0.0 | yes (sim) | La ganancia y el trim están activos desde la 1.1.2. |
| Canales USB 1 Main, USB 1 Chat, USB 2 | both | 1.0.0 | yes (sim) | Se puede elegir la fuente y ajustar su nivel. |
| Canales inalámbricos: receptores RØDE Series IV integrados (dos en la Pro II, uno en la Duo) | both | 1.2.0 | partial | Un canal inalámbrico se puede asignar a un fader. Ajustes, Micrófonos inalámbricos, y la página Canales muestran el transmisor de cada receptor: conectado o no, batería, silenciado y grabación, en la medida en que la consola los envía. Todavía no se ha leído nada de un transmisor real, así que el significado de estos valores es la mejor lectura de sus nombres (véase [values.md](protocol/values.md), sección 2.4). El nombre de un transmisor no se envía: solo su modelo, que es una lectura probable. |
| Emparejar o desemparejar un transmisor inalámbrico, y su estado (conexión, grabación, mute, batería) | both | 1.2.0 | partial | El estado se lee, nunca se escribe. El emparejamiento y la desvinculación se hacen en la consola. Los números de serie quedan ocultos hasta que los pides, y nunca van a un registro ni a una exportación. Los valores de la señal se muestran tal como se envían en el modo avanzado: su escala no se conoce. |
| Control del transmisor inalámbrico PRO desde la consola | console | 1.3.2 | no | |
| Receptor Wireless GO II / GO (Gen 3) / ME / PRO en USB 2 como canal estéreo adicional | both | 1.5.0 | no | |
| Receptor Wireless MICRO CAMERA en USB 2 | both | 1.6.5 | no | |
| Micrófonos USB de RØDE conectados a USB 2 (PodMic USB, NT-USB+, NT-USB Mini, VideoMic NTG, VideoMic GO II, XCM-50, XDM-100) | both | 1.3.2 | no | El procesamiento de la consola no se aplica a ellos; el procesamiento del propio micrófono se controla desde la pantalla del canal. RØDE no admite micrófonos USB de otras marcas. |
| Canales CallMe (invitados remotos) como entradas del mezclador | both | 1.6.3 | partial | Los canales de llamada se pueden asignar a un fader y se puede ajustar su nivel. Consulta la sección 9. |
| Entradas de dispositivos virtuales (Game, Music, A, B) | both | 1.3.4 / 1.4.4 | yes (sim) | En Linux, la página Computer traslada las aplicaciones a ellas. |
| Entrada de auriculares TRRS de 3,5 mm (solo Duo) | console | Duo launch | yes (sim) | Comparte la mezcla de Headphones 1. |

## 2. Procesamiento de los canales

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Procesamiento activado o desactivado por canal (cualquier canal salvo los pads SMART) | both | 1.0.0 | yes (sim) | Corregido en la 1.3.3: el procesamiento seguía activado tras reiniciar cuando se había desactivado. |
| Editor sencillo (Depth, Sparkle, Punch) | both | 1.0.0 | yes (sim) | La escala que se muestra es una suposición, por confirmar en el hardware. |
| Editor avanzado, una página por procesador APHEX, visualizador en vivo | both | 1.0.0 | yes (sim) | Se dibujan las curvas del ecualizador, el filtro, la puerta, el de-esser y el compresor. La reducción de ganancia no se muestra: la consola no envía ningún valor para ella (véase la fila sobre la medición Broadcast). |
| Filtro de paso alto | both | 1.0.0 | yes (sim) | Algunos indicadores de ampliación de rango tienen un significado desconocido. |
| Puerta de ruido (umbral, ataque, retención, relajación, rango, histéresis) | both | 1.0.0 | yes (sim) | Las unidades que se muestran aún se están calibrando. Etiquetas corregidas en la 1.0.6. |
| Supresor de sibilancias (de-esser) | both | 1.0.0 | yes (sim) | |
| Compresor | both | 1.0.0 | yes (sim) | Tratamiento de la relación corregido en la 1.6.3 y la 1.7.0. La curva de la relación que se muestra no está confirmada. |
| EQ paramétrico de tres bandas (shelf grave, campana media, campana aguda, ganancia, Q) | both | 1.0.0 | yes (sim) | |
| Aural Exciter | both | 1.0.0 | yes (sim) | Problema de ruido corregido en la 1.5.2. |
| Big Bottom | both | 1.0.0 | yes (sim) | |
| Panorama | both | 1.0.0 | yes (sim) | Los canales enlazados en estéreo se panoramizan por completo a cada lado. |
| Ajustes preestablecidos de procesamiento: Neutral, Podcast Studio, Broadcast | both | 1.0.0 | yes (sim) | Se escribe la selección del ajuste; antes de la 1.0.8, los ajustes no se borraban al crear un show nuevo. |
| Guardar y borrar ajustes de procesamiento propios | console | 1.0.0 | partial | Tus presets se guardan en el PC, no en la consola. |
| Efectos de canal siempre activos: reverberación y eco | console | 1.0.0 | yes (sim) | La reverberación y el eco están en el paso Effects de la página Channels. |
| Medidor de reducción de ganancia en el modo de medición Broadcast | console | 1.0.0 | no | Nada que dibujar: el estado de la consola solo tiene medidores de nivel y de pico, y ningún documento del protocolo nombra un valor para lo que quitan el compresor, la puerta o el de-esser. No se muestra en vez de inventarla. El libro de pruebas (E05-40) se lo pregunta a una consola. |
| Controles finos de los efectos de voz | console | 1.0.9 | yes (sim) | El paso Effects de la página Channels los ofrece. |

## 3. Faders y mezclas

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Seis faders físicos y tres virtuales (Pro II); cuatro más tres (Duo) | both | 1.0.0 | yes | Se muestran las posiciones, los colores y los mutes en directo. |
| Asignar cualquier entrada a cualquier fader; disposición con arrastrar y soltar | both | 1.0.0 | partial | La fuente de un canal se elige en la página Canales. «Ordenar los canales» (el botón de la parte superior de esa página) muestra los faders en orden con las fuentes que no están en ninguno: arrastra una fuente o un fader sobre un fader para ponerla allí o cambiar de sitio, suelta un fader sobre la lista para liberarlo, o elige uno y luego elige adónde va, también con el teclado. No se escribe nada mientras se ordena: los cambios se listan («Fader 3: Music en lugar de Game»), una fuente que se oiría nada más llegar se anuncia antes de aplicar (un fader arriba, uno cuya posición la consola no indica, un canal en escucha, una fuente con nivel propio en una mezcla), y luego los pasos se escriben uno a uno, en un orden que nunca pide una fuente en dos faders, parando si entretanto cambia una fuente en la consola, y el resultado se compara con el estado completo de la consola antes de darlo por hecho. Solo se mueve la fuente: la página dice que el gate, el EQ, el compresor, el de-esser, el preajuste, el pan y el silencio se quedan con el fader. Un solo Deshacer, con la misma pregunta, devuelve la disposición anterior, y tras una parada a medias se puede devolver al borrador. Las disposiciones se pueden guardar con un nombre para cada consola, y «como en una consola nueva» se ofrece para la Pro II y la Duo (guías). Escrito; aún no probado en el simulador ni en una consola real. |
| Control del nivel de los faders desde el ordenador | app | - | yes | Visto en los faders virtuales. El nivel de un fader físico solo se puede escribir después de activarlo en los ajustes. |
| Mute por canal | both | 1.0.0 | yes | Desde la página Console, la página Mixes y la línea de comandos. |
| Escucha (solo) por canal, en modo post-fader o pre-fader | both | 1.0.0 | yes | El solo solo se oye en Headphones 1. |
| Canal de retorno al pulsar Listen y Mute a la vez | console | 1.0.0 | no | |
| Medidores de nivel: Default o Broadcast (dBFS más reducción de ganancia) | console | 1.0.0 | partial | El estilo se puede elegir en Ajustes; la reducción de ganancia no se muestra, la consola no envía ningún valor para ella. |
| Marcas de ganancia unidad, indicación de «fader a cero» | console | 1.0.5 | yes (sim) | En los faders dibujados en Mezclas y PC y en la página Consola: la marca larga está en 0 dB y una segunda queda frente a ella; ambas se engrosan cuando el mando está en 0 dB, y la marca más baja se vuelve larga y roja cuando el fader está abajo del todo. No se escribe nada. |
| Codificador: pulsarlo recorre las salidas de monitorización y los canales virtuales, mantenerlo pulsado silencia el canal virtual seleccionado | console | 1.0.5 / 1.0.6 | no | Acción solo de hardware. |
| Submezcla propia por salida: nivel por canal, enlace con la mezcla principal con desfase, mute | both | 1.0.8 | yes (sim) | El nivel, el enlace con la mezcla principal y el silencio se ajustan en la matriz de la página Mixes. |
| Mix-minus por salida (activado por defecto para USB Chat, USB 2 y CallMe) | both | 1.0.0 | yes (sim) | Cada salida puede dejar fuera su propia fuente. |
| Opción Main Mix por salida (por defecto para los auriculares desde la 1.1.2) | both | 1.1.2 | yes (sim) | |
| Enrutamiento propio para USB 1 Main, USB 1 Chat, USB 2 y Bluetooth | both | 1.0.5 | yes (sim) | |
| Ducking (control de profundidad, también se aplica a los canales de sonido) | console | 1.3.2 / 1.3.3 | yes (sim) | La profundidad del ducker se puede ajustar en la página Mixes. |
| Mute de emergencia | console | - | partial | Solo lectura. |

## 4. Salidas y monitorización

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Cuatro salidas de auriculares (Pro II), dos (Duo), con mandos de nivel de hardware independientes | console | 1.0.0 | partial | Se leen los niveles. |
| Tipo de auriculares: sensibilidad alta o baja | both | 1.0.0 | yes (sim) | Optimiza la estructura de ganancia. |
| Modo de mezcla de los auriculares (Main Mix por defecto; personalizado) | both | 1.1.2 | yes (sim) | |
| Salida de monitor (altavoces) estéreo balanceada con nivel por codificador | console | 1.0.0 | partial | El nivel sigue al encoder de la consola; se pueden ajustar el silencio, el silencio automático y el nivel fijo. |
| Mute automático del monitor cuando hay un fader de micrófono subido | both | 1.0.0 | yes (sim) | Desde la 1.0.4, el mute automático solo lo activan los faders de micrófono. |
| Mute automático de la salida Bluetooth | both | 1.0.4 | yes (sim) | |
| Nivel fijo (de línea) de la salida de monitor | both | 1.0.0 | yes (sim) | |
| Control del nivel de salida del monitor y del Bluetooth en la pantalla de reproducción de grabaciones | console | 1.0.5 | no | |
| Master Compellor (compresor en las salidas de la mezcla principal) | both | 1.0.0 | yes (sim) | Se aplica a los archivos de grabación de la mezcla principal desde la 1.3.2. |
| Retardo de salida, de 0 a 2 s, en pasos de 1 ms (botones de 100 ms) | both | 1.0.0 | partial | El retardo de la mezcla principal va de milisegundo en milisegundo o con teclas de 100 ms, de 0 a 2 s. La consola guarda un único retardo (`masterDelayOn`, `masterDelaySeconds`) y no se conoce ninguna propiedad de otra salida, así que no hay un retardo por salida que ofrecer. |
| Conmutador de USB 1 Main estéreo o multipista | both | 1.0.5 | yes (sim) | La consola se desconecta un momento cuando esto cambia; OpenStentor pregunta antes. |
| Modo ampliado (dispositivo virtual) de la entrada USB 1 | both | 1.3.4 | partial | Función del controlador para Windows y macOS. En Linux, el interruptor «Ofrecer cada canal a otros programas» (página PC, al pie de Canales virtuales) crea un micrófono virtual para la mezcla principal y para cada fader que lleva una fuente, con el nombre que tiene en la aplicación, y una tecla que copia el nombre. Escrito, aún sin probar; ver [platforms.md](platforms.md#channels-offered-to-other-software). |
| Modo de escucha (pre o post fader) | both | 1.0.0 | yes (sim) | |

## 5. Pads SMART (todos los tipos)

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| 8 pads por banco, 8 bancos (64 acciones) en la Pro II; 6 pads, 48 acciones en la Duo | both | 1.0.0 | yes | Cambio de banco y lista de pads. |
| Nombres y colores de los pads | both | 1.0.0 | yes (sim) | |
| Vaciar un pad, cambiar el tipo de pad | both | 1.0.0 | yes (sim) | |
| Las opciones del pad se borran al cambiar de banco (comportamiento) | console | 1.0.5 | n/a | |
| Pad de sonido: asignar un archivo WAV o MP3 | both | 1.0.0 | yes | Mediante el modo de transferencia; convierte a WAV estéreo de 48 kHz y 24 bits con ffmpeg. |
| Pad de sonido: exportar el audio al ordenador | app | 1.0.0 | yes (sim) | Se guarda entero o recortado en sus límites. |
| Reproducción del pad de sonido: Toggle / One Shot / Hold | both | 1.0.0 | yes (sim) | |
| Pad de sonido: Loop (no en One Shot) | both | 1.0.0 | yes (sim) | |
| Pad de sonido: Replay o Continue (en Toggle) | both | 1.0.2 | yes (sim) | |
| Pad de sonido: recortar el inicio y el final, fundido de entrada y de salida, barra de desplazamiento | both | 1.0.0 | yes (sim) | Página propia. |
| Pad de sonido: trim (ganancia) por pad | both | 1.3.2 | yes (sim) | El trim se conserva tras los reinicios desde la 1.4.4. |
| Pad de sonido: grabar directamente en un pad desde el mezclador | console | 1.0.0 | yes | El ordenador graba, desde el Main mix, un canal o el propio sonido del ordenador, y luego lo pone en el pad. Primero en Linux. |
| Pad de sonido: enrutamiento del canal de retorno, incluido CallMe | both | 1.6.4 | no | |
| Pad de efectos: elegir un canal de micrófono (uno por pad desde la 1.1.1) | both | 1.1.1 | yes (sim) | Se pueden elegir cuatro micrófonos y dos canales inalámbricos. |
| Pad de efectos: Latching o momentáneo | both | 1.0.0 | yes (sim) | |
| Pad de efectos: reverberación (corte grave, corte agudo, tamaño o tipo) | both | 1.0.0 | partial | Se pueden ajustar la cantidad, el low cut y el high cut. El tamaño se elige entre los cinco de la consola, llamados del 1 al 5 porque no se conocen los nombres; está detrás de En pruebas. |
| Pad de efectos: eco (nivel, corte grave, corte agudo, retardo de hasta 1 s, decaimiento) | both | 1.0.0 | yes (sim) | |
| Pad de efectos: megáfono (intensidad) | both | 1.0.0 | yes (sim) | |
| Pad de efectos: robot (tres tipos de voz, nivel), disfraz de voz, cambio de tono (grueso y fino, más o menos 12 semitonos) | both | 1.0.0 (more control 1.0.9) | partial | Se pueden ajustar el robot, el disfraz de voz y el cambio de tono. Los tres tipos de robot se eligen detrás de En pruebas, llamados del 1 al 3 porque no se conocen los nombres. El nivel del robot se muestra y el editor del pad nunca lo cambia, porque su significado solo se supone; copiar, mover o intercambiar un pad, un pad de efectos nuevo, una importación de tablero y una restauración arrastran su valor, y una importación de tablero rechaza un valor fuera del rango de su propiedad. |
| Pad de mezclador: Censor (pitido por defecto o sonido grabado propio, latching o momentáneo, ajuste de nivel desde la 1.6.9) | both | 1.0.0 | partial | Se pueden ajustar el nivel y el modo del pitido; el sonido propio se elige en la consola. |
| Pad de mezclador: Trash Talk (corta la señal hacia los canales mix-minus USB y Bluetooth) | both | 1.0.0 | yes (sim) | |
| Pad de mezclador: Fade In/Out (tiempos de fundido, opción Exclude Host) | both | 1.0.0 | yes (sim) | |
| Pad de mezclador: Back Channel (elegir las fuentes que participan) | both | 1.0.0 | yes (sim) | Se pueden marcar las fuentes que te oyen mientras se mantiene pulsado el pad. |
| Pad de mezclador: Ducking | both | 1.0.0 | yes (sim) | |
| Pad de disparo: mensaje MIDI (CC o Note, número, canal, valor, on / off / ambos) | both | 1.0.0 | yes (sim) | La asignación MIDI empieza en el canal 1 desde la 1.0.8. |
| Pad de disparo: reproducir un sonido en el PC | none | - | partial | El editor de un pad de disparo tiene «En este PC»: un sonido de la biblioteca, la salida (la habitual o un canal de la consola, Linux), el volumen (Linux y macOS), toggle, one shot o hold, y detener todo. No es una función oficial. Todavía no se ha oído en una consola real. |
| Pad de disparo: atajo de teclado | none | - | partial | El atajo se registra pulsándolo. Lo pulsa el portal RemoteDesktop del escritorio (GNOME, KDE), que pregunta una sola vez, o el propio sistema en Windows, macOS (permiso de accesibilidad) y escritorios X11 sin portal; Wayland sin el portal no puede pulsarlo, y la página lo dice. Escrito, aún sin probar en Windows y macOS. No es una función oficial. |
| Pad de disparo: ejecutar un comando o una acción de OpenStentor | none | - | yes (sim) | Se ajusta desde el pad; la asignación es la de Ajustes, Asignaciones MIDI. Solo funciona mientras OpenStentor está en marcha. |
| Pad Quick Dial (CallMe, con indicación del estado de la llamada desde la 1.7.0) | both | 1.6.5 | partial | Se pueden ajustar la entrada de la agenda y la ranura de llamada. |
| Pad de vídeo (Input 1-4, Scene A-E, Media A-E, Overlay A-E, Auto, Cut, FTB) en modo Sync | console | 1.7.3 | yes (sim) | Se pueden elegir la acción y su entrada o su letra. |
| Progreso de la reproducción del pad en pantalla | console | - | yes (sim) | Una barra recorre el pie del pad mientras suena su sonido, en la página Pads y en la página Consola, a partir de `padProgress`. No se escribe nada. No se sabe si una consola real envía este valor mientras suena un sonido: el libro de pruebas (E07-116) lo comprueba. |
| Copiar, mover, importar y exportar un banco entero | none | - | yes (sim) | La importación sigue desactivada hasta que la actives en Settings. |

## 6. Grabación y almacenamiento

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Grabar en microSD (SDHC/SDXC) y en una unidad USB-C, a la vez | console | 1.0.0 | partial | Se leen los volúmenes, el espacio libre y el destino. |
| Estado de la tarjeta y expulsión segura de la tarjeta SD | app | - | partial | Una línea de estado (espacio libre, sistema de archivos, errores que el ordenador puede leer sin escribir) y «Expulsar la tarjeta» cuando la consola la presta. Escrito, sin probar en una consola real. |
| Formatear o borrar una tarjeta o una unidad | console, app | 1.0.0 | no | Se deja fuera a propósito hasta que se entienda cada escritura. |
| Iniciar, detener y pausar con el botón REC; dos modos del botón (pausa con una pulsación corta, o detención con una pulsación corta) | console | 1.0.0 | yes (sim) | Iniciar, pausar, reanudar y detener desde las páginas Console y Recordings. |
| Duración mínima de grabación: 3 s | console | - | n/a | |
| Poner un marcador mientras se graba (tocar el temporizador; la pausa también pone uno desde la 1.0.2, y en las grabaciones hechas durante una pausa desde la 1.6.3) | console | 1.0.2 | yes (sim) | Se pueden poner marcadores durante la grabación. |
| Multipista en microSD / USB: desactivado, pre-fader o post-fader | both | 1.0.0 | yes (sim) | |
| Saltarse el procesamiento en los archivos multipista | console | 1.0.0 | yes (sim) | El archivo de la mezcla principal sigue procesado. |
| El contenido multipista sigue la disposición de los canales del mezclador (incluidos CallMe y los inalámbricos) | console | 1.7.3 | no | Los canales CallMe no están en el multipista USB. |
| Lista de grabaciones y reproducción en el aparato, saltos de 15 s y de 30 s, saltos entre marcadores | console | 1.0.0 | partial | En la consola: la lista, la reproducción y la parada. En las copias: reproducir desde cualquier punto, saltos de 15 y 30 segundos, de 1x a 2x, marcadores. |
| Recorte y fundidos no destructivos en el aparato | console | 1.0.0 | partial | Se hace en las copias del ordenador, que nunca se modifican: los cortes se aplican a la exportación. |
| Borrar grabaciones (en la consola o desde la aplicación) | both | 1.0.0 | yes | Una copia en el ordenador va a la papelera. Borrar en la consola pregunta antes, nombrando las grabaciones y diciendo que no se puede deshacer (confirmado en una consola, 18 dic. 2026). |
| Descargar las grabaciones de la tarjeta SD | app | 1.0.0 | yes (sim) | Cada archivo se comprueba después de copiarse. |
| Exportar con ajustes preestablecidos de plataformas o con formato, frecuencia de muestreo, tasa de bits y sonoridad propios; recorte; exportación por lotes | app | - | partial | WAV, FLAC, MP3, AAC u Opus, al volumen que piden los podcasts o los sitios de vídeo, con cortes, portada y capítulos; en el modo avanzado la frecuencia de muestreo puede ser 44,1 o 48 kHz (la grabada, por defecto; Opus es siempre de 48 kHz y MP3 nunca por encima de 48 kHz). |
| Multipista USB hacia un DAW: 16 canales | both | 1.0.0 | partial | En Linux, PipeWire muestra el aparato como una sola entrada de 20 canales (16 en la disposición antigua) cuyos puertos se llaman `AUX0` y así sucesivamente; en una DAW se lee entonces «Line 3». OpenStentor puede ofrecer cada canal como un micrófono propio, con su nombre (ver el modo ampliado más arriba). Escrito, aún sin probar. |
| El botón REC envía MIDI CC 17 (canal 1) para iniciar un DAW | console | 1.0.0 | no | |
| Subir grabaciones a RØDECaster Studio | both | 1.8.0 beta | out of scope | Servicio en la nube de RØDE; fuera del alcance. |

## 7. Shows (instantáneas de la configuración)

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Exportar toda la configuración como un show a una microSD o a una unidad USB | console | 1.0.0 | yes | OpenStentor la guarda en el ordenador, eliminando las credenciales. |
| Importar un show | console | 1.0.0 | partial | OpenStentor restaura los shows que guardó él mismo; la restauración sigue desactivada hasta que la actives. |
| Show nuevo con el asistente de configuración; conserva el mute y el solo (1.0.2) | console | 1.0.0 | n/a | Se hace en la consola: OpenStentor nunca crea, borra ni restablece un show allí. La guía de configuración lo dice y ofrece guardar la consola tal como está ahora. |
| Asistente de configuración (idioma, hora, firmware, auriculares, disposición del mezclador) | console | 1.0.0 | partial | Una guía de configuración de OpenStentor, en seis pasos que se pueden omitir: idioma y tema de la aplicación, la consola con su modelo y su firmware, los micrófonos con los 48 V y el asistente de ganancia, los modelos de auriculares, la disposición de los faders, y luego lo que se ha ajustado con la propuesta de guardar un show. Se abre sola una vez, en el primer arranque con una consola que este PC no ha visto, y desde Ajustes y desde Acerca de. Solo escribe mediante los controles de las otras páginas, con sus preguntas y su Deshacer. El idioma y la hora de la consola no los ajusta. Aún no vista en una consola real. |
| Compatibilidad con los shows exportados desde un firmware más antiguo | console | 1.0.7, 1.6.4 | n/a | Hay que tenerlo en cuenta al restaurar shows antiguos. |
| Comparar, renombrar y duplicar shows | none | - | yes (sim) | Se hace con los shows guardados en este PC. |

## 8. Soundboard y transferencia de archivos

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Modo de transferencia (la consola expone el almacenamiento; el audio se pausa) | app | 1.0.1 | yes | Siempre se saca del modo de transferencia después de usarlo. |
| Arrastrar y soltar archivos de sonido en los pads | app | 1.0.0 | yes (sim) | Cuadro de diálogo de archivos (zenity o kdialog) o campo de ruta. |
| Solo se aceptan WAV y MP3; los archivos dañados se eliminan | both | 1.0.1 | yes (sim) | OpenStentor convierte al formato WAV nativo de la consola. |
| 4 GB de almacenamiento interno para los sonidos de los pads | both | 1.0.0 | partial | Se comprueba el espacio antes de enviar; los archivos sin usar se pueden listar y eliminar. |
| Soundboard en el PC activado con los pads | none | - | yes (sim) | La página Pads tiene un segundo lado, «En este PC»: botones en páginas a las que pones nombre, cada uno con un nombre, un color, un sonido de la biblioteca, un volumen y Alternar, Un disparo o Mantener. Un botón suena con un clic, con un pad disparador MIDI de la consola, con un atajo de teclado global, con la línea de comandos (`openstentor sound play NAME`) o con la API local. Los sonidos suenan en el PC, por la salida habitual o por un canal de la consola, y no se escribe nada en la consola. Un botón se puede copiar en un pad, y un pad cuyo sonido está en la biblioteca puede convertirse en botón. |

## 9. Bluetooth, red y llamadas

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Emparejamiento Bluetooth (Settings, System, Bluetooth) con voz de banda ancha; un dispositivo a la vez | console | 1.0.0 | partial | Estado leído: conectado o no, cuántos dispositivos están emparejados, visible o no, con lo que hay que hacer cuando no hay nada conectado. La dirección del teléfono no se muestra nunca y el emparejamiento se hace en la consola. |
| Compatibilidad con auriculares Bluetooth como dispositivo de salida, mute automático, tratamiento del ruido ambiente | console | 1.0.2 / 1.0.4 / 1.0.6 | no | |
| Wi-Fi (2,4 y 5 GHz) y Ethernet, con conexiones simultáneas | console | 1.6.3 | partial | Ajustes, Red y Bluetooth, dice qué está conectado (Ethernet, Wi-Fi), con lo que hay que hacer cuando no hay nada, y una contraseña de Wi-Fi rechazada se nombra. Los nombres y las direcciones quedan ocultos hasta que los pides; las contraseñas nunca se leen, se muestran ni se registran. La consola no envía la intensidad de la señal. WEP compatible desde la 1.0.4; redes WPA3 no listadas (1.6.6). |
| Fecha y hora, sincronización NTP, zona horaria, mostrar en la pantalla de inicio | console | 1.0.7 | partial | Se muestran la zona horaria, el horario de verano, el formato de hora y el reloj de la pantalla de inicio. La fecha, la hora y el ajuste NTP no están en el estado de la consola, así que la aplicación lo dice en vez de mostrar un valor. El formato de hora y el reloj de la pantalla de inicio solo se escriben detrás de Ajustes, En pruebas. La zona horaria se lee, nunca se escribe: solo se nombra una zona y una escritura no mueve el reloj. |
| Idioma (10 idiomas de interfaz) | both | 1.0.0 | yes (sim) | Define el idioma de la pantalla de la consola. |
| RØDE CallMe: llamadas de RØDECaster a RØDECaster mediante un código | console | 1.6.3 (final 1.6.5) | partial | No reproducido: requiere registrar el aparato en el portal de RØDE. La alternativa es la pestaña Invitados de la página Emisión, que envía cualquier aplicación de llamadas (Discord, Zoom, Jitsi, un móvil por Bluetooth) al canal Chat y le hace escuchar USB 1 chat, una mezcla menos. Escrito, aún sin probar. Ver [guests.md](guests.md). |
| Invitados de CallMe desde un navegador web (URL y código QR) | console | 1.6.3 | partial | La alternativa es «Invitar a un invitado»: una sala de VDO.Ninja con un nombre al azar, un enlace que copiar para el invitado y el enlace del anfitrión abierto en el navegador; luego el navegador del anfitrión se envía a Chat y USB 1 chat. También `openstentor guest invite`. Sin código QR. Escrito, aún sin probar. Ver [guests.md](guests.md). |
| Interruptor de anfitrión de CallMe, aceptar o rechazar, cola de hasta dos interlocutores | console | 1.6.3 | partial | El interruptor de alojamiento y el estado de cada ranura de llamada (libre, conectando, en llamada, llamada a punto de terminar) se muestran en palabras sencillas, nunca se cambian. El otro extremo de una llamada nunca se lee. |
| Ranuras Quick Dial de CallMe, confirmación al borrar (1.6.8) | console | 1.6.3 | no | |
| CallMe Pro: SIP (UDP, TCP, TLS, respuesta automática), códecs (Opus, G.722, G.711, PCM), búfer de jitter, hasta tres canales | console | 1.6.3 | partial | Se muestra si hay una cuenta rellenada y si la consola está registrada; el nombre de la cuenta queda oculto hasta que lo pides y las contraseñas nunca se leen. No se cambia. Los pagos quedan fuera del alcance. |
| CallMe: salida de streaming Icecast («CALLME ICECAST») | console | 1.7.4 beta | partial | Escrito, aún sin probar. OpenStentor emite por sí mismo la mezcla principal de la consola a servidores Icecast, SHOUTcast y AzuraCast, desde este ordenador, en lugar de pasar por la nube de RØDE: véase [streaming.md](streaming.md). |
| Cifrado de extremo a extremo del audio de CallMe | console | 1.6.3 | n/a | |
| Tailscale u otro uso de una red privada | none | - | n/a | No es una función oficial. |

## 10. MIDI

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Activar en los ajustes del sistema el dispositivo MIDI USB («RØDECaster Pro MIDI» en USB 1) | both | 1.0.0 | yes (sim) | |
| Mensajes de pad por defecto: CC en el canal 1, numerados por posición | console | 1.0.0 | partial | Los pads de disparo se pueden editar. |
| Mensajes de control que recibe la consola: REC (CC 17), banco de pads (CC 0), botón del canal (CC 20), escucha (CC 24), mute (CC 27), pad (CC 35), color del pad (CC 37) | console | - | no | Proceden de los artículos de ayuda de RØDE; compruébalos antes de fiarte de ellos. |
| Correcciones de mensajes duplicados y de Note On/Off | console | 1.0.6, 1.0.8 | n/a | |
| Plantillas de asignación MIDI para DAW y Stream Deck | none | - | no | RØDE solo publica artículos prácticos. |

## 11. RØDECaster Sync y Video

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Modo Sync: un solo cable USB-C a una RØDECaster Video CORE; mezclador compartido de nueve canales | console | 1.7.3 | partial | El estado de Sync y los canales de vídeo se muestran; Sync se activa en la consola. |
| Compatibilidad ampliada con RØDECaster Video y Video S (necesita su firmware 1.4) | console | 1.7.6 | no | |
| Corrección del mute automático con inalámbricos y Sync | console | 1.7.7 | n/a | |
| Pads de vídeo (mira la sección 5), REC inicia la grabación de vídeo | console | 1.7.3 | partial | Los pads de vídeo se pueden ajustar, consulta la sección 5. |
| Scene Builder, ISO, switch-to y elementos de audio de escena | app | app 2.0.65 | out of scope | Fuera del alcance: es un producto de vídeo. |
| Controlar dos RØDECaster desde una sola aplicación | app | 1.3.4 | yes (sim) | Se pueden conectar varias consolas a la vez. |

## 12. Streamer X

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Faders de mezcla de stream y de mezcla de monitor por canal | app | - | partial | Los presets de la mezcla del stream se muestran y se pueden elegir. |
| Perfiles: Streaming, Presentation, Video Call, Gaming, Custom (guardados en la aplicación) | app | app 2.0.62 | partial | El preajuste de la mezcla del stream se puede elegir. Tus propios perfiles de una mezcla se guardan en este PC: lo que reproduce una salida se guarda con un nombre y se recupera en cualquier salida, tras una pregunta que dice qué cambiaría; los perfiles de fábrica no se reproducen. |
| Procesamiento APHEX por canal, alimentación phantom, modo de instrumento, emparejamiento inalámbrico | app | - | partial | El procesamiento, la alimentación fantasma y los modos de entrada se ajustan desde la página Canales (véanse las secciones 1 y 2). El emparejamiento de un transmisor inalámbrico se hace en la consola (véase la sección 1). |
| Modo de presentación para los pads | app | - | partial | Escrito, todavía no probado: la tecla «Presentación» de la página Pads (o Ctrl+Mayús+P) muestra solos los pads del banco, tan grandes como permita la ventana, para una pantalla táctil o una segunda pantalla; Esc o «Salir» vuelve, con una tecla de pantalla completa. |
| Firmware de la Streamer X | app | - | out of scope | Usa la RØDECaster App oficial. |

## 13. Auriculares y pantalla de monitorización (solo en la consola)

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Icono del show en la pantalla de inicio, acceso a las grabaciones, icono de almacenamiento | console | 1.0.0 | n/a | |
| Anillo de LED que indica el volumen de los auriculares de la Duo | console | 1.3.3 | n/a | |
| Niveles de los auriculares de la RØDECaster Duo registrados al arrancar | console | 1.5.0 | n/a | |
| Previsualización de los pads de sonido del banco 2 en adelante (Duo) | console | 1.5.0 | n/a | |

## 14. Ajustes del sistema

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Brillo de la pantalla | both | 1.4.4 persistent | yes (sim) | |
| Brillo de los LED de los botones | both | - | yes (sim) | |
| Temporizador de atenuación | console | - | yes (sim) | Se elige entre una lista fija de tiempos. |
| Tema | console | - | partial | El número del tema se muestra en el modo avanzado. No se sabe qué aspecto tiene cada número, así que no se cambia. |
| Estilo de medición (Default o Broadcast) | both | 1.0.0 | yes (sim) | |
| Comportamiento del botón REC | console | 1.0.0 | yes (sim) | |
| Información del dispositivo (número de serie, firmware, almacenamiento) | both | 1.0.0 | partial | Se muestran el firmware, el almacenamiento y los detalles de la compilación; el número de serie está oculto. |
| Restablecimiento de fábrica («Erase and Reset Device») | both | 1.0.0 | out of scope | La versión de la aplicación reinstala el firmware (también sirve para salir de la beta). Fuera del alcance de OpenStentor: escribe mucho y es destructivo. |
| Alimentación: USB-C PD de 30 W (15 V, 2 A); aviso de poca potencia | console | 1.0.0 | n/a | |
| Apagado con doble pulsación del botón de encendido | console | 1.0.6 | n/a | |
| Frecuencia de muestreo del audio, búfer, latencia, número de canales USB | none | - | yes (sim) | Diagnóstico de solo lectura. |
| Nombre de la consola | both | - | partial | La consola solo envía su modelo («RODECaster Pro II»), no un nombre que alguien le haya dado; por eso Ajustes lo muestra como el modelo. |

## 15. Firmware

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Actualización del firmware desde la consola (Wi-Fi o Ethernet) | console | 1.0.0 | out of scope | Usa la consola o la RØDECaster App oficial. |
| Actualización del firmware con la aplicación de escritorio por USB | app | 1.0.0 | out of scope | OpenStentor remite a la herramienta oficial. |
| Canal beta (pulsar unas doce veces el cuadro de información de Device Information) | console | - | out of scope | |
| Volver a la versión estable con un restablecimiento de fábrica en la aplicación | app | - | out of scope | |
| Comprobación de la versión instalada frente a la última publicada, con un enlace | none | - | partial | OpenStentor muestra el estado del firmware y abre la URL del actualizador. |
| Se pueden desactivar las actualizaciones opcionales del firmware (RØDE Central) | app | app 2.0.110 | out of scope | |

## 16. Atajos y automatización

| Función | Dónde, oficialmente | Desde FW | OpenStentor hoy | Notas |
|---|---|---|---|---|
| Control de Stream Deck mediante MIDI | none (help article) | - | partial | Un Stream Deck puede ejecutar comandos de OpenStentor; no pasa por MIDI. |
| Plugin de Stream Deck para la consola (el plugin de RØDE) | app | - | partial | El módulo Bitfocus Companion de OpenStentor maneja los silencios, los faders virtuales, los pads, los bancos y el grabador con respuesta en directo y barras de nivel. No se cubre todo lo que la API no expone (OBS, emisión, shows). El plugin de RØDE no se ha examinado y no se ha probado nada en una consola real. |
| Atajos de teclado y scripts activados con los pads | none | - | partial | Los pads lanzan comandos, sonidos y atajos mediante asignaciones MIDI, ajustadas desde la página Pads o desde Ajustes. Los atajos globales funcionan donde el escritorio los ofrece (GNOME 48 y posteriores, KDE). |
| Línea de comandos: `save-show`, `info` | none | - | yes (sim) | No es una función oficial. |
| Bandeja del sistema, inicio al abrir sesión, avisos de desconexión | none | - | yes (sim) | Cada notificación tiene su interruptor. GNOME no muestra ningún icono en el área de notificación sin su extensión. |
| OBS Studio: escenas cambiadas desde un banco de pads, modo estudio con un pad Take, corte o fundido, y un tally en los pads | none | - | partial | Desde la 0.7.0, mediante el servidor WebSocket integrado en OBS 28 y posteriores, así que no se instala nada en OBS. OBS, Escenas y pads: cada pad de un banco recibe una escena, un pad Take pasa la vista previa al aire, la transición es un corte o un fundido, y el pad de la escena en el aire se ilumina en la página y, si lo pides, en la consola. Escrito; todavía no probado con OBS y una consola real. |
| OBS Studio: mostrar u ocultar una fuente, silenciar una entrada, búfer de repetición, captura de pantalla, cámara virtual, grabación y emisión desde un pad; un fader virtual que regula el volumen de una entrada | none | - | partial | Cada una es una acción de pad bajo «Controlar OBS» en el editor de un pad. En modo avanzado un fader virtual se puede vincular a una entrada de OBS, y un fader físico nunca se mueve. Escrito; todavía no probado con OBS y una consola real. |
| Control remoto desde un teléfono o una tableta: faders, silencios, pads, grabadora | none | - | partial | Una página que sirve OpenStentor en la misma red, para Android y iOS sin instalar nada. Está desactivada hasta que la actives, un código de 6 cifras vincula cada dispositivo y el tráfico es HTTP simple, así que usa una red de confianza. Ajustes, Control remoto lista los dispositivos vinculados y los olvida. Escrito; todavía no probado con una consola real. |
| Deshacer y rehacer los ajustes de la consola cambiados desde OpenStentor | none | - | partial | Los Ajustes tienen las teclas Deshacer y Rehacer junto al campo de búsqueda, con Ctrl+Z, Ctrl+Mayús+Z y Ctrl+Y. Arrastrar un deslizador es un solo paso. El historial termina con la consola, y los ajustes del propio OpenStentor no forman parte de él. Escrito; todavía no probado con una consola real. |
| Compartir la mezcla en la red local: un flujo HTTP (navegador, VLC, OBS), un flujo RTP de baja latencia anunciado por SAP, el intercomunicador VBAN en los dos sentidos | none | - | partial | No está en las herramientas oficiales. Desactivado hasta que lo actives, solo red local, no se escribe nada en la consola. Emisión, Red local. Escrito sin consola y sin compilar: véase [local-network.md](local-network.md) para lo que no está verificado. |
| Salidas de sonido en red: un servidor RTSP (VLC, ffplay, Media Source de OBS; UDP y TCP, contraseña y lista de direcciones) y sonido NDI mediante GStreamer cuando su complemento NDI y el runtime de NDI están instalados | none | - | partial | No está en las herramientas oficiales. Avanzado, desactivado de forma predeterminada. La biblioteca de NDI nunca se incluye, y NDI® es una marca registrada de Vizrt NDI AB. Escrito sin consola y sin compilador: véase [local-network.md](local-network.md). |
| Mezclas hechas en este ordenador con los canales de la consola, para enviar a cada salida lo que necesita y dejar canales fuera | none | - | partial | Nada se escribe en la consola: las mezclas solo existen en este ordenador. Cada canal tiene un interruptor y un nivel, y en modo avanzado un mute y un panorama; la mezcla es mono o estéreo, con un limitador a -1 dBFS. Las salidas de red, el intercomunicador y la emisión de radio pueden enviarla, y en Linux se puede ofrecer a otros programas. Escrito sin consola y sin compilador: ver [local-network.md](local-network.md). |
| Canales virtuales: un micrófono hecho de varios canales de la consola, con corte de graves, reducción de ruido y otros efectos, para Discord, OBS o una llamada | none | - | partial | Una pestaña de la página PC, entre Reproducción y Micrófonos; también es una mezcla de Emisión, Mezclas, así que la radio y las salidas de red pueden enviarla. Ocho efectos en el orden que elijas y una reducción de ruido (RNNoise) igual en todos los sistemas, que añade 20 ms. En Linux es un micrófono propio; en Windows y macOS se reproduce en un cable virtual que instalas tú. No se escribe nada en la consola. Escrito, efectos probados con sonidos fabricados, sin probar en una llamada real, en Windows ni en macOS: véase [virtual-channels.md](virtual-channels.md). |
| macOS y Windows | app | - | partial | Ambos se instalan y se abren en máquinas de prueba; ninguno se ha usado todavía con una consola. |

## No se reproduce a propósito

RØDECaster Studio (subida a la nube, inicio de sesión de la cuenta), la gestión de las suscripciones y los pagos de CallMe, el registro de la cuenta de RØDE
y la parte de vídeo de RØDECaster Video quedan fuera del alcance: dependen de los servicios en línea de RØDE o de otro producto.
