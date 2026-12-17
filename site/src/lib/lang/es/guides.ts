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
							'También puede reproducir una grabación copiada y exportar pistas en FLAC o MP3 con ffmpeg.'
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
		modified: '2026-12-17',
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
					{ p: 'La página PC tiene una columna por cada salida de la consola, del color de su fader. Cada aplicación abierta tiene allí un recuadro, con su volumen y su mute. Arrastra el recuadro a otra columna o usa su menú. Con «Siempre aquí», la aplicación volverá al mismo fader la próxima vez. Si una aplicación insiste en su propio dispositivo, su recuadro lo dice e indica qué ajuste cambiar.' },
					{ note: `Aún no se ha comprobado el movimiento de una aplicación con una ${COMPATIBLE} real. OpenStentor no mueve nada hasta que se lo pides.` }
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
		title: 'Graba cada fader en una pista separada en OBS',
		seoTitle: 'Graba cada fader en una pista separada en OBS',
		description: 'Graba cada fader de una RODECaster Pro 2 en su propia pista en OBS, en Linux con PipeWire: el modo USB que elegir y las diez entradas de la consola.',
		summary: 'Las diez entradas estéreo de la consola en PipeWire y cómo llevarlas a OBS. La parte de OBS aún no se ha probado.',
		lead: `En Windows y macOS, el controlador de RØDE entrega a OBS cada fader de la ${COMPATIBLE} como una entrada propia. En Linux lo hace PipeWire, sin controlador: cada fader es una entrada estéreo. Los nombres y los canales USB que se indican aquí se observaron en una consola real, pero OBS aún no se ha probado con ellos.`,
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
					{ p: 'Deberías ver `19f7:0094`, que es multipista activado, pre o post fader, con la entrada ampliada. La instantánea se hizo en este modo. No se han comparado pre fader y post fader. En los otros tres modos (`0037`, `0092`, `0078`), los dispositivos podrían tener otros nombres.' },
					{ p: 'RØDE documenta un flujo multipista de 16 canales para sus controladores en Windows y macOS: la mezcla, las cuatro entradas XLR o TRS, el Bluetooth, los pads y después USB Main, USB Chat y USB Secondary. Desde el firmware 1.7.3, las notas de versión de RØDE dicen que el multipista sigue la disposición de la mesa. Las entradas de abajo se observaron en PipeWire con el firmware 1.7.7, y su disposición es distinta de la de 16 canales.' }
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
					{ p: 'Los nombres vienen de la configuración de la tarjeta. Falta comprobar, enviando una señal a un fader tras otro, que cada par lleva de verdad el fader del mismo nombre.' }
				]
			},
			{
				id: 'obs',
				title: '3. En OBS (aún sin probar)',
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
					{ p: 'RØDE tiene además una página sobre OBS y el multipista, escrita para la Duo y su controlador en Windows y macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Lo que no se ha probado',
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
			}
		],
		questions: [
			['¿Puedo grabar cada fader de una RODECaster Pro 2 en una pista separada en OBS con Linux?', 'Debería funcionar, porque PipeWire muestra cada fader como una entrada estéreo propia y OBS puede tomarlas una a una. Estas entradas se observaron en una consola real, pero OBS aún no se ha probado.'],
			['¿Necesito el controlador de dispositivos virtuales de RØDE en Linux?', 'No, ese controlador es para Windows y macOS. En Linux las entradas son canales USB normales, que PipeWire encuentra solo.'],
			['¿Por qué no veo diez entradas?', 'Comprueba que `lsusb -d 19f7:` muestre `19f7:0094`, que es multipista activado con entrada ampliada, y que la tarjeta esté en su perfil `HiFi` ([las comprobaciones](guide:detect)). Los demás modos no se han observado.'],
			['¿Qué entrada es la mezcla completa?', '«RODECaster Pro II Main», la salida Main de la consola, en los canales USB 1 y 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guías de la RØDECaster Pro II en Linux' };
