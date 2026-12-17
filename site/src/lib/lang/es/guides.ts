import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guías',
	guidesIntro: `Páginas breves que responden cada una a una pregunta sobre la ${COMPATIBLE} y tu PC. Sirven tanto si instalas ${NAME} como si no.`,
	home: 'Inicio',
	onThisPage: 'En esta página',
	questions: 'Preguntas',
	related: 'Sigue leyendo',
	checkedOn: 'Última comprobación: {date}.',
	independence: `${NAME} es un proyecto independiente. No está afiliado a RØDE Microphones, ni aprobado ni respaldado por dicha empresa. RØDE y RØDECaster son marcas de su titular, citadas aquí solo para indicar con qué aparato funciona el software.`,
	more: 'Todo lo demás',
	moreText: 'La instalación y la automatización están en las páginas de ayuda. Cada función y su estado, en la lista de funciones.',
	status: `${NAME} está en desarrollo. Sus funciones se están comprobando en una ${COMPATIBLE} real: cada página dice en qué punto está.`,
	back: 'Todas las guías'
};

const CREDIT = `Página escrita por Baptiste Gosselin y comprobada el 16 de diciembre de 2026 en una ${COMPATIBLE} con firmware 1.7.7. El grafo de PipeWire usado aquí se guardó con PipeWire 1.6.12. No se anotaron la distribución ni el kernel de ese PC, así que esta página no los indica.`;

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-en-linux',
		title: `Usar la ${COMPATIBLE} en Linux`,
		seoTitle: `Usar la ${COMPATIBLE} en Linux`,
		description: `¿Funciona la RODECaster Pro 2 en Linux? Qué puedes hacer sin controlador, qué canales da cada modo USB en PipeWire y cómo evitar que la consola se bloquee.`,
		summary: 'Qué funciona sin ningún software, los modos USB, el multipista en PipeWire, por qué se bloquea la consola y cómo remediarlo.',
		lead: `Respuesta corta: el sonido y la tarjeta funcionan; la aplicación de RØDE no existe para Linux. La consola aparece como una tarjeta de sonido USB corriente y su tarjeta microSD es un disco exFAT corriente. La aplicación RØDECaster está hecha para Windows y macOS, y RØDE dice que no da soporte oficial a Linux. Esta página explica qué puedes hacer hoy y a qué prestar atención. Se escribió a partir de una consola con firmware 1.7.7 y PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'at-a-glance',
				title: 'De un vistazo',
				blocks: [
					{
						table: {
							head: ['Qué quieres hacer', 'En Linux'],
							rows: [
								['Enviar sonido a la consola y grabar desde ella por USB', 'Funciona sin controlador'],
								['Grabar cada fader en una pista separada (multipista)', 'Funciona: [mira los canales](#multitrack) y [grábalos en OBS](guide:obs)'],
								['Faders, mezclas, efectos, pads y grabación en la tarjeta', 'Funcionan en la propia consola, con o sin PC'],
								['Copiar las grabaciones al PC', 'Funciona: [tres maneras](guide:recordings)'],
								['Poner sonidos en los pads', 'La aplicación de RØDE lo hace en Windows y macOS. En Linux: [cómo](guide:pads)'],
								['Enviar cada aplicación a su propio fader', `Funciona con PipeWire: [cómo](guide:faders)`],
								['Cambiar ajustes desde el PC', `No hay aplicación de RØDE para Linux. ${NAME} cubre una parte: [la lista](features)`],
								['Evitar que la consola se bloquee', 'Necesita un ajuste del kernel: [mira más abajo](#freeze)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: 'Qué funciona sin ningún software',
				blocks: [
					{
						ul: [
							'**El sonido por USB.** Reproduce y graba con PipeWire, PulseAudio o ALSA como con cualquier interfaz USB. El centro de ayuda de RØDE dice que lo más probable es que Linux reconozca sus productos USB como dispositivos de audio USB genéricos, sin el software de RØDE ([RØDE: compatibilidad con Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)).',
							'**Todo lo que está en la consola.** Los faders, los mutes, las mezclas, los efectos, los pads SMART y la grabación en la tarjeta no dependen de un PC.',
							'**La tarjeta.** Saca la tarjeta microSD y léela en un lector, o pide a la consola que la comparta por USB: mira [cómo copiar las grabaciones](guide:recordings).'
						]
					}
				]
			},
			{
				id: 'missing',
				title: 'Qué falta',
				blocks: [
					{
						ul: [
							'**La aplicación RØDECaster.** Controla la consola por USB (ajustes, pads, shows, firmware) y existe solo para Windows y macOS. RØDE Central, la aplicación anterior, también es para Windows y macOS.',
							'**Los dispositivos virtuales.** En Windows y macOS, el controlador de RØDE añade Game, Music, A y B como salidas separadas. En Linux no hace falta ningún controlador: las salidas extra son simples canales USB. [Mira cómo usarlas](guide:faders).',
							`**Las actualizaciones del firmware.** Pasan por la aplicación de RØDE. ${NAME} no actualiza el firmware.`
						]
					},
					{ p: `${NAME} es una aplicación libre y de código abierto que llena una parte de ese hueco, primero en Linux. La [lista de funciones](features) dice, línea por línea, qué hace, qué hace solo en pruebas y qué deja a la consola.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'Los modos USB',
				blocks: [
					{ p: 'La consola cambia su identidad USB cuando cambias sus ajustes USB. El ID de fabricante es siempre `19f7`. Conecta el puerto USB 1 de la consola a tu PC y lee el ID:' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Ajuste de la consola', 'ID USB', 'En Linux'],
							rows: [
								['Multipista desactivado, entrada USB 1 estándar', '`19f7:0037`', 'Mezcla estéreo. Aún no lo hemos observado.'],
								['Multipista activado (pre o post fader), entrada USB 1 estándar', '`19f7:0092`', 'Grabación multipista. Aún no lo hemos observado.'],
								['Multipista desactivado, entrada USB 1 ampliada', '`19f7:0078`', 'Aún no lo hemos observado.'],
								['Multipista activado, entrada USB 1 ampliada', '`19f7:0094`', 'Observado en una consola real: [los canales](#multitrack).'],
								['Puerto USB 2', '`19f7:0026`', 'Una segunda tarjeta de sonido. No acepta órdenes.'],
								['Actualización del firmware', '`19f7:0030`', 'La consola se está actualizando: no la toques.']
							]
						}
					},
					{ p: 'El multipista se activa en los ajustes de la consola, en Outputs, Multitrack, USB (Salidas, Multipista, USB), según la guía de RØDE. Al cambiar de modo, la consola desaparece del bus USB y vuelve con otro ID: espera unos segundos.' }
				]
			},
			{
				id: 'multitrack',
				title: 'Multipista en PipeWire',
				blocks: [
					{ p: 'Con el multipista activado y la entrada USB 1 ampliada (`19f7:0094`), PipeWire muestra estos dispositivos para la consola, tal como los vimos en una Pro II con firmware 1.7.7:' },
					{
						table: {
							head: ['Dirección', 'Nombres', 'Cantidad'],
							rows: [
								['Reproducción (hacia la consola)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 salidas estéreo'],
								['Grabación (desde la consola)', 'Main, Fader del 1 al 6, Virtual Fader del 1 al 3', '10 entradas estéreo'],
								['Llamadas', '«Chat» para reproducir, «Microphone» para escuchar', 'Un par estéreo aparte']
							]
						}
					},
					{ p: 'Desde el firmware 1.7.3, las pistas numeradas siguen el orden de los faders de la consola y la mezcla principal se queda en el primer par. Abre `wpctl status`, `pavucontrol` o `qpwgraph` para verlas y elige cada una como entrada en OBS, Ardour, Reaper o Audacity.' },
					{ p: 'Si solo ves un dispositivo estéreo «Analog» o «Digital», puede que tu sistema aún no conozca la consola: actualízalo primero. Después abre la lista de perfiles de la tarjeta de sonido (la pestaña Configuración de `pavucontrol`) y prueba el perfil Pro Audio, que muestra cada canal como un puerto propio. Un usuario cuenta que funciona con esta consola.' }
				]
			},
			{
				id: 'freeze',
				title: 'La consola se bloquea: por qué y cómo evitarlo',
				blocks: [
					{ p: `En nuestras pruebas, reproducir sonido y leer la tarjeta nunca provocan el bloqueo. La causa son los programas que hablan con la interfaz de control de la consola, que es lo que hacen ${NAME} y cualquier herramienta que ajuste la consola desde el PC. Cuando un programa así abre una sesión, la consola informa de cada cambio (un fader movido, un mute pulsado) y espera a que el PC lo lea. Si ya nada lee, porque el programa se cerró o falló, la consola espera indefinidamente: los faders y los botones dejan de responder hasta que la reinicias.` },
					{ p: 'El remedio es que algo siga leyendo esa interfaz. Linux puede hacerlo por sí mismo con un parámetro del kernel, `HID_QUIRK_ALWAYS_POLL`. Para una Pro II, con los cuatro modos USB de la tabla anterior:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora y otras distribuciones con grubby: `sudo grubby --update-kernel=ALL --args="…"` con el parámetro de arriba.',
							'GRUB en las demás distribuciones: añádelo a `GRUB_CMDLINE_LINUX` en `/etc/default/grub` y ejecuta `update-grub` o `grub2-mkconfig`.',
							'systemd-boot: añádelo a `/etc/kernel/cmdline` y reinstala las entradas de arranque del kernel.'
						]
					},
					{ p: 'Reinicia el PC: el kernel lee el parámetro solo al arrancar. El kernel guarda cuatro entradas de este tipo en total, para todos los dispositivos juntos, y un segundo `usbhid.quirks` reemplaza al primero: combínalo con el tuyo si ya tienes uno. No copies una lista más larga.' },
					{ note: `Se está probando un segundo remedio: un pequeño servicio en segundo plano, lanzado por udev al conectar la consola, que lee lo que esta envía y lo descarta. No necesitará reinicio ni parámetro del kernel. Hasta que se publique, usa el parámetro. ${NAME} también se niega a abrir la consola cuando ninguna de las dos protecciones está activa, y su herramienta \`openstentor-protect\` muestra lo que va a hacer antes de cambiar nada.` },
					{ p: 'Si la consola se ha bloqueado, reiníciala. Los detalles están en la [página de ayuda sobre la protección contra el bloqueo](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Dónde encaja ${NAME}`,
				blocks: [
					{ p: `${NAME} lee la consola en tiempo real y la ajusta desde el PC: voces, faders, mezclas, pads, grabaciones y shows. Funciona primero en Linux; las versiones para Windows y macOS aún no se han probado con una consola. Es software MPL-2.0 y no cuesta nada. [Descárgalo](downloads) o lee [qué hace](features).` }
				]
			}
		],
		questions: [
			[`¿Hay una aplicación oficial de RØDE para la ${COMPATIBLE} en Linux?`, 'No. La aplicación RØDECaster está disponible para Windows y macOS, y RØDE dice que su software no tiene soporte oficial en Linux. La consola en sí se ve como un dispositivo de audio USB.'],
			['¿Funciona la RODECaster Pro 2 con PipeWire?', 'Sí, para el sonido. En una consola con firmware 1.7.7 en modo multipista con la entrada ampliada, PipeWire muestra seis salidas estéreo y diez entradas estéreo. Los otros modos aún no los hemos observado.'],
			['Mi RODECaster Pro 2 no aparece en Linux. ¿Qué compruebo?', 'Usa un cable de datos en el puerto USB 1, ejecuta `lsusb -d 19f7:` para saber si el sistema la ve y mira después `wpctl status`. Actualiza PipeWire y los perfiles de audio del sistema, y prueba el perfil Pro Audio de la tarjeta. El puerto USB 2 es una segunda tarjeta de sonido aparte. Las comprobaciones, una por una, están en la guía sobre [la consola que no aparece o no suena](guide:detect).'],
			['¿Por qué se bloquean o se congelan los faders de mi consola?', 'Un programa que hablaba con la interfaz de control de la consola dejó de leerla y la consola espera indefinidamente. Algo tiene que seguir leyéndola: de eso se encarga el parámetro del kernel de esta página. Para desbloquear la consola, reiníciala.'],
			['¿Puedo grabar cada fader en una pista separada en Linux?', 'Sí. Con el multipista activado, cada fader es un dispositivo de entrada propio en PipeWire, y OBS, Ardour, Reaper o Audacity pueden grabarlos por separado. Las entradas están en [la guía de OBS](guide:obs), que dice lo que no hemos probado.'],
			['Acabo de conectar la consola. ¿Por dónde empiezo?', 'Conéctala al puerto USB 1 y abre OpenStentor. En el primerísimo arranque, cuando una consola responde, la guía de configuración se abre sola, en seis pasos que puedes omitir uno a uno: idioma y tema, la consola y su firmware, los micrófonos, los auriculares, la disposición de los faders y lo que se ha ajustado. Se vuelve a abrir desde Ajustes y desde Acerca de. En la consola no se crea, borra ni restablece nada. Está escrito y todavía no se ha probado en una consola real.']
		]
	},

	pads: {
		slug: 'cargar-sonidos-pads-rodecaster',
		title: `Cargar sonidos en los pads de la ${COMPATIBLE}`,
		seoTitle: `Cargar sonidos en los pads de la ${COMPATIBLE}`,
		description: `Carga archivos WAV o MP3 en los pads de una RODECaster Pro 2 desde el PC: qué acepta la consola y cómo hacerlo en Linux, donde la aplicación de RØDE no funciona.`,
		summary: 'Qué aceptan los pads, las maneras de cargarlos y cómo hacerlo desde Linux.',
		lead: `Los pads de la ${COMPATIBLE} reproducen archivos WAV o MP3. La aplicación de RØDE los carga arrastrándolos en Windows y macOS. En Linux hace falta otra vía, y existe. La consola también graba directamente en un pad, sin PC.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Qué acepta la consola',
				blocks: [
					{
						ul: [
							'Solo archivos WAV o MP3. Lo dice la guía de RØDE y la consola elimina un archivo que no puede leer.',
							'Ocho pads por banco y ocho bancos: 64 sonidos, guardados en 4 GB de almacenamiento interno.',
							'Cargar un sonido en un pad reemplaza el que había.'
						]
					},
					{ p: `La consola reproduce WAV estéreo de 48 kHz y 24 bits. ${NAME} convierte por ti cualquier otro archivo a ese formato. Para hacerlo a mano con ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'Las maneras de cargar un pad',
				blocks: [
					{
						ul: [
							'**En la consola.** Graba cualquier fuente en un pad desde el mezclador. No hace falta un PC. Mira la [guía de RØDE sobre los pads SMART](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**Con la aplicación de RØDE,** en Windows o macOS: conecta el puerto USB 1 de la consola y arrastra un archivo al pad.',
							`**Con ${NAME},** en Linux: lo mismo, desde la página Pads.`
						]
					},
					{ p: 'En teoría cualquier gestor de archivos puede copiar a la consola, ya que en modo de transferencia esta ofrece el almacenamiento de los pads como un disco USB. En la práctica RØDE no publica cómo se organiza ese almacenamiento, así que no aconsejamos copiar a mano.' }
				]
			},
			{
				id: 'linux',
				title: `En Linux con ${NAME}`,
				blocks: [
					{
						ol: [
							'Conecta el puerto USB 1 de la consola a tu PC y abre la aplicación.',
							'Abre la página Pads y elige un pad, aunque esté vacío.',
							'Pulsa «Añadir un sonido» y elige tu archivo.'
						]
					},
					{ p: 'Del resto se encarga la aplicación. Pone la consola en modo de transferencia, espera a que su almacenamiento aparezca como una unidad USB (la monta con `udisksctl` si tu escritorio no lo hizo), copia el archivo en la carpeta del pad, desmonta la unidad y saca la consola del modo de transferencia.' },
					{ p: 'Necesita `ffmpeg` para la conversión, `udisks2` para montar la unidad y `zenity` o `kdialog` para la ventana de selección de archivos. Los paquetes RPM y deb los instalan. Si falta el programa de esa ventana, la página muestra un campo para escribir la ruta.' },
					{ note: 'Mientras la consola está en modo de transferencia, su propio audio y sus controles quedan en pausa: hazlo cuando no estés emitiendo. Después, la consola siempre sale del modo de transferencia, también tras un error, una cancelación o al cerrar la aplicación. Si alguna vez se queda ahí, desconecta el cable USB y vuelve a conectarlo.' },
					{ p: `En qué punto está: la función está escrita y la comprobación en una ${COMPATIBLE} real está en marcha. Mira la [lista de funciones](features) y los [resultados de las pruebas](tests).` }
				]
			}
		],
		questions: [
			['¿Qué archivos puedo poner en los pads?', 'WAV y MP3. Los demás formatos hay que convertirlos antes; la aplicación lo hace con ffmpeg.'],
			['¿Cuántos sonidos puede guardar la RODECaster Pro 2?', 'Sesenta y cuatro, uno por pad: ocho pads en cada uno de ocho bancos. El almacenamiento interno es de 4 GB.'],
			['¿Puedo cargar los pads sin la aplicación de RØDE?', 'Sí. Graba en el pad desde la consola, o usa una aplicación que gestione el modo de transferencia de la consola, como hace OpenStentor en Linux.'],
			['¿Por qué se corta el audio mientras cargo un pad?', 'En modo de transferencia la consola pausa su audio y sus controles: así es como pone su almacenamiento a disposición del PC. Todo vuelve en cuanto termina la transferencia.'],
			['¿Puede un pad reproducir un sonido que está en el PC?', 'Sí, con OpenStentor: el editor de un pad de disparo tiene «En este PC», que al pulsar el pad reproduce un sonido, pulsa un atajo o ejecuta un comando. OpenStentor tiene que estar en marcha. Está escrito y todavía no se ha probado en una consola real.'],
			['¿Cómo reproduzco un sonido que no está en la consola?', 'En OpenStentor, la página Pads tiene un segundo lado, «En este PC»: botones que reproducen cada uno un sonido de tu biblioteca, tantos como quieras. Un botón suena con un clic, con un pad disparador MIDI de la consola, con un atajo de teclado o con la línea de comandos, por la salida habitual o por un canal de la consola para que el sonido llegue al stream. No se escribe nada en la consola. Está escrito y todavía no se ha probado en una consola real.']
		]
	},

	recordings: {
		slug: 'copiar-grabaciones-rodecaster',
		title: `Copiar las grabaciones de la ${COMPATIBLE}`,
		seoTitle: `Copiar las grabaciones de la ${COMPATIBLE}`,
		description: 'Copia las grabaciones de una RODECaster Pro 2 a un PC con Linux: la tarjeta en un lector, el modo de transferencia USB de la consola, o OpenStentor con una copia verificada.',
		summary: 'La tarjeta en un lector, el modo de transferencia por USB y una copia verificada archivo por archivo.',
		lead: `Las grabaciones de la ${COMPATIBLE} están en su tarjeta microSD (o en una unidad USB), como archivos WAV de 24 bits y 48 kHz. Puedes leer la tarjeta en un lector, pedir a la consola que la comparta por USB, o usar ${NAME}, que además comprueba que cada copia esté completa.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'reader',
				title: 'La tarjeta en un lector',
				blocks: [
					{
						ol: [
							'Detén la grabación y apaga la consola, o expulsa la tarjeta desde el menú de la consola.',
							'Saca la tarjeta microSD y ponla en un lector de tarjetas.',
							'Ábrela en tu gestor de archivos y copia los archivos. Los kernels de Linux desde la versión 5.7 leen de forma nativa el formato exFAT de la tarjeta; los anteriores necesitan el paquete `exfatprogs` o `exfat-fuse`.',
							'Expulsa la tarjeta desde el gestor de archivos antes de sacarla.'
						]
					},
					{ p: 'Los archivos están en una carpeta llamada `RODECaster`, con una subcarpeta por grabación, cuyo nombre lleva un número y la fecha. Es lo que describe RØDE en su centro de ayuda ([transferir un pódcast a un PC](https://help.rode.com/hc/en-us/articles/10983661939471)). Con la grabación multipista activada, cada grabación contiene además las pistas de sus canales.' }
				]
			},
			{
				id: 'transfer',
				title: 'Modo de transferencia, por USB',
				blocks: [
					{ p: 'Conecta el puerto USB 1 de la consola a tu PC. Hay que pedirle a la consola que comparta su tarjeta: es el «modo de transferencia», que la aplicación de RØDE activa en Windows y macOS. La tarjeta aparece entonces en el PC como un disco USB aparte con la etiqueta `RodeCaster`, con el mismo formato exFAT y las mismas carpetas descritas arriba.' },
					{ p: 'Mientras la tarjeta está compartida, la consola se comporta como si la tarjeta no estuviera puesta y pausa su audio, así que no lo hagas durante un programa. Si desconectas el cable a medias, vuelve a conectarlo y empieza de nuevo.' }
				]
			},
			{
				id: 'app',
				title: `Con ${NAME}`,
				blocks: [
					{
						ol: [
							'Abre la página Grabaciones.',
							'Marca las grabaciones que quieras.',
							'Pulsa «Copiar a este PC» y elige la carpeta.'
						]
					},
					{
						ul: [
							'La aplicación pide a la consola el modo de transferencia, localiza la tarjeta de la consola y ningún otro disco, y al terminar la devuelve.',
							'Nunca escribe en la tarjeta ni borra nada de ella.',
							'El tamaño y el SHA-256 de cada archivo se comprueban después de copiarlo.',
							'Una copia interrumpida continúa donde se quedó, y una grabación ya copiada se muestra como tal.',
							'También puede reproducir una grabación copiada y exportar pistas en FLAC o MP3 con ffmpeg.'
						]
					},
					{ note: `En qué punto está: la función está escrita y la comprobación en una ${COMPATIBLE} real está en marcha. Si la consola se queda en modo de transferencia, desconecta el cable USB y vuelve a conectarlo.` }
				]
			}
		],
		questions: [
			['¿Dónde guarda sus grabaciones la RODECaster Pro 2?', 'En la tarjeta microSD o en una unidad USB-C, como archivos WAV de 24 bits y 48 kHz. La consola puede grabar en las dos a la vez.'],
			['¿Necesito la aplicación de RØDE para copiar las grabaciones?', 'No. Para sacar la tarjeta y leerla en un lector no hace falta nada. Para copiar por el cable USB, una aplicación tiene que pedir a la consola el modo de transferencia.'],
			['¿Puede Linux leer la tarjeta de la consola?', 'Sí. La tarjeta es exFAT, que los kernels de Linux desde la versión 5.7 leen sin paquetes adicionales.'],
			['¿Es seguro sacar la tarjeta con la consola encendida?', 'Antes, expúlsala desde el menú de la consola o apaga la consola, como aconseja RØDE. Nunca la saques durante una grabación.']
		]
	},

	faders: {
		slug: 'una-aplicacion-por-fader-rodecaster',
		title: 'Pon cada aplicación en su propio fader de la RØDECaster',
		seoTitle: 'Pon cada aplicación en su propio fader de la RØDECaster',
		description: 'Envía el juego, la música y el chat de un PC con Linux a faders distintos de una RODECaster Pro 2 con PipeWire, y baja uno sin tocar los demás.',
		summary: 'Juego, música y chat en faders distintos, con PipeWire y sin ningún controlador.',
		lead: `Bajar el juego sin bajar a tus amigos exige que cada aplicación tenga su propio canal. En Windows y macOS de eso se encarga el controlador (driver) de RØDE. En Linux, la ${COMPATIBLE} ya ofrece los canales como simples salidas USB, y PipeWire puede enviar cada aplicación a una de ellas.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: 'Prepara la consola',
				blocks: [
					{ p: `Activa el multipista y elige la entrada USB 1 ampliada en los ajustes USB de la consola. La consola vuelve entonces al bus USB como \`19f7:0094\`. Es el único modo que hemos observado; los demás están [en esta lista](guide:linux#usb-modes). Compruébalo:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'En reproducción deberían aparecer seis salidas: RODECaster Pro II System, Chat, Game, Music, Virtual A y Virtual B. En la consola, cada una llega como un canal propio del mezclador, así que asígnale allí un fader a cada una.' }
				]
			},
			{
				id: 'by-hand',
				title: 'Mueve una aplicación a mano',
				blocks: [
					{ p: 'Abre la aplicación y reproduce algo. Después, elige una de estas dos vías:' },
					{
						ul: [
							'abre `pavucontrol`, ve a la pestaña Reproducción y elige la salida de cada aplicación en su lista desplegable, o',
							'en un terminal, busca el flujo y la salida, y lleva el primero a la segunda:'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: 'Esto funciona en PipeWire a través de su capa PulseAudio. El cambio dura hasta que la aplicación se reinicia.' },
					{
						ul: [
							'**Llamadas.** Usa el par Chat en los dos sentidos: RODECaster Pro II Chat como salida y RODECaster Pro II Microphone como entrada de la aplicación de llamadas. La consola le quita a quien llama el retorno de su propia voz. Todavía no hemos probado una llamada real en Linux.',
							'**Una aplicación que ha elegido su propio dispositivo** (lo hacen algunas aplicaciones de llamadas y algunos juegos) no se puede mover desde fuera: cambia el dispositivo en sus propios ajustes.',
							'**Bucles.** No envíes lo que graba la consola de vuelta a las salidas de la propia consola: oirías tu propia voz de vuelta.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Con ${NAME}`,
				blocks: [
					{ p: 'La página PC muestra una columna por cada salida de la consola, con los colores de sus faders, y cada aplicación en marcha como un recuadro con su nombre, su volumen y su mute. Arrastra un recuadro a otra columna o usa su menú. «Siempre aquí» recuerda la elección, así que la aplicación vuelve al mismo fader tras reiniciarse. Si una aplicación impone su propio dispositivo, su recuadro lo explica e indica el ajuste que hay que cambiar.' },
					{ note: `En qué punto está: la página está escrita. Aún falta comprobar que mueve un flujo real en una ${COMPATIBLE} real, y nada se mueve hasta que tú lo pides.` }
				]
			}
		],
		questions: [
			['¿Puedo poner Discord, un juego y Spotify en faders distintos en Linux?', 'Sí, con la consola en modo multipista y con la entrada ampliada: sus salidas Chat, Game y Music son salidas corrientes de PipeWire, y cada aplicación se puede enviar a una de ellas.'],
			['¿Necesito el controlador de dispositivos virtuales de RØDE en Linux?', 'No. El controlador es para Windows y macOS. En Linux los canales aparecen solos.'],
			['¿Por qué una aplicación vuelve a la salida principal tras reiniciarse?', 'Un cambio hecho en pavucontrol o con pactl no se conserva. El «Siempre aquí» de OpenStentor lo recuerda.'],
			['¿Qué salida uso para las llamadas?', 'El par Chat, como salida y como entrada de la aplicación de llamadas. La consola quita la voz de quien llama de su propio retorno.'],
			['¿Puedo ponerle a un canal un nombre propio?', 'En la consola, un canal lleva el nombre de su fuente. En OpenStentor escribes un nombre en la página Canales: aparece donde se nombra el canal, se queda en el PC y nunca se escribe en la consola.'],
			['¿Cómo pongo un micrófono en otro fader?', 'En OpenStentor, pulsa «Ordenar los canales» en la parte superior de la página Canales y arrastra la fuente al fader que quieras, o pulsa una y luego pulsa dónde va. No se escribe nada mientras ordenas. Antes de aplicar nada, la página pregunta cuando una fuente se oiría al instante, y lo dice si es un micrófono que podría acoplarse. Está escrito y todavía no se ha probado en una consola real.']
		]
	},

	detect: {
		slug: 'rodecaster-no-detectada-linux',
		title: `Linux no reconoce la RØDECaster o no hay sonido`,
		seoTitle: `Linux no reconoce la RØDECaster o no hay sonido`,
		description: 'Tu RODECaster Pro 2 no aparece o no se escucha en Linux: qué comprobar con lsusb y wpctl, el perfil y la salida que elegir, y lo que no hemos probado.',
		summary: 'Cinco comprobaciones, del puerto USB a los canales del mezclador, y lo que aún no hemos probado.',
		lead: `Esta página reúne dos problemas: el PC no ve la consola en absoluto, o la ve pero no entra ni sale sonido. Las comprobaciones van del cable al mezclador. Se apoyan en una sola consola, una ${COMPATIBLE} con firmware 1.7.7, y en una instantánea de su grafo de PipeWire. Cada comprobación dice lo que hemos visto y lo que no hemos probado.`,
		credit: CREDIT,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'checks',
				title: 'Las comprobaciones, en orden',
				blocks: [
					{
						table: {
							head: ['Comprobación', 'Cómo', 'Si no es así'],
							rows: [
								['El PC ve la consola en el bus USB', '`lsusb -d 19f7:`', '[El bus USB](#usb)'],
								['El sistema de audio ve la tarjeta', '`wpctl status`', '[La tarjeta](#card)'],
								['La tarjeta está en un perfil que muestra los canales', 'Ajustes de sonido, o `pavucontrol`', '[El perfil](#profile)'],
								['La aplicación envía el sonido a la consola', '`wpctl status`, `pavucontrol`', '[La salida](#output)'],
								['La consola deja pasar el sonido', 'La pantalla de la consola', '[La consola](#console)']
							]
						}
					}
				]
			},
			{
				id: 'usb',
				title: '1. ¿Tu PC ve la consola?',
				blocks: [
					{ p: 'Conecta el puerto USB 1 de la consola a tu PC, espera unos segundos y ejecuta:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'El ID de fabricante es siempre `19f7`. El ID de producto depende de los ajustes USB de la consola. Estos son los que puedes encontrar:' },
					{
						table: {
							head: ['ID', 'Qué es'],
							rows: [
								['`19f7:0037`', 'Multipista desactivado, entrada USB 1 estándar'],
								['`19f7:0092`', 'Multipista activado (pre o post fader), entrada USB 1 estándar'],
								['`19f7:0078`', 'Multipista desactivado, entrada USB 1 ampliada'],
								['`19f7:0094`', 'Multipista activado (pre o post fader), entrada USB 1 ampliada'],
								['`19f7:0026`', 'El puerto USB 2: una segunda tarjeta de sonido que no acepta órdenes'],
								['`19f7:0030`', 'La consola está actualizando su firmware: no la toques']
							]
						}
					},
					{ p: 'Al cambiar los ajustes USB, la consola desaparece del bus y vuelve con otro ID, así que espera antes de leerlo. Cualquiera de los cuatro primeros ID significa que el PC ve la consola: el cable y el puerto no son el problema. `19f7:0026` significa que el cable está en el puerto USB 2. Según RØDE, solo USB 1 ofrece el multipista y la transferencia de datos de la tarjeta, y USB 2 es una segunda tarjeta de sonido de dos entradas y dos salidas ([RØDE: conexiones USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Si `lsusb` no muestra nada, el PC no ve la consola, haga lo que haga el sistema de audio: revisa el cable, el puerto y el PC. No hemos probado cables defectuosos ni hubs USB, así que no decimos más.' }
				]
			},
			{
				id: 'card',
				title: '2. ¿El sistema de audio ve la tarjeta?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'En la consola que observamos, la tarjeta de sonido se llama «RODECaster Pro II», usa el controlador `snd_usb_audio` y lleva el ID de su modo USB entre sus componentes (`USB19f7:0094`).' },
					{ p: 'Si `lsusb` muestra la consola y `wpctl status` no muestra la tarjeta, no tenemos datos que lo expliquen y no vamos a adivinar. Hemos probado una sola configuración: PipeWire 1.6.12. No hemos probado PulseAudio solo, una versión anterior de PipeWire ni otra distribución. Si pides ayuda, incluye la salida de `lsusb -d 19f7:` y de `wpctl status`.' }
				]
			},
			{
				id: 'profile',
				title: '3. ¿La tarjeta está en un perfil que muestra los canales?',
				blocks: [
					{ p: 'La tarjeta que observamos ofrece tres perfiles:' },
					{
						ul: [
							'`off`: la tarjeta existe, pero no reproduce ni graba nada.',
							'`HiFi`, llamado «RODECaster Pro II»: PipeWire muestra 6 salidas y 11 entradas para la consola, con el nombre de sus canales. Los nombres vienen del archivo de casos de uso de la tarjeta en la configuración ALSA del sistema.',
							'`pro-audio`, llamado «Pro Audio»: 2 salidas y 2 entradas. No anotamos sus puertos.'
						]
					},
					{ p: 'Elige el perfil en los ajustes de sonido de tu escritorio, o en la pestaña Configuración de `pavucontrol`. Desde un terminal, `pactl set-card-profile` hace lo mismo: el nombre de la tarjeta se parece a `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, donde SERIAL es el número de serie de tu consola. No lo hemos probado con una tarjeta que se haya quedado en `off`.' },
					{ p: 'Si solo ves un dispositivo estéreo «Analog» o «Digital», puede que tu sistema aún no conozca el perfil de la consola: actualiza primero el sistema. Nosotros no hemos visto ese caso.' }
				]
			},
			{
				id: 'output',
				title: '4. ¿La aplicación envía el sonido a la consola?',
				blocks: [
					{ p: 'En el perfil `HiFi` y el modo multipista con la entrada ampliada (`19f7:0094`), existen estas salidas en PipeWire:' },
					{
						table: {
							head: ['Salida', 'Cómo la llama RØDE'],
							rows: [
								['`RODECaster Pro II System`', 'El canal USB 1 ([RØDE: dispositivos virtuales](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices): «System»)'],
								['`RODECaster Pro II Chat`', 'El canal USB 1 Chat'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', 'Los dispositivos virtuales Game, Music, A y B, que un canal puede usar como entrada']
							]
						}
					},
					{ p: 'Si la salida predeterminada de tu sistema es la tarjeta de sonido del PC o unos auriculares, a la consola no le llega nada. Elige «RODECaster Pro II System» como salida, en los ajustes de sonido o en la pestaña Dispositivos de salida de `pavucontrol`, o desde un terminal:' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'donde ID es el número que `wpctl status` muestra delante de la salida. No hemos enviado sonido a cada una de las seis salidas: los nombres de arriba los hemos visto, su efecto no.' }
				]
			},
			{
				id: 'console',
				title: '5. ¿La consola deja pasar el sonido?',
				blocks: [
					{ p: 'El sonido que sale del PC llega a un canal del mezclador de la consola. Según RØDE, una Pro II asigna por defecto el canal 7 a USB 1, el canal 8 a USB 1 Chat y el canal 9 a USB 2. Comprueba en la pantalla de la consola que el canal exista con la entrada USB, que no esté silenciado y que la salida que escuchas (auriculares, monitor) lo reciba.' },
					{ p: 'Una salida puede llevar el Main Mix, un Mix-Minus o una mezcla Custom. El mix-minus está activado por defecto en USB Chat, USB 2 y CallMe: la fuente a la que afecta se deja fuera de lo que se le devuelve. Es justo lo que hace falta en una llamada, y también una razón por la que un canal puede parecer mudo.' },
					{ p: 'Esta parte depende más de la consola que de Linux. Es igual con cualquier PC, y es lo que explican las guías de RØDE ([canales y salidas](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Otro problema: la consola dejó de responder',
				blocks: [
					{ p: 'Si la consola funcionaba y sus faders y botones dejaron de responder después de que un programa hablara con ella, es el bloqueo. Tiene su propia causa y su propio remedio: [por qué se bloquea la consola y cómo evitarlo](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Las fuentes de esta página',
				blocks: [
					{
						ul: [
							'Los ID USB: las notas del proyecto sobre el protocolo (`docs/protocol/values.md`, «Models and USB ids»).',
							'Los nombres, los perfiles y los canales: una instantánea anonimizada del grafo de PipeWire de una Pro II (`pw-dump`), guardada como archivo de prueba del proyecto (`crates/computer/tests/fixtures/dynamic.json`).',
							'Los valores predeterminados de la consola: las guías de usuario de RØDE, tal como las leyó el proyecto en diciembre de 2026 ([canales y salidas](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [conexiones USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [dispositivos virtuales](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: [el artículo de ayuda de RØDE sobre Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), según el cual ni el reconocimiento ni el funcionamiento están garantizados.'
						]
					}
				]
			}
		],
		questions: [
			['Mi RODECaster Pro 2 no aparece en Linux. ¿Por dónde empiezo?', 'Ejecuta `lsusb -d 19f7:`. Si muestra la consola, el PC la ve y el problema está en el sistema de audio o en la consola. Si no muestra nada, revisa primero el cable, el puerto y el PC.'],
			['`lsusb` muestra 19f7:0026. ¿Por qué nada funciona como esperaba?', 'Ese es el puerto USB 2, una segunda tarjeta de sonido, más sencilla. Usa el puerto USB 1 para el multipista y para los datos de la consola.'],
			['La consola aparece, pero no se escucha nada. ¿Qué hago?', 'Elige «RODECaster Pro II System» como salida de tu sistema y comprueba después en la consola que el canal USB 1 esté asignado, no esté silenciado y se envíe a la salida que escuchas.'],
			['¿Qué configuraciones se han probado?', 'Una sola: PipeWire 1.6.12 y una consola con firmware 1.7.7. No hemos probado PulseAudio solo, una versión anterior de PipeWire, otra distribución ni los otros tres modos USB.'],
			['¿Es el mismo problema que cuando la consola se bloquea?', 'No. En ese caso la consola deja de responder después de que un programa se haya comunicado con ella. Aquí el PC no ve la consola o no pasa sonido.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multipista-pipewire',
		title: 'Graba cada fader en una pista separada en OBS',
		seoTitle: 'Graba cada fader en una pista separada en OBS',
		description: 'Graba cada fader de una RODECaster Pro 2 en una pista separada en OBS con Linux y PipeWire: las diez entradas que muestra la consola y lo que no hemos probado.',
		summary: 'Las diez entradas estéreo de la consola en PipeWire, qué par de canales es cada una y la parte de OBS que aún no hemos probado.',
		lead: `En Windows y macOS, el controlador de RØDE da a OBS cada fader de la ${COMPATIBLE} como una entrada propia. En Linux no hace falta ningún controlador: PipeWire ya muestra cada fader como una entrada estéreo. Esta página dice cuáles, cómo se llaman y qué par de canales USB usa cada una, tal como lo vimos en una consola. Aún no hemos probado OBS con ellas, y la parte de OBS lo dice.`,
		credit: CREDIT,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Pon la consola en modo multipista',
				blocks: [
					{ p: 'Activa el multipista y elige la entrada USB 1 ampliada en los ajustes USB de la consola (Outputs, Multitrack, USB, según la guía de RØDE). La consola vuelve al bus USB con otro ID. Compruébalo:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Lo que buscas es `19f7:0094`: multipista activado, pre o post fader, con la entrada ampliada. Es el modo que hemos observado. No hemos comparado lo que se graba en pre fader y en post fader. Los otros tres modos (`0037`, `0092`, `0078`) aún no los hemos observado: puede que sus dispositivos se llamen de otra forma.' },
					{ p: 'RØDE documenta un flujo multipista de 16 canales para sus controladores en Windows y macOS: la mezcla, las cuatro entradas XLR o TRS, Bluetooth, los pads, y después USB Main, USB Chat y USB Secondary. Desde el firmware 1.7.3, las notas de versión de RØDE dicen que el multipista sigue la disposición del mezclador. Lo que muestra PipeWire más abajo es lo que vimos con el firmware 1.7.7. No es la disposición de 16 canales.' }
				]
			},
			{
				id: 'inputs',
				title: '2. Las diez entradas',
				blocks: [
					{ p: 'En el perfil `HiFi` de la tarjeta de sonido, PipeWire muestra estas entradas estéreo para la consola. Los canales USB se cuentan desde 1; ALSA los llama de AUX0 a AUX19.' },
					{
						table: {
							head: ['Entrada', 'Canales USB', 'Final del nombre del nodo'],
							rows: [
								['`RODECaster Pro II Main`', '1 y 2', '`HiFi__Line15__source`'],
								['`RODECaster Pro II Fader 1`', '3 y 4', '`HiFi__Line12__source`'],
								['`RODECaster Pro II Fader 2`', '5 y 6', '`HiFi__Line10__source`'],
								['`RODECaster Pro II Fader 3`', '7 y 8', '`HiFi__Line8__source`'],
								['`RODECaster Pro II Fader 4`', '9 y 10', '`HiFi__Line6__source`'],
								['`RODECaster Pro II Fader 5`', '11 y 12', '`HiFi__Line5__source`'],
								['`RODECaster Pro II Fader 6`', '13 y 14', '`HiFi__Line4__source`'],
								['`RODECaster Pro II Virtual Fader 1`', '15 y 16', '`HiFi__Line3__source`'],
								['`RODECaster Pro II Virtual Fader 2`', '17 y 18', '`HiFi__Line2__source`'],
								['`RODECaster Pro II Virtual Fader 3`', '19 y 20', '`HiFi__Line1__source`']
							]
						}
					},
					{ p: 'Otra entrada, «RODECaster Pro II Microphone» (`HiFi__Mic__source`), pertenece a la segunda interfaz de audio de USB 1 y lleva las llamadas, junto con la salida «RODECaster Pro II Chat». El nombre completo de un nodo empieza por `alsa_input.usb-R__DE_RODECaster_Pro_II_` y el número de serie de tu consola, y el nombre que muestran las aplicaciones es el de la primera columna. Para ver la lista:' },
					{ code: 'wpctl status' },
					{ p: 'Los nombres y los pares los hemos visto en una consola. No hemos comprobado, con una señal en un fader tras otro, que cada par lleve el canal del fader del mismo nombre. Los nombres vienen de la configuración de la tarjeta de sonido.' }
				]
			},
			{
				id: 'obs',
				title: '3. En OBS: un procedimiento aún sin probar',
				blocks: [
					{ note: 'No hemos probado OBS con esta consola en Linux, ni en su versión nativa ni con Flatpak. Todo lo anterior lo hemos visto en una consola; el procedimiento de abajo no está probado.' },
					{
						ol: [
							'En OBS, añade una fuente de captura de audio por cada fader que quieras, toma su entrada de PipeWire y elígela por su nombre: «RODECaster Pro II Fader 1», y así sucesivamente.',
							'En los ajustes de audio de OBS, asigna a cada fuente su propia pista y graba todas esas pistas. La documentación de OBS explica cómo.',
							'Configura OBS a 48 kHz, la frecuencia que indica la ficha técnica de RØDE para la consola (24 bits).',
							'Graba unos segundos con señal en un solo fader cada vez y comprueba que cada pista contenga solo ese fader.'
						]
					},
					{ p: 'La página de RØDE sobre OBS y el multipista está escrita para la Duo con su controlador en Windows y macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Lo que no hemos probado',
				blocks: [
					{
						ul: [
							'El propio OBS, nativo o en Flatpak, y cualquier otro programa de grabación (Ardour, Audacity, Reaper).',
							'Los otros tres modos USB y la diferencia entre pre fader y post fader.',
							'Una señal en cada par de canales, un fader tras otro.',
							'Una versión de PipeWire distinta de la 1.6.12, PulseAudio solo y cualquier otra distribución.'
						]
					},
					{ p: 'En nuestras pruebas, grabar sonido no bloquea la consola. Los programas que hablan con su interfaz de control, sí: [mira cómo evitarlo](guide:linux#freeze). Si las entradas de arriba no aparecen, empieza por la guía sobre [la consola que no aparece o no suena](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Las fuentes de esta página',
				blocks: [
					{
						ul: [
							'Los nombres, el perfil y los pares de canales: una instantánea anonimizada del grafo de PipeWire de una Pro II (`pw-dump`), guardada como archivo de prueba del proyecto (`crates/computer/tests/fixtures/dynamic.json`). Se guardó en el modo `19f7:0094` con PipeWire 1.6.12.',
							'Los ID USB y los modos multipista: las notas del proyecto sobre el protocolo (`docs/protocol/values.md`).',
							'RØDE: la [guía de usuario de las conexiones USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), las [notas de versión del firmware](https://update.rode.com/notes/rcp2/) y la ficha técnica de la consola.'
						]
					}
				]
			}
		],
		questions: [
			['¿Puedo grabar cada fader de una RODECaster Pro 2 en una pista separada en OBS con Linux?', 'PipeWire muestra cada fader como una entrada estéreo propia, así que OBS tiene lo necesario para tomarlas una a una. Esas entradas las hemos visto en una consola. Aún no las hemos probado con OBS.'],
			['¿Necesito el controlador de dispositivos virtuales de RØDE en Linux?', 'No. El controlador es para Windows y macOS. En Linux las entradas son canales USB corrientes que PipeWire muestra por sí solo.'],
			['¿Por qué no veo diez entradas?', 'Comprueba que `lsusb -d 19f7:` muestre `19f7:0094`, es decir, multipista activado con la entrada ampliada, y que la tarjeta de sonido esté en su perfil `HiFi`: [las comprobaciones](guide:detect). Los otros modos aún no los hemos observado.'],
			['¿Qué entrada es la mezcla completa?', '«RODECaster Pro II Main», la salida Main de la consola, en los canales USB 1 y 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guías: la RØDECaster Pro II y tu PC' };
