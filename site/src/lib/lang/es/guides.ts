import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guías',
	guidesIntro: `Respuestas breves a las preguntas de quien conecta una ${COMPATIBLE} a un PC, sobre todo con Linux. Sirven aunque no uses ${NAME}.`,
	home: 'Inicio',
	onThisPage: 'En esta página',
	questions: 'Preguntas',
	related: 'Otras guías',
	checkedOn: 'Última comprobación: {date}.',
	independence: `${NAME} es un proyecto independiente. No está afiliado a RØDE Microphones, ni aprobado ni respaldado por dicha empresa. RØDE y RØDECaster son marcas de su titular, citadas aquí solo para indicar con qué aparato funciona el software.`,
	more: 'Todo lo demás',
	moreText: 'Para instalar OpenStentor, automatizarlo o ver qué funciona ya:',
	status: `${NAME} está en desarrollo. Sus funciones se comprueban una a una en una ${COMPATIBLE} real, y cada página dice qué falta por probar.`,
	back: 'Todas las guías'
};

const CREDIT = `Página escrita por Baptiste Gosselin y comprobada el 16 de diciembre de 2026 en una ${COMPATIBLE} con firmware 1.7.7. El grafo de PipeWire usado aquí se guardó con PipeWire 1.6.12. No se anotaron la distribución ni el kernel de ese PC, así que esta página no los indica.`;

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-en-linux',
		title: `Usar la ${COMPATIBLE} en Linux`,
		seoTitle: `Usar la ${COMPATIBLE} en Linux`,
		description: `La RODECaster Pro 2 funciona en Linux como tarjeta de sonido USB, sin controlador. Los modos USB, el multipista en PipeWire y cómo evitar los bloqueos.`,
		summary: 'Lo que funciona sin instalar nada, los modos USB, el multipista en PipeWire y cómo evitar que la consola se bloquee.',
		lead: `El sonido y la tarjeta microSD funcionan sin instalar nada: el PC ve una tarjeta de sonido USB y un disco exFAT, los dos normales. En cambio, la RØDECaster App solo existe para Windows y macOS, y RØDE dice que no da soporte oficial a Linux. Lo que sigue se observó en una consola con el firmware 1.7.7, usando PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-17',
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
								['Faders, mezclas, efectos, pads y grabación en la tarjeta', 'Funcionan en la consola, con o sin PC'],
								['Copiar las grabaciones al PC', 'Funciona: [tres maneras](guide:recordings)'],
								['Poner sonidos en los pads', 'La aplicación de RØDE lo hace en Windows y macOS. En Linux: [cómo](guide:pads)'],
								['Enviar cada aplicación a su propio fader', `Funciona con PipeWire: [cómo](guide:faders)`],
								['Cambiar ajustes desde el PC', `No hay aplicación de RØDE para Linux. ${NAME} cubre una parte: [la lista](features)`],
								['Evitar que la consola se bloquee', 'Con el guardián de los paquetes de OpenStentor o con un ajuste del kernel: [ver más abajo](#freeze)']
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
							'**Todo lo que haces en la consola.** Los faders, los mutes, las mezclas, los efectos, los SMART pads y la grabación en la tarjeta no necesitan un PC.',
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
							'**Dispositivos virtuales.** En Windows y macOS, el controlador de RØDE añade Game, Music, A y B como salidas separadas. En Linux no hace falta controlador, porque esas salidas son canales USB normales: [cómo usarlas](guide:faders).',
							`**Las actualizaciones del firmware.** Pasan por la aplicación de RØDE. ${NAME} no actualiza el firmware.`
						]
					},
					{ p: `${NAME} es una aplicación libre y de código abierto que permite hacer una parte de esto en Linux. La [lista de funciones](features) indica qué funciona, qué solo se ha probado con una consola simulada y qué se sigue haciendo en la consola.` }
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
								['Multipista desactivado, entrada USB 1 estándar', '`19f7:0037`', 'Mezcla estéreo. Aún no observado.'],
								['Multipista activado (pre o post fader), entrada USB 1 estándar', '`19f7:0092`', 'Captura multipista. Aún no observada.'],
								['Multipista desactivado, entrada USB 1 ampliada', '`19f7:0078`', 'Aún no observado.'],
								['Multipista activado, entrada USB 1 ampliada', '`19f7:0094`', 'Observado en una consola real: [los canales](#multitrack).'],
								['Puerto USB 2', '`19f7:0026`', 'Una segunda tarjeta de sonido. No acepta órdenes.'],
								['Actualización del firmware', '`19f7:0030`', 'La consola se está actualizando: no la toques.']
							]
						}
					},
					{ p: 'El multipista se activa en los ajustes de la consola, en Outputs, Multitrack, USB (Salidas, Multipista, USB), según la guía de RØDE. Al cambiar de modo, la consola sale del bus USB unos segundos y vuelve con otro ID.' }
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
				title: 'Evitar que la consola se bloquee',
				blocks: [
					{ p: `En las pruebas, reproducir sonido y leer la tarjeta nunca bloquearon la consola. El problema viene de los programas que la controlan desde el PC, ${NAME} incluido. Cuando uno de esos programas abre una sesión, la consola le avisa de cada cambio, por ejemplo un fader movido, y espera a que el PC lo lea. Si el programa se cierra o falla, ya no lo lee nadie y la consola espera para siempre. Los faders y los botones dejan de responder y hay que reiniciarla.` },
					{ p: 'Para evitarlo, algo tiene que seguir leyendo. El kernel de Linux puede hacerlo con un parámetro, `HID_QUIRK_ALWAYS_POLL`. Esta es la línea para una Pro II, con los cuatro modos USB de la tabla anterior:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora y otras distribuciones con grubby: `sudo grubby --update-kernel=ALL --args="…"` con el parámetro de arriba.',
							'GRUB en las demás distribuciones: añádelo a `GRUB_CMDLINE_LINUX` en `/etc/default/grub` y ejecuta `update-grub` o `grub2-mkconfig`.',
							'systemd-boot: añádelo a `/etc/kernel/cmdline` y reinstala las entradas de arranque del kernel.'
						]
					},
					{ p: 'Después reinicia el PC, porque el kernel solo lee este parámetro al arrancar. Admite cuatro entradas en total, para todos los dispositivos juntos, así que no copies una lista más larga. Si ya tienes un `usbhid.quirks`, fusiona los dos, o el segundo sustituirá al primero.' },
					{ note: `Los paquetes rpm, deb y Arch de ${NAME} instalan un pequeño servicio, el guardián, que hace este trabajo sin parámetro del kernel ni reinicio. Se inicia al conectar la consola, lee lo que esta envía y lo descarta. Todavía está en pruebas. Si ni el guardián ni el parámetro están activos, ${NAME} se niega a abrir la consola, y su ayudante \`openstentor-protect\` puede poner el parámetro después de mostrarte lo que va a cambiar.` },
					{ p: 'Si la consola ya está bloqueada, reiníciala. La [página de ayuda sobre la protección contra el bloqueo](docs:install#freeze-protection) tiene más detalles.' }
				]
			},
			{
				id: 'where',
				title: `Qué hace ${NAME}`,
				blocks: [
					{ p: `${NAME} muestra la consola en directo y te deja controlarla desde el PC: el procesado de la voz, los faders, las mezclas, los pads, las grabaciones y los shows. Es libre, con licencia MPL 2.0, y está pensado primero para Linux. Las versiones para Windows y macOS aún no se han probado con una consola. Puedes [descargarlo](downloads) o leer la [lista de sus funciones](features).` }
				]
			}
		],
		questions: [
			[`¿Hay una aplicación oficial de RØDE para la ${COMPATIBLE} en Linux?`, 'No. La aplicación RØDECaster está disponible para Windows y macOS, y RØDE dice que su software no tiene soporte oficial en Linux. La consola en sí se ve como un dispositivo de audio USB.'],
			['¿Funciona la RODECaster Pro 2 con PipeWire?', 'Sí, para el sonido. En una consola con el firmware 1.7.7 en modo multipista con entrada ampliada, PipeWire lista seis salidas estéreo y diez entradas estéreo. Los demás modos aún no se han observado.'],
			['Mi RODECaster Pro 2 no aparece en Linux. ¿Qué compruebo?', 'Conecta un cable de datos al puerto USB 1 y ejecuta `lsusb -d 19f7:` para saber si el sistema la ve. Después mira `wpctl status`, actualiza PipeWire y los perfiles de audio y prueba el perfil Pro Audio de la tarjeta. El puerto USB 2 es una segunda tarjeta de sonido, aparte. La guía sobre [la consola que no aparece o no suena](guide:detect) repasa cada paso.'],
			['¿Por qué se bloquean o se congelan los faders de mi consola?', 'Un programa controlaba la consola, dejó de leer lo que esta envía y la consola sigue esperando a que alguien lo lea. Reiníciala para que vuelva a funcionar. El guardián de los paquetes de OpenStentor o el parámetro del kernel de esta página evitan que se repita.'],
			['¿Puedo grabar cada fader en una pista separada en Linux?', 'Sí. Con el multipista activado, cada fader es una entrada propia en PipeWire, y OBS, Ardour, Reaper o Audacity deberían poder grabarlas por separado. [La guía de OBS](guide:obs) lista las entradas e indica qué falta por probar.'],
			['Acabo de conectar la consola. ¿Por dónde empiezo?', 'Conéctala al puerto USB 1 y abre OpenStentor. La primera vez, cuando una consola responde, la guía de configuración se abre sola. Tiene seis pasos y puedes omitir cualquiera: idioma y tema, la consola y su firmware, los micrófonos, los auriculares, la disposición de los faders y lo que se ha ajustado. Puedes abrirla de nuevo desde Ajustes y desde Acerca de. En la consola no se crea, borra ni restablece nada. Aún no se ha probado en una consola real.']
		]
	},

	pads: {
		slug: 'cargar-sonidos-pads-rodecaster',
		title: `Cargar sonidos en los pads de la ${COMPATIBLE}`,
		seoTitle: `Cargar sonidos en los pads de la ${COMPATIBLE}`,
		description: `Carga archivos WAV o MP3 en los pads de una RODECaster Pro 2 desde el PC: qué acepta la consola y cómo hacerlo en Linux, sin la aplicación de RØDE.`,
		summary: 'Los archivos que aceptan los pads y las formas de cargarlos, también desde Linux.',
		lead: `Los pads de la ${COMPATIBLE} reproducen archivos WAV o MP3. En Windows y macOS se cargan arrastrándolos a la aplicación de RØDE. En Linux puede hacerlo ${NAME}. También puedes grabar un sonido en un pad en la propia consola, sin PC.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Qué acepta la consola',
				blocks: [
					{
						ul: [
							'Archivos WAV o MP3, según la guía de RØDE. La consola borra los archivos que no puede leer.',
							'Ocho pads por banco y ocho bancos: 64 sonidos, guardados en 4 GB de almacenamiento interno.',
							'Cargar un sonido en un pad reemplaza el que había.'
						]
					},
					{ p: `La consola reproduce WAV estéreo de 48 kHz y 24 bits. ${NAME} convierte solo los demás archivos. Para hacerlo tú con ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'Las maneras de cargar un pad',
				blocks: [
					{
						ul: [
							'**En la consola.** Graba una fuente de la mesa en un pad, sin PC. Consulta la [guía de RØDE sobre los SMART pads](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**Con la aplicación de RØDE,** en Windows o macOS: conecta el puerto USB 1 de la consola y arrastra un archivo al pad.',
							`**Con ${NAME},** en Linux: elige el archivo en la página Pads.`
						]
					},
					{ p: 'En modo de transferencia la consola presta la memoria de los pads como un disco USB, así que un gestor de archivos podría copiar sonidos en ella. Es mejor evitarlo, porque RØDE no publica cómo está organizada esa memoria.' }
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
					{ note: 'Durante la transferencia la consola no tiene sonido y sus controles no responden, así que no lo hagas en directo. Al final sale del modo de transferencia, incluso después de un error, si cancelas o si cierras la aplicación. Si alguna vez se queda en él, desenchufa el cable USB y vuelve a enchufarlo.' },
					{ p: `Enviar un sonido a un pad se ha probado en una ${COMPATIBLE} real y funciona. Los demás ajustes de los pads solo se han probado hasta ahora con la consola simulada: consulta la [lista de funciones](features) y los [resultados de las pruebas](tests).` }
				]
			}
		],
		questions: [
			['¿Qué archivos puedo poner en los pads?', 'WAV y MP3. Los demás formatos hay que convertirlos antes, cosa que la aplicación hace con ffmpeg.'],
			['¿Cuántos sonidos puede guardar la RODECaster Pro 2?', 'Sesenta y cuatro, uno por pad: ocho pads en cada uno de ocho bancos. El almacenamiento interno es de 4 GB.'],
			['¿Puedo cargar los pads sin la aplicación de RØDE?', 'Sí. Puedes grabar en el pad desde la consola o usar una aplicación que maneje su modo de transferencia, como OpenStentor en Linux.'],
			['¿Por qué se corta el audio mientras cargo un pad?', 'Para prestar su memoria al PC, la consola entra en modo de transferencia y corta su audio y sus controles. Todo vuelve al terminar la transferencia.'],
			['¿Puede un pad reproducir un sonido que está en el PC?', 'Sí, con OpenStentor. En el editor de un pad de disparo, «En este PC» puede reproducir un sonido, enviar un atajo de teclado o ejecutar un comando. OpenStentor tiene que estar abierto. Aún no se ha probado en una consola real.'],
			['¿Cómo reproduzco un sonido que no está en la consola?', 'En la página Pads de OpenStentor, el segundo lado se llama «En este PC». Tiene botones, y cada uno reproduce un sonido de tu biblioteca. Puedes tener tantos como quieras. Un botón suena con un clic, con un pad disparador MIDI de la consola, con un atajo de teclado o con la línea de comandos. El sonido sale por la salida habitual o por un canal de la consola, para que llegue al stream. No se escribe nada en la consola. Aún no se ha probado en una consola real.']
		]
	},

	recordings: {
		slug: 'copiar-grabaciones-rodecaster',
		title: `Copiar las grabaciones de la ${COMPATIBLE}`,
		seoTitle: `Copiar las grabaciones de la ${COMPATIBLE}`,
		description: 'Tres formas de copiar las grabaciones de una RODECaster Pro 2 a un PC con Linux: con un lector de tarjetas, por el cable USB o con OpenStentor.',
		summary: 'Con un lector de tarjetas, por el cable USB o con OpenStentor, que comprueba cada archivo copiado.',
		lead: `Las grabaciones de la ${COMPATIBLE} están en su tarjeta microSD (o en una unidad USB), como archivos WAV de 24 bits y 48 kHz. Para copiarlas puedes poner la tarjeta en un lector, pedirle a la consola que la preste por USB o usar ${NAME}, que además comprueba que las copias estén completas.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'reader',
				title: 'La tarjeta en un lector',
				blocks: [
					{
						ol: [
							'Detén la grabación y apaga la consola, o expulsa la tarjeta desde el menú de la consola.',
							'Saca la tarjeta microSD y ponla en un lector de tarjetas.',
							'Ábrela en tu gestor de archivos y copia los archivos. La tarjeta es exFAT, que Linux lee sin añadir nada desde el kernel 5.7. Con un kernel más antiguo, instala `exfatprogs` o `exfat-fuse`.',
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
					{ p: 'Conecta el puerto USB 1 de la consola al PC. La consola solo presta su tarjeta cuando una aplicación se lo pide. Es el «modo de transferencia», que la aplicación de RØDE inicia en Windows y macOS. La tarjeta aparece entonces en el PC como un disco USB aparte con la etiqueta `RodeCaster`, con el mismo formato exFAT y las mismas carpetas de antes.' },
					{ p: 'Durante ese tiempo la consola se comporta como si la tarjeta no estuviera y corta su audio, así que no lo hagas en directo. Si el cable se sale a medias, vuelve a enchufarlo y empieza de nuevo.' }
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
							'La aplicación le pide a la consola el modo de transferencia, abre solo su tarjeta y se la devuelve al terminar.',
							'No escribe nada en la tarjeta ni borra nada de ella.',
							'Después de copiar, compara el tamaño y el SHA-256 de cada archivo.',
							'Si la copia se interrumpe, continúa donde se quedó. Las grabaciones que ya están copiadas se marcan en la lista.',
							'«Escuchar en este ordenador» reproduce la copia de una grabación que está en este ordenador. Si no hay ninguna, «Copiar y escuchar aquí» la copia y la reproduce cuando termina la copia. También puede exportar las pistas como FLAC o MP3 con ffmpeg.',
							'Cuando es la propia consola la que reproduce una grabación de su tarjeta, el sonido va a las salidas de la consola, no a este ordenador, y la página lo dice: un ordenador en silencio no es un fallo.'
						]
					},
					{ note: `La copia con ${NAME} solo se ha probado hasta ahora con la consola simulada y falta confirmarla en una ${COMPATIBLE} real. Si la consola se queda en modo de transferencia, desenchufa el cable USB y vuelve a enchufarlo.` }
				]
			}
		],
		questions: [
			['¿Dónde guarda sus grabaciones la RODECaster Pro 2?', 'En la tarjeta microSD o en una unidad USB-C, como archivos WAV de 24 bits y 48 kHz. La consola puede grabar en las dos a la vez.'],
			['¿Necesito la aplicación de RØDE para copiar las grabaciones?', 'No, basta con sacar la tarjeta y ponerla en un lector. Por el cable USB, en cambio, hace falta una aplicación que le pida a la consola el modo de transferencia.'],
			['¿Puede Linux leer la tarjeta de la consola?', 'Sí. La tarjeta es exFAT, que los kernels de Linux desde la versión 5.7 leen sin paquetes adicionales.'],
			['¿Es seguro sacar la tarjeta con la consola encendida?', 'Antes, expúlsala desde el menú de la consola o apaga la consola, como aconseja RØDE. Nunca la saques durante una grabación.']
		]
	},

	faders: {
		slug: 'una-aplicacion-por-fader-rodecaster',
		title: 'Pon cada aplicación en su propio fader de la RØDECaster',
		seoTitle: 'Pon cada aplicación en su propio fader de la RØDECaster',
		description: 'En Linux con PipeWire, envía el juego, la música y el chat a faders distintos de la RODECaster Pro 2 y ajusta el volumen de cada uno.',
		summary: 'El juego, la música y el chat en faders separados, con PipeWire y sin controlador.',
		lead: `Para bajar el juego sin bajar a tus amigos, cada aplicación tiene que llegar por su propio canal. En Windows y macOS se encarga el controlador de RØDE. En Linux no hace falta: los canales de la ${COMPATIBLE} ya están como salidas USB, y PipeWire puede enviar una aplicación a la que quieras.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'setup',
				title: 'Prepara la consola',
				blocks: [
					{ p: `Activa el multipista y elige la entrada USB 1 ampliada en los ajustes USB de la consola. La consola vuelve entonces al bus USB como \`19f7:0094\`. Es el único modo observado hasta ahora; los demás están [listados aquí](guide:linux#usb-modes). Para comprobarlo:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'En reproducción deberían aparecer seis salidas: RODECaster Pro II System, Chat, Game, Music, Virtual A y Virtual B. En la consola, cada una es un canal de la mesa, y tienes que asignarle un fader.' }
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
					{ p: 'Los dos pasan por la capa PulseAudio de PipeWire. El cambio dura hasta que cierras la aplicación.' },
					{
						ul: [
							'**Llamadas.** Usa el par Chat en los dos sentidos: RODECaster Pro II Chat como salida y RODECaster Pro II Microphone como entrada de la aplicación de llamadas. La consola quita a quien llama de lo que oye. Todavía no se ha probado ninguna llamada real en Linux.',
							'**Una aplicación que ha elegido su propio dispositivo** (lo hacen algunas aplicaciones de llamadas y de juegos) no se puede mover desde fuera. Tienes que cambiar el dispositivo en sus ajustes.',
							'**Bucles.** No devuelvas lo que graba la consola a sus propias salidas, o te oirás a ti mismo.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Con ${NAME}`,
				blocks: [
					{ p: 'La página PC tiene en la pestaña Reproducción una banda para cada canal de la consola, una debajo de otra, del color de su fader. Cada aplicación es una línea en la banda donde suena, con su nombre, «Reproduciendo» y una luz mientras hace sonido, su volumen y su tecla de silencio. Las aplicaciones que suenan van primero. Arrastra una línea a otra banda (una banda vacía dice «Arrastra aquí una aplicación») o usa su menú. Con «Siempre aquí», la aplicación volverá al mismo fader la próxima vez, y su línea dice «Suena en …». Si una aplicación insiste en usar su propio dispositivo, su línea lo dice y te indica qué ajuste cambiar.' },
					{ p: 'Cuando una aplicación le dice al sistema lo que reproduce, su línea muestra la canción o el vídeo en lugar de «Reproduciendo». Así reconoces una aplicación web, que lleva el nombre de su navegador. Si una aplicación produce varios sonidos, como dos pestañas de un navegador, elige «Una línea por sonido» en su menú: cada sonido tiene entonces su propio canal, su volumen y su tecla de silencio.' },
					{ note: 'OpenStentor no mueve nada hasta que se lo pides.' }
				]
			}
		],
		questions: [
			['¿Puedo poner Discord, un juego y Spotify en faders distintos en Linux?', 'Sí, con la consola en modo multipista con entrada ampliada. Chat, Game y Music son entonces salidas de PipeWire como las demás, y envías cada aplicación a la que quieras.'],
			['¿Necesito el controlador de dispositivos virtuales de RØDE en Linux?', 'No. Ese controlador es para Windows y macOS. En Linux los canales aparecen en cuanto la consola se conecta en el modo adecuado.'],
			['¿Por qué una aplicación vuelve a la salida principal tras reiniciarse?', 'Porque un cambio hecho con pavucontrol o pactl no se conserva. En OpenStentor, «Siempre aquí» lo recuerda.'],
			['¿Qué salida uso para las llamadas?', 'El par Chat, como salida y como entrada de la aplicación de llamadas. La consola quita a quien llama de lo que oye.'],
			['¿Puedo ponerle a un canal un nombre propio?', 'En la consola, un canal lleva el nombre de su fuente. En OpenStentor puedes escribir otro nombre en la página Canales. Aparece en toda la aplicación, pero se queda en el PC y la consola no lo conoce.'],
			['¿Cómo pongo un micrófono en otro fader?', 'En OpenStentor, pulsa «Ordenar los canales» en la parte superior de la página Canales y arrastra la fuente al fader que quieras. También puedes pulsar una fuente y luego pulsar dónde va. No se escribe nada mientras ordenas. Antes de aplicar nada, la página pregunta si una fuente se oiría al instante, y lo dice cuando es un micrófono que podría acoplarse. Aún no se ha probado en una consola real.']
		]
	},

	virtual: {
		slug: 'limpiar-tus-micros-para-discord-o-obs',
		title: 'Limpiar tus micrófonos para Discord u OBS',
		seoTitle: 'Limpiar tus micrófonos para Discord u OBS',
		description: 'Crea un canal virtual con OpenStentor 0.7.0: los micrófonos de tu RODECaster Pro 2 sin el ruido del ventilador, como un solo micrófono para Discord, OBS o una llamada.',
		summary: 'Un micrófono hecho con los canales que elijas, con corte de graves, reducción de ruido y otros efectos, que Discord, OBS o una llamada pueden elegir.',
		lead: `Un canal virtual es un micrófono hecho de varios canales de la ${COMPATIBLE}. Eliges lo que entra, lo que le pasa y por dónde sale: tus dos micrófonos sin el ruido del ventilador, con los pads añadidos tal cual, para Discord. No se escribe nada en la consola y los canales en sí no cambian. Es una pestaña de la página PC, entre Reproducción y Micrófonos, en ${NAME} 0.7.0.`,
		credit: `Escrito por Baptiste Gosselin para ${NAME} 0.7.0, a partir de la documentación y el código del proyecto. Los efectos se probaron con sonidos fabricados. Una voz real en una llamada real, Windows, macOS y los cables virtuales aún no se han probado.`,
		published: '2026-12-19',
		modified: '2026-12-19',
		sections: [
			{
				id: 'make',
				title: '1. Crear uno',
				blocks: [
					{
						ol: [
							'Abre PC, luego la pestaña Canales virtuales, y pulsa «Crear un canal virtual».',
							'Elige un punto de partida: «Mis micrófonos, limpios» (entran los canales que llevan un micrófono, el corte de graves y la reducción de ruido están activados), «Micrófonos y pads», «Todo» (todos los canales, sin ningún efecto) o «Vacío».',
							'Cambia su «Nombre» si quieres. Es el nombre que mostrarán los demás programas.'
						]
					},
					{ p: 'Desde Canales, la tecla «Limpiar este micrófono para las llamadas…» en Voz abre la misma pestaña solo para ese micrófono.' }
				]
			},
			{
				id: 'in',
				title: '2. Lo que entra',
				blocks: [
					{ p: 'En «Lo que entra», las teclas son los canales de la consola, con su color y su número: pulsa una tecla para sacar un canal o volver a ponerlo. Un fader sin fuente no se muestra. Cada canal que entra tiene su «Nivel de …», de apagado a +10 dB, y una tecla:' },
					{
						ul: [
							'«Efectos»: el canal pasa por los efectos;',
							'«Tal cual»: se añade después de ellos. Es el sitio habitual de los pads, la música y las llamadas, porque la reducción de ruido toma por ruido todo lo que no es una voz.'
						]
					},
					{ p: 'Lo que pasa al margen de los efectos espera lo mismo que ellos, así los dos siguen sincronizados.' }
				]
			},
			{
				id: 'effects',
				title: '3. Lo que le pasa',
				blocks: [
					{ p: 'En «Lo que le pasa», ocho efectos, cada uno una vez, en un orden que cambias con «Antes» y «Después». El sonido pasa por las teclas encendidas, de arriba abajo, y luego por el master de la mezcla y su limitador. «Ajustes de …» abre los ajustes de un efecto: unos pocos en modo simple, todos en modo avanzado.' },
					{
						table: {
							head: ['Efecto', 'Qué hace'],
							rows: [
								['Corte de graves', 'Quita el retumbo.'],
								['Reducción de ruido', 'Quita lo que no es una voz: el ventilador, el teclado, la sala.'],
								['Puerta de ruido', 'Cierra el sonido mientras nadie habla.'],
								['De-esser', 'Suaviza las «s» y las «sh».'],
								['Ecualizador', 'Más lleno, más claro o más brillante.'],
								['Compresor', 'Acerca las palabras flojas y las fuertes.'],
								['Ganancia', 'Más fuerte o más bajo.'],
								['Limitador', 'Nunca por encima de un nivel.']
							]
						}
					},
					{ p: 'Encender o apagar un efecto, moverlo o cambiar un ajuste se hace con fundido, así que nada chasquea. La lectura junto a una tecla encendida dice lo que el efecto quita en ese momento.' },
					{ p: 'La reducción de ruido es [RNNoise](https://gitlab.xiph.org/xiph/rnnoise), igual en Linux, Windows y macOS, sin nada que instalar. Retiene el sonido 20 ms, y la página lo dice: los demás efectos no añaden nada. Al 90 %, la fuerza habitual, el ruido puede bajar 20 dB como máximo; al 100 %, una voz puede sonar hueca.' }
				]
			},
			{
				id: 'out',
				title: '4. Por dónde sale',
				blocks: [
					{ p: 'En «Micrófono para otros programas», activa el interruptor, y Discord, OBS o una llamada pueden elegir este canal como micrófono. «En el otro programa, elige este micrófono:» muestra su nombre, con «Copiar el nombre».' },
					{
						ul: [
							'En Discord: Ajustes de usuario, Voz y vídeo, Dispositivo de entrada, y luego el nombre mostrado.',
							'En OBS: añade una captura de entrada de audio y elige el mismo nombre.',
							'Cuando un programa ya usa un micrófono, aparece en «Por dónde sale», y «Usar aquí» le da este canal.'
						]
					},
					{ p: 'Para la radio o la red, elige el canal virtual como «Mezcla» de la radio o de una salida en Emisión: un canal virtual también es una mezcla de la pestaña Mezclas. «Escuchar aquí» lo reproduce en este ordenador (Linux): los micrófonos están dentro, así que ponte auriculares.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows y macOS',
				blocks: [
					{
						ul: [
							'En Linux, el micrófono es una fuente llamada «RØDECaster: nombre del canal», creada mientras OpenStentor funciona.',
							'Windows y macOS solo dejan que un controlador añada un micrófono, y OpenStentor no instala ninguno. Instala un cable virtual, [VB-CABLE](https://vb-audio.com/Cable/) en Windows o [BlackHole](https://github.com/ExistentialAudio/BlackHole) en macOS: OpenStentor lo encuentra, aparece un interruptor y la página dice qué micrófono elegir en el otro programa. Un cable lleva un solo canal.',
							'Sin cable, las salidas de Emisión siguen enviando el canal, y OBS puede leerlas. La grabación de la consola no cambia.'
						]
					}
				]
			},
			{
				id: 'others',
				title: 'Otras formas de hacer un micrófono',
				blocks: [
					{ p: 'Al pie de la pestaña, «Otras formas de hacer un micrófono» guarda otras dos. «Nueva fuente combinada» la hace PipeWire mismo: funciona aunque OpenStentor esté cerrado y puede usar DeepFilterNet, una reducción de ruido más fuerte, pero no tiene niveles ni otros efectos y aparece solo después de reiniciar PipeWire. «Ofrecer cada canal a otros programas» da a cada canal su propio micrófono, tal cual.' }
				]
			},
			{
				id: 'checked',
				title: 'Qué se ha comprobado',
				blocks: [
					{
						ul: [
							'Con sonidos fabricados: un siseo baja más de 12 dB mientras una voz sintética conserva su nivel con 3 dB de margen, el retardo es el que dice la página, el orden de los efectos cuenta y encender, mover o ajustar un efecto no deja ningún escalón en el sonido.',
							'Aún sin probar: una voz real en una llamada real, Windows, macOS y los cables virtuales.'
						]
					}
				]
			}
		],
		questions: [
			['¿Cambia algo en la consola?', 'No. No se escribe nada en la consola y los canales en sí no cambian. El canal virtual solo existe en el ordenador, mientras OpenStentor funciona.'],
			['¿Funcionará en Discord y OBS?', 'En Linux, el micrófono aparece en ambos. En Windows y macOS hace falta un cable virtual. Una llamada real con él aún no se ha probado.'],
			['¿Por qué los pads y la música van «Tal cual»?', 'La reducción de ruido toma por ruido todo lo que no es una voz: la música y los sonidos se cortarían. Las teclas en «Tal cual» se añaden después de los efectos.'],
			['¿La reducción de ruido añade retardo?', 'Sí, 20 ms. La página lo dice, y lo que pasa al margen de los efectos espera lo mismo, así todo sigue sincronizado.']
		]
	},

	detect: {
		slug: 'rodecaster-no-detectada-linux',
		title: `Linux no reconoce la RØDECaster o no hay sonido`,
		seoTitle: `Linux no reconoce la RØDECaster o no hay sonido`,
		description: 'RODECaster Pro 2 que no aparece o no suena en Linux: qué comprobar con lsusb y wpctl y qué perfil y salida de audio elegir.',
		summary: 'Cinco comprobaciones, en orden, desde el puerto USB hasta la mesa de mezclas.',
		lead: `O el PC no ve la consola, o la ve pero no entra ni sale sonido. Empieza por el cable y avanza hasta la mesa. Todo lo que sigue viene de una sola consola, una ${COMPATIBLE} con el firmware 1.7.7, y de una instantánea de su grafo de PipeWire. Lo que no se ha probado se marca como tal.`,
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
					{ p: 'El ID del fabricante es siempre `19f7`. El ID del producto depende de los ajustes USB de la consola. Los ID posibles son:' },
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
					{ p: 'Si acabas de cambiar los ajustes USB, espera un momento: la consola sale del bus y vuelve con otro ID. Con cualquiera de los cuatro primeros ID, el PC ve la consola, y el cable y el puerto están bien. `19f7:0026` significa que el cable está en el puerto USB 2. Según RØDE, solo USB 1 ofrece el multipista y la transferencia de datos de la tarjeta, y USB 2 es una segunda tarjeta de sonido con dos entradas y dos salidas ([RØDE: conexiones USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Si `lsusb` no lista nada, el PC no ve la consola y el sistema de sonido no puede ayudar. Prueba con otro cable, otro puerto u otro PC. No se han probado cables defectuosos ni hubs USB.' }
				]
			},
			{
				id: 'card',
				title: '2. ¿El sistema de audio ve la tarjeta?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'En la consola usada aquí, la tarjeta se llama «RODECaster Pro II», usa el controlador `snd_usb_audio` y lleva el ID de su modo USB entre sus componentes (`USB19f7:0094`).' },
					{ p: 'Si `lsusb` lista la consola pero `wpctl status` no lista la tarjeta, de momento no se conoce la causa. Solo se ha probado PipeWire 1.6.12, en un único PC, y no PulseAudio solo, un PipeWire más antiguo u otra distribución. Si pides ayuda, incluye lo que imprimen `lsusb -d 19f7:` y `wpctl status`.' }
				]
			},
			{
				id: 'profile',
				title: '3. ¿La tarjeta está en un perfil que muestra los canales?',
				blocks: [
					{ p: 'La tarjeta tiene tres perfiles:' },
					{
						ul: [
							'`off`: la tarjeta existe, pero no reproduce ni graba nada.',
							'`HiFi`, llamado «RODECaster Pro II»: PipeWire muestra 6 salidas y 11 entradas para la consola, con el nombre de sus canales. Los nombres vienen del archivo de casos de uso de la tarjeta en la configuración ALSA del sistema.',
							'`pro-audio`, llamado «Pro Audio»: 2 salidas y 2 entradas. No se observaron sus puertos.'
						]
					},
					{ p: 'Elige el perfil en los ajustes de sonido de tu escritorio o en la pestaña Configuración de `pavucontrol`. Desde una terminal, `pactl set-card-profile` hace lo mismo: el nombre de la tarjeta se parece a `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, donde SERIAL es el número de serie de tu consola. Este comando no se ha probado con una tarjeta dejada en `off`.' },
					{ p: 'Si solo ves un dispositivo estéreo «Analog» o «Digital», puede que tu sistema aún no conozca el perfil de la consola. Actualízalo primero. Esto no ocurrió durante las pruebas.' }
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
					{ p: 'donde ID es el número que `wpctl status` muestra delante de la salida. Los nombres de la tabla vienen de la instantánea, pero nadie ha enviado todavía sonido a cada una de las seis salidas.' }
				]
			},
			{
				id: 'console',
				title: '5. ¿La consola deja pasar el sonido?',
				blocks: [
					{ p: 'El sonido que sale del PC llega a un canal del mezclador de la consola. Según RØDE, una Pro II asigna por defecto el canal 7 a USB 1, el canal 8 a USB 1 Chat y el canal 9 a USB 2. Comprueba en la pantalla de la consola que el canal exista con la entrada USB, que no esté silenciado y que la salida que escuchas (auriculares, monitor) lo reciba.' },
					{ p: 'Una salida puede llevar el Main Mix, un Mix-Minus o una mezcla Custom. El mix-minus está activado por defecto en USB Chat, USB 2 y CallMe: la fuente queda fuera de lo que se le devuelve, para que la persona a la que llamas no se oiga a sí misma. Por eso un canal puede parecer mudo sin que haya ningún fallo.' },
					{ p: 'Este paso es el mismo en cualquier PC, y las guías de RØDE lo explican ([canales y salidas](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Si la consola dejó de responder',
				blocks: [
					{ p: 'Si los faders y los botones dejaron de responder después de que un programa controlara la consola, es otro problema: se ha bloqueado. Mira [cómo evitar que la consola se bloquee](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Fuentes',
				blocks: [
					{
						ul: [
							'Los ID USB: las notas del proyecto sobre el protocolo (`docs/protocol/values.md`, «Models and USB ids»).',
							'Los nombres, los perfiles y los canales: una instantánea anonimizada del grafo de PipeWire de una Pro II (`pw-dump`), guardada con los archivos de prueba del proyecto (`crates/computer/tests/fixtures/dynamic.json`).',
							'Los valores predeterminados de la consola: las guías de usuario de RØDE, tal como las leyó el proyecto en diciembre de 2026 ([canales y salidas](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [conexiones USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [dispositivos virtuales](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: [el artículo de ayuda de RØDE sobre Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), según el cual ni el reconocimiento ni el funcionamiento están garantizados.'
						]
					}
				]
			}
		],
		questions: [
			['Mi RODECaster Pro 2 no aparece en Linux. ¿Por dónde empiezo?', 'Ejecuta `lsusb -d 19f7:`. Si muestra la consola, el PC la ve y el problema está en el sistema de audio o en la consola. Si no muestra nada, revisa primero el cable, el puerto y el PC.'],
			['`lsusb` muestra 19f7:0026. ¿Por qué nada funciona como esperaba?', 'El cable está en el puerto USB 2, que es solo una segunda tarjeta de sonido. Pásalo al puerto USB 1 para tener el multipista y los datos de la consola.'],
			['La consola aparece, pero no se escucha nada. ¿Qué hago?', 'Elige «RODECaster Pro II System» como salida de tu sistema y comprueba después en la consola que el canal USB 1 esté asignado, no esté silenciado y se envíe a la salida que escuchas.'],
			['¿Qué configuraciones se han probado?', 'Solo una: PipeWire 1.6.12 con una consola con el firmware 1.7.7. PulseAudio solo, un PipeWire más antiguo, otras distribuciones y los otros tres modos USB están por probar.'],
			['¿Es lo mismo que una consola bloqueada?', 'No. Una consola bloqueada deja de responder a sus propios botones, después de que un programa la haya controlado. Aquí los botones funcionan, pero el PC no ve la consola o no pasa sonido.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multipista-pipewire',
		title: 'Llevar un directo con OBS desde la consola',
		seoTitle: 'Llevar un directo con OBS desde la consola',
		description: 'Cambia de escena en OBS con los pads de una RODECaster Pro 2, pasa la vista previa al aire, ilumina la escena al aire y regula un volumen de OBS con un fader.',
		summary: 'Las escenas en los pads, el modo estudio con un pad Take, un tally y un fader que regula un volumen de OBS. Después, en Linux, cada fader en su pista.',
		lead: `Con ${NAME} 0.7.0, la ${COMPATIBLE} funciona como un pequeño mezclador de vídeo para OBS. Los pads son los botones de escena, un pad pasa la vista previa al aire, el pad de la escena en el aire se ilumina y un fader puede regular el volumen de una entrada de OBS. ${NAME} habla con el servidor WebSocket integrado en OBS desde la versión 28, así que no hay nada que instalar en OBS. La aplicación de RØDE no controla OBS. La última parte de esta página, para Linux, muestra cómo grabar cada fader en su propia pista.`,
		credit: `Escrito por Baptiste Gosselin para ${NAME} 0.7.0. Las peticiones enviadas a OBS se comprobaron con el protocolo de OBS 32.1.1. El control de OBS todavía no se ha probado con una consola real. La parte multipista se comprobó el 16 de diciembre de 2026 en una ${COMPATIBLE} con firmware 1.7.7 y PipeWire 1.6.12.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'server',
				title: '1. Activar el servidor WebSocket en OBS',
				blocks: [
					{ p: 'Necesitas OBS 28 o posterior. El servidor ya forma parte de OBS y está desactivado por defecto. Los nombres de los menús de abajo son los de OBS en inglés.' },
					{
						ol: [
							'En OBS, abre Tools y luego WebSocket Server Settings.',
							'Marca Enable WebSocket server. El puerto es 4455 mientras no lo cambies.',
							'Si OBS funciona en el ordenador donde usas OpenStentor, la contraseña es opcional. Si OBS funciona en otro ordenador, pon una.',
							'El botón Show Connect Info muestra la dirección y la contraseña, para copiarlas.'
						]
					},
					{ p: 'El protocolo está descrito en [la documentación de obs-websocket](https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md) (en inglés).' }
				]
			},
			{
				id: 'connect',
				title: '2. Decirle a OpenStentor dónde está OBS',
				blocks: [
					{
						ol: [
							'Abre la página OBS. En la pestaña Escenas y pads, la primera línea, «Controlar OBS», tiene un interruptor, apagado de forma predeterminada, y una tecla «Conexión».',
							'Pulsa «Conexión». En «Dirección de OBS», escribe la dirección como `host:port`, por ejemplo `192.168.1.20:4455`. Vacía, significa este ordenador, puerto 4455. Pulsa «Aplicar».',
							'En «Contraseña de OBS», escribe la contraseña del servidor si tiene una, y pulsa «Aplicar». Se guarda en un archivo que solo tú puedes leer, y nunca en un registro. «Olvidarla» la quita.',
							'Activa «Controlar OBS».'
						]
					},
					{ p: 'La página dice con palabras cómo va la conexión. Si OBS está cerrado, OpenStentor lo reintenta solo, tras 1, 2, 4 y 8 segundos y luego cada 15 segundos. Nunca espera a OBS, así que la interfaz no se queda parada.' }
				]
			},
			{
				id: 'scenes',
				title: '3. Elegir el banco y las escenas',
				blocks: [
					{ p: 'Si tus pads son pads de vídeo, ve al [paso 7](#video): este no te hace falta. Para los pads normales, activa «Escenas en los pads normales» y elige un banco de la consola y una escena para cada pad que quieras. Nada se asigna solo; «Rellenar en el orden de OBS» toma las primeras escenas, en el orden en que OBS las lista.' },
					{ p: 'Solo un pad de disparo puede hacerlo, porque solo un pad de disparo envía un mensaje al que OpenStentor puede responder. La página dice cuáles de los pads con una escena están vacíos y cuáles hacen otra cosa.' },
					{
						ul: [
							'«Convertir los pads vacíos en pads de disparo» crea un pad de disparo en cada hueco vacío que tiene una escena. Nunca cambia un pad que tiene un sonido o un efecto.',
							'Un pad recibe su escena en cuanto la eliges, y las asignaciones MIDI de los Ajustes se activan. Un pad que ya hace otra cosa se deja como está, y se nombra.',
							'La tecla «Probar» junto a un pad hace lo que hace el pad.'
						]
					},
					{ note: '«Convertir los pads vacíos en pads de disparo» escribe en la consola, como elegir el tipo de un pad vacío en la página Pads. Guarda antes tu configuración, como con cualquier cambio.' }
				]
			},
			{
				id: 'studio',
				title: '4. Modo estudio, pad Take y transición',
				blocks: [
					{ p: 'En modo estudio, OBS muestra una vista previa junto a la escena en el aire. Con el modo estudio activado, un pad de escena pone su escena en la vista previa y el pad Take pone la vista previa en el aire. Con él desactivado, un pad de escena pone su escena en el aire al instante.' },
					{
						ul: [
							'«Pad Take»: elige el pad que pone la vista previa en el aire. Fuera del modo estudio, OBS lo rechaza, y OpenStentor lo dice con palabras.',
							'«Transición»: Como en OBS, Corte o Fundido. «Como en OBS» no toca la transición que elegiste allí. Para un fundido, indica su duración en «Duración del fundido», en milisegundos.',
							'OpenStentor encuentra la transición por su tipo, así que los nombres de tus transiciones y el idioma de OBS no importan.'
						]
					}
				]
			},
			{
				id: 'tally',
				title: '5. Tally: ver la escena en el aire',
				blocks: [
					{ p: 'En la página, el pad de la escena en el aire tiene una lámpara roja, «En el aire», y el pad en vista previa una verde, «Vista previa».' },
					{ p: '«Iluminar los pads según la escena en el aire» hace lo mismo en la consola: el pad en el aire se pone rojo y el pad en vista previa verde. La consola no puede atenuar un pad, así que los demás conservan su color. Está desactivado de forma predeterminada. Los colores que tenían los pads vuelven cuando lo apagas, cuando OBS desaparece y cuando cierras OpenStentor, y en el siguiente arranque si OpenStentor se cerró a la fuerza.' }
				]
			},
			{
				id: 'fader',
				title: '6. Un fader que mueve el volumen de una entrada de OBS',
				blocks: [
					{ p: '«Volúmenes de OBS en los faders virtuales» vincula cada fader virtual de la consola a una entrada de OBS. Cuando mueves el fader, el volumen de esa entrada lo sigue, de -100 a +26 dB, el rango de OBS.' },
					{ p: 'Un fader físico nunca se mueve así, y no se escribe nada en la consola. No se envía nada en los primeros instantes tras conectarse la consola, así que leer los faders nunca mueve OBS.' }
				]
			},
			{
				id: 'video',
				title: '7. Pads de vídeo',
				blocks: [
					{ p: 'La consola tiene pads de vídeo (Camera, Scene, Media, Overlay, Control), hechos para una RØDECaster Video. Sin ella, «Los pads de vídeo controlan OBS» (desactivado de forma predeterminada) les da un sentido en OBS: las teclas Camera y Scene ponen en el aire la escena que elegiste, las teclas Media reinician o detienen una fuente multimedia, las teclas Overlay muestran u ocultan una fuente y las teclas Control hacen un fundido a negro, toman la vista previa o hacen un corte. No hay nada asignado hasta que elijas. «Tomar las escenas de OBS en su orden» lo hace por ti: Cámara 1 toma la primera escena, Cámara 2 la segunda.' },
					{
						ul: [
							'«Convertir el banco 8 en el banco de vídeo» convierte los pads vacíos del banco 8 en pads de vídeo. Un pad de otro tipo se deja como está.',
							'«Mostrar los nombres de OBS en la consola» renombra los pads de vídeo según su escena o su fuente, salvo los que nombraste tú.',
							'«Iluminar los pads de vídeo según la escena en el aire» los colorea como el tally. No está probado, porque los pads de vídeo no tienen un color de paleta propio.'
						]
					}
				]
			},
			{
				id: 'actions',
				title: '8. Otros pads para OBS',
				blocks: [
					{ p: 'En el editor de un pad, en «Controlar OBS», hay más que la escena:' },
					{
						table: {
							head: ['Acción del pad', 'Qué hace'],
							rows: [
								['Cambiar la escena de OBS', 'Pone una escena en el aire.'],
								['Iniciar o detener la grabación en OBS', 'El mismo pad inicia y luego detiene.'],
								['Iniciar o detener la emisión en OBS', 'El mismo pad inicia y luego detiene.'],
								['Mostrar u ocultar una fuente en OBS', 'En una escena que nombras. Mostrar, ocultar o alternar.'],
								['Silenciar o activar el sonido de una fuente en OBS', 'Una entrada de audio de OBS. Activar, desactivar o alternar.'],
								['Guardar el búfer de repetición de OBS', 'El búfer de repetición debe iniciarse antes en OBS.'],
								['Hacer una captura de pantalla en OBS', 'Un PNG de la escena en el aire, en tu carpeta Imágenes. OBS escribe el archivo, así que debe funcionar en este ordenador.'],
								['Iniciar o detener la cámara virtual de OBS', 'El mismo pad inicia y luego detiene.']
							]
						}
					},
					{ p: 'Para lanzar varias con una sola pulsación, haz una composición: la pestaña Composiciones de la página OBS ejecuta una lista de pasos (una escena de OBS, un mute, una mezcla, la grabación) desde un pad, un atajo o su propia línea.' }
				]
			},
			{
				id: 'dock',
				title: '9. Las escenas y los pads dentro de OBS',
				blocks: [
					{ p: 'Desde la 0.8.0, la aplicación da a OBS un panel estrecho que muestra las escenas, los pads del banco con sus colores, la grabadora de la consola y una tecla de silencio para cada canal. Llevas el programa sin salir de OBS.' },
					{
						ol: [
							'En la página OBS de la aplicación, activa «Panel en OBS» y pulsa «Copiar».',
							'En OBS, abre Paneles y después Paneles de navegador personalizados.',
							'Ponle un nombre al panel, pega la dirección y haz clic en Aplicar.'
						]
					},
					{ p: 'El panel solo responde en este ordenador y su dirección contiene una clave secreta: no la enseñes en directo. «Nueva dirección» la sustituye y corta los paneles abiertos. En Linux con Wayland, OBS no tiene paneles de navegador: pega la dirección en una ventana del navegador. Se ha probado en OBS 32.2 con la consola simulada, todavía no con una real.' }
				]
			},
			{
				id: 'trouble',
				title: 'Cuando algo no responde',
				blocks: [
					{
						table: {
							head: ['Lo que ves', 'Qué comprobar'],
							rows: [
								['La página dice que OBS no responde', 'OBS está cerrado, o su servidor está apagado (paso 1), o la dirección o el puerto son incorrectos. Otro ordenador puede necesitar que su cortafuegos deje pasar el puerto.'],
								['Se rechaza una contraseña', 'Escríbela de nuevo en «Contraseña de OBS». Dejarla vacía solo funciona si el servidor de OBS no tiene contraseña.'],
								['Una escena no existe', 'El nombre debe ser el que muestra OBS. Elígelo de la lista que el editor carga desde OBS en vez de escribirlo.'],
								['Se rechaza el pad Take', 'El modo estudio está desactivado en OBS.'],
								['Un pad no hace nada', 'No es un pad de disparo, las asignaciones MIDI están desactivadas, «Controlar OBS» está desactivado u OpenStentor no está funcionando. Solo funciona mientras OpenStentor funciona.'],
								['Los pads no se iluminan', '«Iluminar los pads según la escena en el aire» está desactivado, o estás en modo simple.']
							]
						}
					},
					{ p: 'Un problema se dice una sola vez. No se repite hasta que una petición haya funcionado o un ajuste haya cambiado.' }
				]
			},
			{
				id: 'checked',
				title: 'Qué se ha comprobado',
				blocks: [
					{
						ul: [
							'Las peticiones y las respuestas siguen el protocolo de OBS 32.1.1.',
							'Ninguna consola real ha controlado OBS todavía. Tampoco se han probado OBS en otro ordenador, OBS en Flatpak ni OpenStentor en Windows y macOS.',
							'Los pads de escena, el Take, el fundido y el tally aún deben verse en un directo real.'
						]
					}
				]
			},
			{
				id: 'console',
				title: 'Multipista en Linux: poner la consola en modo multipista',
				blocks: [
					{ p: 'Activa el multipista y elige la entrada USB 1 ampliada en los ajustes USB de la consola (Outputs, Multitrack, USB, según la guía de RØDE). La consola vuelve al bus USB con otro ID. Compruébalo:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Deberías ver `19f7:0094`, que es multipista activado, pre o post fader, con la entrada ampliada. La instantánea se hizo en este modo. No se han comparado pre fader y post fader. En los otros tres modos (`0037`, `0092`, `0078`), los dispositivos podrían tener otros nombres.' },
					{ p: 'RØDE documenta un flujo multipista de 16 canales para sus controladores en Windows y macOS: la mezcla, las cuatro entradas XLR o TRS, el Bluetooth, los pads y después USB Main, USB Chat y USB Secondary. Desde el firmware 1.7.3, las notas de versión de RØDE dicen que el multipista sigue la disposición de la mesa. Las entradas de abajo se observaron en PipeWire con el firmware 1.7.7, y su disposición es distinta de la de 16 canales.' }
				]
			},
			{
				id: 'inputs',
				title: 'Multipista en Linux: las diez entradas',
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
					{ p: 'Los nombres vienen de la configuración de la tarjeta. Falta comprobar, enviando una señal a un fader tras otro, que cada par lleva de verdad el fader del mismo nombre.' }
				]
			},
			{
				id: 'tracks',
				title: 'Multipista en Linux: grabarlas en OBS (aún no probado)',
				blocks: [
					{ note: 'OBS aún no se ha usado con esta consola en Linux, ni la versión nativa ni la de Flatpak. Los pasos de abajo deberían funcionar, pero nadie los ha probado.' },
					{
						ol: [
							'En OBS, añade una fuente de captura de audio por cada fader que quieras, toma su entrada de PipeWire y elígela por su nombre: «RODECaster Pro II Fader 1», y así sucesivamente.',
							'En los ajustes de audio de OBS, da una pista a cada fuente y elige grabar todas esas pistas. La documentación de OBS explica cómo.',
							'Configura OBS a 48 kHz, la frecuencia que indica la ficha técnica de RØDE para la consola (24 bits).',
							'Graba unos segundos con señal en un solo fader cada vez y comprueba que cada pista contenga solo ese fader.'
						]
					},
					{ p: 'Desde la 0.7.0 hay una forma más sencilla: activa «Ofrecer cada canal a otros programas» (página PC, pestaña Canales virtuales, al pie). Cada canal aparece entonces en OBS como un micrófono propio, con el nombre que tiene en la aplicación, por ejemplo `RØDECaster: Alice`, y no se mueve nada más. Está escrito, aún sin probar.' },
					{ p: 'RØDE tiene además una página sobre OBS y el multipista, escrita para la Duo y su controlador en Windows y macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Multipista: lo que no se ha probado',
				blocks: [
					{
						ul: [
							'El propio OBS, nativo o en Flatpak, y cualquier otro programa de grabación (Ardour, Audacity, Reaper).',
							'Los otros tres modos USB y la diferencia entre pre fader y post fader.',
							'Una señal en cada par de canales, un fader tras otro.',
							'Una versión de PipeWire distinta de la 1.6.12, PulseAudio solo y cualquier otra distribución.'
						]
					},
					{ p: 'En las pruebas, grabar sonido nunca bloqueó la consola. Pueden bloquearla los programas que la controlan: mira [cómo evitarlo](guide:linux#freeze). Si las entradas de arriba no aparecen, lee [la consola que no aparece o no suena](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Fuentes',
				blocks: [
					{
						ul: [
							'Los nombres, el perfil y los pares de canales: una instantánea anonimizada del grafo de PipeWire de una Pro II (`pw-dump`), guardada con los archivos de prueba del proyecto (`crates/computer/tests/fixtures/dynamic.json`). Se hizo en el modo `19f7:0094` con PipeWire 1.6.12.',
							'Los ID USB y los modos multipista: las notas del proyecto sobre el protocolo (`docs/protocol/values.md`).',
							'RØDE: la [guía de usuario de las conexiones USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), las [notas de versión del firmware](https://update.rode.com/notes/rcp2/) y la ficha técnica de la consola.'
						]
					}
				]
			},
		],
		questions: [
			['¿Puedo grabar cada fader de una RODECaster Pro 2 en una pista separada en OBS con Linux?', 'Debería funcionar, porque PipeWire muestra cada fader como una entrada estéreo propia y OBS puede tomarlas una a una. Estas entradas se observaron en una consola real, pero OBS aún no se ha probado.'],
			['¿Necesito el controlador de dispositivos virtuales de RØDE en Linux?', 'No, ese controlador es para Windows y macOS. En Linux las entradas son canales USB normales, que PipeWire encuentra solo.'],
			['¿Por qué no veo diez entradas?', 'Comprueba que `lsusb -d 19f7:` muestre `19f7:0094`, que es multipista activado con entrada ampliada, y que la tarjeta esté en su perfil `HiFi` ([las comprobaciones](guide:detect)). Los demás modos no se han observado.'],
			['¿Qué entrada es la mezcla completa?', '«RODECaster Pro II Main», la salida Main de la consola, en los canales USB 1 y 2.'],
			['¿Tengo que instalar algo en OBS?', 'No. OBS 28 y posteriores tienen el servidor WebSocket integrado. Solo hay que activarlo, en Tools, WebSocket Server Settings.'],
			['¿Puede OBS funcionar en otro ordenador?', 'La dirección acepta `host:port`, así que debería. Nadie lo ha probado todavía. Pon entonces una contraseña y deja pasar el puerto en el cortafuegos.'],
			['¿Por qué un pad no hace nada?', 'Solo un pad de disparo puede controlar OBS, y OpenStentor debe estar en marcha con «Controlar OBS» activado. [Las comprobaciones](#trouble) repasan las demás causas.'],
			['¿La aplicación de RØDE hace esto?', 'No. La aplicación de RØDE no controla OBS y no existe para Linux.']
		]
	},

	phone: {
		slug: 'controlar-la-consola-desde-el-movil',
		title: 'Controlar la consola desde el móvil o la tableta',
		seoTitle: 'Controlar la consola desde el móvil o la tableta',
		description: 'Mueve los faders, pulsa los pads y graba desde un móvil o una tableta de la misma red, con OpenStentor 0.7.0: activación, vinculación, seguridad.',
		summary: 'Una página para un móvil o una tableta de tu red: faders, silencios, pads y grabadora, tras vincular con un código de 6 cifras.',
		lead: `Con ${NAME} 0.7.0, un móvil o una tableta de la misma red puede abrir una página que mueve los faders, pulsa los pads e inicia la grabación de la ${COMPATIBLE}. No hay nada que instalar en el móvil, ni en Android ni en iOS. Está desactivado hasta que lo actives. La aplicación de RØDE no tiene una página así.`,
		credit: `Escrito por Baptiste Gosselin para ${NAME} 0.7.0, a partir de la documentación y el código del proyecto. La página todavía no se ha probado con una consola real.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'on',
				title: '1. Activarlo',
				blocks: [
					{ p: 'En Ajustes, bajo «Control remoto», activa «Control remoto desde un teléfono o una tableta». Los Ajustes muestran entonces la dirección de la página, que tiene este aspecto:' },
					{ code: 'http://192.168.1.20:9173/remote' },
					{ p: 'El número tras los dos puntos es el puerto, 9173 mientras no lo cambies en «Puerto del control remoto». Esta página se sirve en todas las direcciones del ordenador, porque el móvil es otro dispositivo. Todo lo demás de OpenStentor se queda en el ordenador.' }
				]
			},
			{
				id: 'pair',
				title: '2. Vincular el móvil',
				blocks: [
					{
						ol: [
							'En el móvil, abre esa dirección en el navegador.',
							'La página pide un código. Escribe el de 6 cifras que los Ajustes muestran en «Código de vinculación».',
							'El móvil queda vinculado. Guarda una clave en su navegador, así que no vuelves a escribir el código.'
						]
					},
					{ p: 'Un código sirve una sola vez, durante 10 minutos. Tras 5 intentos fallidos deja de servir y los Ajustes muestran uno nuevo. «Código nuevo» crea uno en cualquier momento.' }
				]
			},
			{
				id: 'page',
				title: 'Lo que ofrece la página',
				blocks: [
					{
						ul: [
							'La grabadora: iniciar, detener, un marcador y el tiempo.',
							'Los nueve faders: teclas de silencio y de escucha para cada uno, un deslizador en los virtuales y el nivel de los físicos, que se muestra y no se puede mover.',
							'Los pads del banco, con sus colores, con el banco anterior y el siguiente. Un pad que solo suena mientras se mantiene pulsado suena mientras tu dedo está encima.'
						]
					},
					{ p: 'La página sigue el aspecto claro u oscuro del móvil y habla el idioma de la aplicación. Valen las mismas reglas que en la aplicación: una tecla de la grabadora solo funciona en el estado adecuado.' }
				]
			},
			{
				id: 'safety',
				title: 'La seguridad, en palabras sencillas',
				blocks: [
					{
						ul: [
							'Solo un dispositivo de la misma red puede llegar a la página. No está hecha para internet: no abras el puerto en tu router.',
							'Un dispositivo debe estar vinculado con el código antes de poder hacer nada. Se pueden vincular hasta 16 dispositivos.',
							'El tráfico es HTTP simple. Cualquiera de la misma red puede leerlo. Usa una red de confianza, no un wifi público.',
							'El ordenador solo guarda una huella de cada clave, en un archivo que solo tú puedes leer.',
							'Un móvil vinculado solo puede hacer lo que muestra la página. No llega al resto de la interfaz de control de OpenStentor.'
						]
					},
					{ p: 'Para olvidar los móviles, pulsa «Olvidar los dispositivos vinculados» en los Ajustes. Los borra y cierra las páginas abiertas. Para parar todo, apaga el interruptor: ya nada escucha.' }
				]
			},
			{
				id: 'problems',
				title: 'Si la página no se abre',
				blocks: [
					{
						ul: [
							'OpenStentor debe estar en marcha, con el interruptor activado.',
							'El móvil debe estar en la misma red. Un wifi de invitados suele mantener sus dispositivos separados.',
							'Escribe la dirección exactamente como la muestran los Ajustes, con `http://` y no `https://`.',
							'Un cortafuegos del ordenador puede bloquear el puerto. Si los Ajustes dicen «Activado, sin escuchar», elige otro puerto en «Puerto del control remoto».'
						]
					}
				]
			}
		],
		questions: [
			['¿Necesito una aplicación en el móvil?', 'No. La página se abre en el navegador, en Android y en iOS.'],
			['¿Funciona fuera de casa?', 'No. Está hecha para un móvil de la misma red que el ordenador y no debe abrirse a internet.'],
			['¿Puede alguien de mi wifi tomar el control de la consola?', 'No sin el código, y un código sirve una sola vez. Pero el tráfico no está cifrado: alguien de la misma red podría leer lo que envía el móvil. Usa una red de confianza.'],
			['¿La aplicación de RØDE hace esto?', 'No. La aplicación de RØDE no tiene una página para móvil o tableta y no existe para Linux.']
		]
	},

	radio: {
		slug: 'emitir-la-consola-en-una-radio',
		title: 'Emitir la consola en una radio en línea',
		seoTitle: 'Emitir la consola en una radio en línea',
		description: 'Envía la mezcla de una RODECaster Pro 2 a Icecast, SHOUTcast o AzuraCast desde tu ordenador con OpenStentor 0.7.0: una dirección, una prueba y al aire.',
		summary: 'La mezcla de la consola enviada a Icecast, SHOUTcast o AzuraCast desde el ordenador: una dirección que pegar, una prueba y al aire.',
		lead: `Con ${NAME} 0.7.0, el ordenador envía la mezcla de la ${COMPATIBLE} a un servidor de radio: Icecast, SHOUTcast o una emisora AzuraCast. El sonido se lee por el cable USB, se codifica en el ordenador y se envía desde allí. Nada pasa por la nube de RØDE, nada se escribe en la consola y nada sale hasta que pulsas «Salir al aire». Está en la página Emisión, en la pestaña Radio.`,
		credit: `Escrito por Baptiste Gosselin para ${NAME} 0.7.0. El 18 de diciembre de 2026 las peticiones de la aplicación se enviaron a un servidor Icecast 2.4.4 real y la lectura de las emisoras de AzuraCast se comparó con la demo pública. SHOUTcast aún no se ha probado con un servidor real y todavía no se ha emitido ningún programa desde una consola real.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'need',
				title: 'Qué necesitas',
				blocks: [
					{
						ul: [
							'La consola conectada por USB, con su audio USB activado. La radio envía la mezcla principal de la consola o una mezcla hecha en el ordenador, como elijas.',
							'`ffmpeg` con el codificador del formato elegido: `libmp3lame` para MP3, `libopus` para Opus, `aac` para AAC. En Fedora, el paquete `ffmpeg-free` no tiene codificador MP3: usa el `ffmpeg` de RPM Fusion. Si falta, la página lo dice.',
							'Una contraseña de fuente: la del servidor Icecast o SHOUTcast, o la de una cuenta de DJ en AzuraCast.'
						]
					}
				]
			},
			{
				id: 'simple',
				title: '1. Indicar el servidor: pegar la dirección',
				blocks: [
					{
						ol: [
							'Abre Emisión y luego la pestaña Radio. Mientras no haya un servidor indicado, la página dice «Primero indica abajo el servidor de tu radio.»',
							'En los ajustes del servidor, en «¿Dónde emites?», elige AzuraCast, Icecast o SHOUTcast.',
							'Pega la dirección que te dio tu radio en «Pega la dirección que te dieron» y pulsa «Rellenar». Los campos se rellenan solos: el tipo, la dirección, el puerto, el punto de montaje, el usuario y la contraseña. Pulsa «Guardar».'
						]
					},
					{ code: 'icecast://source:contraseña@radio.ejemplo:8000/live\nshoutcast://radio.ejemplo:8000\nhttps://radio.ejemplo/public/mi_emisora' },
					{ p: 'La tercera forma, la dirección de una emisora AzuraCast, cambia los ajustes a AzuraCast. El formato predeterminado es MP3 a 128 kbit/s en estéreo: todos los servidores lo aceptan y todos los reproductores lo leen. Una vez guardado, el servidor es una línea de la lista «Servidores», con su estado y las teclas «Editar» y «Quitar».' }
				]
			},
			{
				id: 'air',
				title: '2. Probar y salir al aire',
				blocks: [
					{
						ol: [
							'En los ajustes del servidor, pulsa «Probar la conexión». La aplicación se conecta y se desconecta enseguida, sin emitir nada, y dice con palabras lo que respondió el servidor. En SHOUTcast también averigua si el servidor es de versión 1 o 2.',
							'Arriba de la pestaña, pulsa «Salir al aire». La línea superior de la página dice entonces «En el aire», con una tecla «Stop» que lo termina.',
							'Para terminar, pulsa «Stop». Cerrar OpenStentor también detiene la emisión.'
						]
					},
					{ p: 'El estado se dice con palabras: conectando, en directo desde hace 1:23 a 128 kbit/s, «Rechazado: contraseña incorrecta», «Rechazado: el punto de montaje ya está en uso» o «El servidor no responde. Nuevo intento en 8 s». Con varios servidores, «Salir al aire solo en …» pone solo uno al aire.' }
				]
			},
			{
				id: 'mix',
				title: '3. Elegir lo que se envía',
				blocks: [
					{ p: 'En «Mezcla», también en modo simple, la radio envía la mezcla principal de la consola. Puede enviar en su lugar una mezcla hecha en el ordenador, por ejemplo sin el canal de las llamadas y con la música un poco más baja: «Crear una mezcla para esto» crea una con el nombre de la radio y se la envía, y la [pestaña Mezclas](guide:network#mixes) sirve para ajustarla. Un nivel cambiado en el aire se sigue al instante, sin cortes. Todos los servidores de la lista reciben la misma mezcla.' },
					{ p: 'Un [canal virtual](guide:virtual) también puede ser la mezcla de la radio: tus micrófonos, limpios, sin los pads.' }
				]
			},
			{
				id: 'azuracast',
				title: '4. Con AzuraCast',
				blocks: [
					{
						ol: [
							'En AzuraCast, en tu cuenta, crea una clave de API. Pégala en «Clave de API de AzuraCast», con la «Dirección de AzuraCast» del panel. Se guarda en un archivo que solo tú puedes leer.',
							'Pulsa «Buscar mis emisoras», elige una emisora y luego el punto de montaje cuyo «Formato» quieres. La emisión toma su formato y su tasa de bits.',
							'En la emisora, abre Streamers/DJs y añade una cuenta. Escribe su nombre y su contraseña en «Nombre de la cuenta de DJ» y «Contraseña de DJ»: AzuraCast no deja que nadie vuelva a leer la contraseña de un DJ. La conexión va al puerto de DJ de la emisora.'
						]
					}
				]
			},
			{
				id: 'advanced',
				title: '5. En modo avanzado',
				blocks: [
					{
						ul: [
							'El «Formato de audio»: MP3, Opus o AAC, y la «Tasa de bits». Opus suena mejor con una tasa baja, pero solo Icecast lo acepta.',
							'«Añadir otro servidor»: varias radios a la vez. Para cada formato y cada tasa de bits corre una sola codificación, compartida por todos los destinos que la usan.',
							'«Mostrar el nombre del sonido que suena» deja que el nombre del sonido de la mesa de sonidos ocupe el lugar del «Nombre del programa» mientras suena. El «Nombre del programa», visible también en modo simple, se envía como tema en curso a los servidores que lo aceptan. Una emisión Opus no lleva título.',
							'«Salir al aire cuando la consola empiece a grabar», desactivado de forma predeterminada: la emisión empieza con la grabadora de la consola y se detiene con ella.'
						]
					}
				]
			},
			{
				id: 'breaks',
				title: 'Cuando se corta la conexión',
				blocks: [
					{ p: 'Un destino que pierde su servidor reintenta tras 2, 4, 8 y 16 segundos, y después cada 30 segundos. Una contraseña incorrecta o un formato rechazado no se reintentan: la página lo muestra y lo corriges tú. Si la consola desaparece o `ffmpeg` se detiene, todo se detiene y la página dice por qué.' }
				]
			},
			{
				id: 'safety',
				title: 'Contraseñas',
				blocks: [
					{
						ul: [
							'Las contraseñas y la clave de AzuraCast se guardan en archivos que solo tú puedes leer, nunca en un registro ni en un mensaje de error.',
							'La conexión con el servidor de radio no la cifra OpenStentor. Una contraseña enviada a un servidor a través de internet viaja en claro, salvo que llegues a él por un túnel. El puerto TLS de Icecast no es compatible.',
							'La clave de AzuraCast va a la dirección que indicaste: prefiere una dirección `https://`.'
						]
					}
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows y macOS',
				blocks: [
					{ p: 'La radio funciona igual en los tres sistemas: la consola se lee con PipeWire en Linux y con los dispositivos de sonido de la consola en Windows y macOS, escrito y todavía no probado allí. Si la consola funciona a 44,1 kHz, el codificador sigue su frecuencia. En macOS, la primera lectura espera el permiso para usar el micrófono.' }
				]
			},
			{
				id: 'checked',
				title: 'Qué se ha comprobado',
				blocks: [
					{
						ul: [
							'El 18 de diciembre de 2026, contra Icecast 2.4.4: una fuente que se conecta, un punto de montaje ya en uso rechazado, una contraseña incorrecta rechazada, el método antiguo de los servidores anteriores a la 2.4 y el título enviado.',
							'La lista de emisoras de AzuraCast, comparada con la de la demo pública.',
							'Aún sin probar: SHOUTcast 1 y 2 con un servidor real, un programa entero desde una consola real y la radio en Windows y macOS.'
						]
					}
				]
			}
		],
		questions: [
			['¿El sonido pasa por la nube de RØDE?', 'No. Se lee por el cable USB, se codifica en el ordenador y se envía directamente a tu servidor de radio.'],
			['¿Por qué falta MP3 en Fedora?', 'El paquete `ffmpeg-free` de Fedora no tiene codificador MP3. Instala el `ffmpeg` de RPM Fusion o elige Opus si tu servidor es un Icecast.'],
			['¿Puedo emitir en dos radios a la vez?', 'Sí, con «Añadir otro servidor», en modo avanzado. Dos servidores con el mismo formato y la misma tasa de bits cuestan una sola codificación.'],
			['¿Puedo dejar las llamadas fuera de la emisión?', 'Sí. Crea una [mezcla en el ordenador](guide:network#mixes) sin el canal de las llamadas y elígela luego en «Mezcla».']
		]
	},

	network: {
		slug: 'compartir-el-sonido-en-la-red-local',
		title: 'Compartir el sonido de la consola en tu red',
		seoTitle: 'Compartir el sonido de la consola en tu red',
		description: 'Escucha una RODECaster Pro 2 en un móvil, una tele o VLC de la misma red, o envíala a un control por RTSP o NDI, con OpenStentor 0.7.0.',
		summary: 'Un enlace de escucha para cada dispositivo de casa, una mezcla hecha para la ocasión y flujos de baja latencia para un control: RTP, RTSP, NDI.',
		lead: `Con ${NAME} 0.7.0, el ordenador comparte el sonido de la ${COMPATIBLE} con los demás dispositivos de la red: un móvil, una televisión, otro ordenador, un control. Todo está desactivado de forma predeterminada, nada sale a internet y nada se escribe en la consola. Está en la página Emisión, en la pestaña Red local: una línea por cada forma de escuchar, con su interruptor, lo que hace activarlo y para quién, su estado con palabras, su dirección y «Copiar la dirección».`,
		credit: `Escrito por Baptiste Gosselin para ${NAME} 0.7.0, a partir de la documentación y el código del proyecto. Nada de esta página se ha probado aún con una consola real, y la salida NDI no se ha probado en ninguna parte.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'listen',
				title: '1. Escuchar en un móvil o en VLC',
				blocks: [
					{
						ol: [
							'Abre Emisión, luego la pestaña Red local, y activa la línea «Escuchar en un navegador o en VLC».',
							'En esa línea pulsa «Ajustes» y elige la «Calidad»: Normal (MP3 a 128 kbit/s), Alta (MP3 a 320 kbit/s) o Sin pérdida (FLAC).',
							'Pulsa «Copiar la dirección» y ábrela en el otro dispositivo.'
						]
					},
					{ code: 'http://192.168.1.20:9174/listen' },
					{ p: 'Un navegador, VLC, mpv, Kodi o una televisión lo reproduce, con un segundo de retraso aproximadamente. Sin `/listen`, la dirección abre una página con un reproductor y los pasos para VLC y OBS. En OBS: añade una fuente de medios, desmarca Archivo local y pega la dirección. La línea dice cuántos escuchan: «Activado, 3 escuchando».' },
					{ p: 'MP3, Opus, AAC y FLAC necesitan `ffmpeg`; si falta, la página dice cómo instalarlo. La primera vez, Windows pregunta si deja pasar la aplicación: permite solo las redes privadas.' }
				]
			},
			{
				id: 'who',
				title: '2. Elegir quién puede escuchar',
				blocks: [
					{
						ul: [
							'De forma predeterminada, cualquiera en tu red: «Cualquiera en tu red». Una dirección de internet nunca recibe respuesta.',
							'«Enlace privado» añade una clave aleatoria a la dirección: sin ella no se oye nada. «Crear un enlace privado nuevo» hace otro, y la dirección antigua deja de funcionar.',
							'En modo avanzado: «Nombre de usuario y contraseña» y «Solo estas direcciones», una lista de direcciones o rangos.'
						]
					},
					{ p: 'Un rechazo nunca dice qué comprobación falló. La página del mando a distancia del móvil ofrece «Escuchar la mezcla» solo cuando la escucha no tiene clave, ni contraseña, ni lista.' }
				]
			},
			{
				id: 'mixes',
				title: '3. Enviar una mezcla hecha en el ordenador',
				blocks: [
					{ p: 'Lo que sale no tiene por qué ser la mezcla de la consola. La pestaña Mezclas de la página Emisión hace mezclas aparte a partir de los canales del multipista, para enviar exactamente lo necesario y dejar canales fuera. No es la página Mezclas de la consola: ahí no se escribe nada.' },
					{
						ol: [
							'En la pestaña Mezclas, pulsa «Añadir una mezcla» y dale un «Nombre», por ejemplo «Radio».',
							'La mesa tiene una tira por cada canal de la consola, con el nombre que tiene en la aplicación. La tecla de una tira está encendida mientras el canal está en la mezcla; pulsarla saca el canal o lo vuelve a poner. Mueve su fader para el nivel; un medidor sigue a cada canal y a la mezcla.',
							'En los ajustes de una salida, elige la mezcla en «Mezcla». «Crear una mezcla para esto» hace las dos cosas a la vez: crea una mezcla con el nombre de la salida y se la envía.'
						]
					},
					{ p: 'En modo avanzado cada tira tiene además un panorama, y la mezcla tiene los efectos de un canal (ganancia, graves, medios y agudos, filtro paso alto, compresor), un «Retardo (ms)», una «Salida» mono o estéreo y un «Limitador» a -1 dBFS, que conviene dejar activado. «Escuchar aquí» reproduce la mezcla en este ordenador (Linux): los micrófonos están dentro, así que ponte auriculares. Un nivel que se mueve se sigue en unos diez milisegundos, sin cortar la salida. Solo cambiar entre mono y estéreo, o borrar la mezcla, reinicia lo que la envía.' }
				]
			},
			{
				id: 'channels',
				title: '4. En modo avanzado: enviar varios canales',
				blocks: [
					{ p: '«Qué se envía» también ofrece «Mezcla principal y faders 1 a 8» u «Otra lista de canales», escrita con comas: `main,fader-1,fader-2`. Cuántos canales pasan depende de la salida:' },
					{
						table: {
							head: ['Salida', 'Canales'],
							rows: [
								['Escucha en MP3 o AAC', '2 como máximo'],
								['Escucha en Opus o FLAC', '8 como máximo'],
								['Escucha en WAV', 'Tantos como la lista'],
								['Flujo de baja latencia', '64 como máximo, 8 recomendados para receptores AES67'],
								['RTSP y NDI', 'Tantos como la lista']
							]
						}
					},
					{ p: 'Los nombres de los canales se escriben en la descripción del flujo, pero la mayoría de los reproductores los ignoran.' }
				]
			},
			{
				id: 'rtp',
				title: '5. Un flujo de baja latencia para VLC y PipeWire',
				blocks: [
					{ p: 'La línea «Baja latencia para VLC y Linux» envía el sonido sin comprimir a un grupo multicast, unos 100 ms por detrás de la consola, y lo anuncia cada 5 segundos. PipeWire lo encuentra en otro ordenador que escucha esos anuncios.' },
					{ p: 'VLC no puede abrir este flujo desde una dirección `rtp://`. Tres formas, que se muestran en la línea mientras funciona:' },
					{
						ul: [
							'En VLC: Lista de reproducción, Red local, Flujos de red (SAP).',
							'«Guardar un archivo para VLC» escribe `OpenStentor.sdp` en tu carpeta Descargas. En VLC: Medio, Abrir archivo, elígelo.',
							'Cuando «Escuchar en un navegador o en VLC» también está activado, «Abrir en VLC» es una dirección para pegar en Abrir flujo de red. Tiene la misma protección que las demás direcciones HTTP.'
						]
					},
					{ note: 'Un flujo multicast no se puede proteger: toda la red puede recibirlo. En los ajustes de la línea, «Un solo equipo (privado)» lo envía a una única dirección y no lo anuncia.' }
				]
			},
			{
				id: 'rtsp',
				title: '6. Un flujo RTSP para un control',
				blocks: [
					{ p: 'La línea «Para VLC y OBS» da una dirección que VLC, ffplay y la fuente de medios de OBS (Archivo local desmarcado) pueden abrir. El sonido va sin comprimir, llega unos 100 ms después de la consola y pueden escuchar 8 reproductores a la vez, 64 como máximo. En modo avanzado se pueden cambiar el puerto y la ruta.' },
					{ code: 'rtsp://192.168.1.20:8554/mix' },
					{ p: 'Cuando la red bloquea UDP, pide TCP al reproductor, por ejemplo `vlc --rtsp-tcp rtsp://192.168.1.20:8554/mix`. «Solo estas direcciones» y «Nombre de usuario y contraseña» protegen también RTSP, pero la contraseña viaja allí en claro y no hay enlace privado para él.' }
				]
			},
			{
				id: 'ndi',
				title: '7. Sonido NDI® para un control (aún sin probar)',
				blocks: [
					{ p: 'La línea «Para programas de vídeo» hace aparecer la consola en los programas NDI de la red: OBS con su complemento NDI, vMix, NDI Studio Monitor. La fuente lleva el nombre del ordenador seguido del «Nombre de la fuente NDI» que eliges en modo avanzado, por ejemplo «STUDIO (OpenStentor)».' },
					{
						ul: [
							'Necesita GStreamer, su complemento NDI (`gst-plugin-ndi` en algunas distribuciones) y el entorno de ejecución de NDI, instalado desde ndi.video. OpenStentor nunca incluye la biblioteca de NDI.',
							'Cuando falta una pieza, la página dice cuál y el interruptor sigue apagado.',
							'NDI no se puede proteger con contraseña.'
						]
					},
					{ note: 'Esta salida se escribió a partir de la documentación del complemento de GStreamer, sin un complemento NDI con el que probarla. NDI® es una marca registrada de Vizrt NDI AB.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows y macOS',
				blocks: [
					{ p: 'En Linux, y en BSD con PipeWire, todo funciona. En Windows y macOS la consola se lee con sus dispositivos de sonido, un solo flujo que comparten todas las salidas: escrito y todavía no probado allí. Las salidas de red, las mezclas hechas en el ordenador y el intercomunicador necesitan la consola a 48 kHz y lo dicen cuando funciona a 44,1 kHz. En macOS, la primera lectura espera el permiso para usar el micrófono. «Escuchar aquí» por ahora solo existe en Linux.' }
				]
			},
			{
				id: 'checked',
				title: 'Qué se ha comprobado',
				blocks: [
					{
						ul: [
							'Nada de esta página ha funcionado aún con una consola real.',
							'Queda por ver con reproductores reales: los campos RTSP en VLC, ffplay y OBS, el anuncio leído por VLC y el archivo para VLC, los ajustes de `ffmpeg` de cada formato y la salida NDI con un complemento real.'
						]
					}
				]
			}
		],
		questions: [
			['¿Necesito una aplicación en el móvil?', 'No. La dirección se abre en el navegador, en Android y en iOS.'],
			['¿El sonido sale a internet?', 'No. Todo queda en la red local. No abras estos puertos en tu router.'],
			['¿Cuánto retraso debo esperar?', 'Alrededor de un segundo al escuchar en un navegador, unos 100 ms con el flujo de baja latencia, RTSP y NDI, y una veintena de milisegundos con [el intercomunicador](guide:intercom).'],
			['¿Puedo dejar un canal fuera de lo que se envía?', 'Sí. Crea una [mezcla en el ordenador](#mixes) sin ese canal y elígela luego en «Mezcla».']
		]
	},

	intercom: {
		slug: 'intercomunicador-con-un-control',
		title: 'Hablar con el control mediante un intercomunicador',
		seoTitle: 'Hablar con el control mediante un intercomunicador',
		description: 'Habla con un control o con otro ordenador desde una RODECaster Pro 2, en los dos sentidos, por VBAN con OpenStentor 0.7.0: Voicemeeter o una app de móvil.',
		summary: 'El sonido de la consola hacia un control y la voz del control en un canal de la consola, a una veintena de milisegundos, por VBAN.',
		lead: `Con ${NAME} 0.7.0, la ${COMPATIBLE} y un control hablan en los dos sentidos por la red local, a una veintena de milisegundos. El intercomunicador usa VBAN, el protocolo de Voicemeeter y de sus apps de móvil, y también funciona entre dos ordenadores que tengan ${NAME}. Está en la página Emisión, en la pestaña Red local, con dos líneas: «Hablar con alguien en otra habitación» y «Oír a alguien en otra habitación».`,
		credit: `Escrito por Baptiste Gosselin para ${NAME} 0.7.0. La cabecera VBAN se comparó el 18 de diciembre de 2026 con la especificación de VB-Audio, revisión 13. Hablar con Voicemeeter y con las apps VBAN aún no se ha probado, ni tampoco el intercomunicador con una consola real.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'send',
				title: '1. Enviar el sonido al control',
				blocks: [
					{
						ol: [
							'Abre Emisión, luego la pestaña Red local, y busca la línea «Hablar con alguien en otra habitación».',
							'En esa línea pulsa «Ajustes» y escribe la «Dirección del otro equipo». No se envía nada mientras no haya dirección, y una dirección de internet se rechaza.',
							'Activa la línea. Su estado dice adónde envía: «Activado, envía a …».'
						]
					},
					{ p: 'En modo avanzado, da un «Nombre del flujo» de 1 a 16 caracteres: el otro lado debe esperar el mismo nombre. «Qué se envía» es por defecto la mezcla estéreo. Puede ser una lista de canales o una [mezcla hecha en el ordenador](guide:network#mixes), por ejemplo un retorno para el control sin la música.' }
				]
			},
			{
				id: 'receive',
				title: '2. Oír al control en la consola',
				blocks: [
					{
						ol: [
							'En la línea «Oír a alguien en otra habitación», pulsa «Ajustes» y elige el «Canal de la consola»: Chat de forma predeterminada. La voz del control tiene entonces su propio fader en la consola.',
							'«Aceptar desde estas direcciones»: vacío, solo se acepta la dirección escrita en la otra línea.',
							'Activa la línea. Muestra el nivel de lo que llega: «Activado, nivel … dB» o «Activado, esperando sonido».'
						]
					},
					{ p: 'En modo avanzado, «Nombre de la transmisión a reproducir» es el que envía el control, y si el sonido cruje puedes subir el «Búfer (ms)»: 20 por defecto, de 5 a 500. Solo se reproduce a 48 kHz, y la reproducción se cierra sola tras un segundo sin que llegue nada. En Linux nunca cambia la salida predeterminada ni otro flujo.' }
				]
			},
			{
				id: 'other',
				title: '3. Al otro lado',
				blocks: [
					{
						ul: [
							'Con Voicemeeter, en Windows: en su ventana VBAN, un flujo de entrada con la dirección de este ordenador y el nombre que envías, y un flujo de salida hacia este ordenador, con el nombre que reproduces, a 48 kHz.',
							'Con una app VBAN de móvil: los mismos dos nombres y las mismas dos direcciones.',
							'Con otro ordenador que tenga OpenStentor: los mismos ajustes, con los nombres cruzados.'
						]
					}
				]
			},
			{
				id: 'protect',
				title: 'Qué protege el intercomunicador',
				blocks: [
					{ p: 'VBAN no tiene contraseña ni cifrado. La lista de direcciones aceptadas y el nombre del flujo son la única protección, y la dirección de un emisor se puede falsificar en una red local: mantén el intercomunicador en una red de confianza.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows y macOS',
				blocks: [
					{ p: 'En Linux la voz se reproduce en la consola con `pw-cat`. En Windows y macOS se reproduce en la salida de sonido de la consola cuyo nombre lleva el nombre del canal (Chat, System, Game, Music, Virtual A, Virtual B); si ninguna coincide, la página enumera las salidas que ve. Ambos están escritos, sin probar allí, y necesitan la consola a 48 kHz.' }
				]
			},
			{
				id: 'checked',
				title: 'Qué se ha comprobado',
				blocks: [
					{
						ul: [
							'La cabecera de los paquetes, comparada con la revisión 13 de la especificación VBAN: 28 bytes, las frecuencias de muestreo en el orden de la especificación, 256 muestras y 1436 bytes por paquete como máximo, puerto 6980.',
							'Aún sin probar: Voicemeeter, las apps de móvil y el intercomunicador con una consola real.'
						]
					}
				]
			}
		],
		questions: [
			['¿Cuánto retraso debo esperar?', 'Una veintena de milisegundos en una red local, más el búfer que elijas.'],
			['¿Necesito Voicemeeter?', 'No. Sirve cualquier software VBAN, una app de móvil u otro ordenador que tenga OpenStentor.'],
			['¿Puedo usarlo a través de internet?', 'No. Una dirección de internet se rechaza, y VBAN no tiene ni contraseña ni cifrado.'],
			['¿Por qué cruje la voz del control?', 'La red no da abasto. En modo avanzado, sube el «Búfer (ms)», por ejemplo a 40.']
		]
	},

	guest: {
		slug: 'recibir-un-invitado-a-distancia',
		title: 'Recibir a un invitado a distancia',
		seoTitle: 'Recibir a un invitado a distancia',
		description: 'Pon a un invitado a distancia en una RODECaster Pro 2 con un enlace de VDO.Ninja, o con Discord o Zoom, sin cuenta, con OpenStentor 0.7.0. Paso a paso.',
		summary: 'Un enlace para el invitado, su voz en el canal Chat y un retorno donde oye a todos menos a sí mismo. Con VDO.Ninja o tu propia app de llamadas.',
		lead: `Con ${NAME} 0.7.0, un invitado se une desde su navegador con un simple enlace, sin cuenta y sin instalar nada, y su voz llega al canal Chat de la consola. La pestaña Invitados de la página Emisión hace el enlace con VDO.Ninja, un servicio libre y de código abierto, o te deja usar la app de llamadas que prefieras. No se usan ni CallMe ni la nube de RØDE.`,
		credit: `Escrito por Baptiste Gosselin para ${NAME} 0.7.0, a partir de la documentación y el código del proyecto. Los enlaces siguen la documentación de VDO.Ninja. La pestaña aún no se ha probado con una consola real.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'invite',
				title: '1. Enviarle un enlace',
				blocks: [
					{
						ol: [
							'Abre Emisión, luego la pestaña Invitados, y pulsa «Invitar a un invitado». Se crea una sala con un nombre aleatorio de 20 caracteres.',
							'Copia el «Enlace para tu invitado» con «Copiar» y envíalo en un mensaje. «Enlace copiado» lo confirma.',
							'Tu propio enlace se abre en tu navegador. Permite su micrófono.'
						]
					},
					{ p: 'El invitado solo necesita el enlace: sin cuenta, nada que instalar. No hay código QR.' }
				]
			},
			{
				id: 'console',
				title: '2. Enviar la llamada a la consola',
				blocks: [
					{
						ol: [
							'En cuanto tu navegador reproduce sonido, aparece bajo «Enviar la llamada a la consola». Si varios navegadores lo hacen, elige el que tiene tu enlace.',
							'Pulsa «Usar para la llamada».',
							'Al final, pulsa «Stop»: lo que se había sustituido vuelve.'
						]
					},
					{ p: 'El navegador suena entonces en el canal Chat, y el invitado se oye en la consola como cualquier otra voz. Escucha el retorno USB 1 chat, que contiene todo menos al invitado: oye a todos menos a sí mismo. Ninguna otra aplicación se mueve.' },
					{ note: 'La consola debe estar en modo multipista dinámico, como para el resto del enrutado del sonido. La pestaña Comprobaciones de la página PC dice cómo.' }
				]
			},
			{
				id: 'own',
				title: 'Con tu propia app de llamadas',
				blocks: [
					{ p: '«Llamarle con tu propia aplicación» enumera las aplicaciones que tienen sonido: Discord, Zoom, Jitsi o un teléfono conectado por Bluetooth. Elige la tuya y pulsa «Usar para la llamada». OpenStentor solo hace el enrutado de arriba; la llamada se queda en la aplicación.' }
				]
			},
			{
				id: 'terminal',
				title: 'Desde un terminal',
				blocks: [
					{ code: 'openstentor guest invite\nopenstentor guest invite --no-open' },
					{ p: 'El primer comando muestra el enlace del invitado, luego el tuyo, y abre el tuyo. El segundo solo los muestra.' }
				]
			},
			{
				id: 'privacy',
				title: 'Lo que sigue siendo privado',
				blocks: [
					{
						ul: [
							'Las voces van de navegador a navegador. Los servidores de VDO.Ninja ayudan a los dos navegadores a encontrarse y retransmiten el sonido cuando no hay camino directo.',
							'El nombre de la sala es el único secreto: quien tenga el enlace puede entrar. Dáselo solo a tu invitado y pulsa «Nueva sala» para cambiarlo.',
							'No se usa ni CallMe, ni la nube de RØDE, ni ningún registro.'
						]
					}
				]
			},
			{
				id: 'checked',
				title: 'Qué se ha comprobado',
				blocks: [
					{
						ul: [
							'Los parámetros de los enlaces (`room`, `director`, `showdirector`, `audioonly`, `novideo`) son los que documenta VDO.Ninja.',
							'Aún sin probar: la pestaña con una consola real, el enrutado a Chat y USB 1 chat y una llamada entera.'
						]
					}
				]
			}
		],
		questions: [
			['¿El invitado tiene que instalar algo?', 'No. Bastan un navegador reciente y el enlace.'],
			['¿Necesito una cuenta de VDO.Ninja?', 'No. VDO.Ninja no pide cuenta, ni a ti ni al invitado.'],
			['¿Por qué oye eco el invitado?', 'Su navegador no escucha USB 1 chat. «Usar para la llamada» lo ajusta para la aplicación elegida; comprueba que sea el navegador que tiene tu enlace.'],
			['¿Puedo usar Discord en su lugar?', 'Sí. Elige Discord en «Llamarle con tu propia aplicación»: la voz llega a Chat de la misma manera.']
		]
	},
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guías de la RØDECaster Pro II en Linux' };
