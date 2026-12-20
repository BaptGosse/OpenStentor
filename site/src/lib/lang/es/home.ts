import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: software libre para la ${COMPATIBLE}`,
	description: `Aplicación libre y gratuita para controlar la ${COMPATIBLE} desde Linux: micrófonos, faders, mezclas, pads, grabaciones. Windows y macOS: aún en pruebas.`,
	note: 'Proyecto independiente, no afiliado a RØDE.',
	pictured: `${COMPATIBLE}, de RØDE`,
	plain: `${NAME} es una aplicación libre y gratuita para controlar tu ${COMPATIBLE}.`,
	console: 'Consola simulada',
	screen: `La página de un canal en ${NAME}: un gran control de ganancia en 39 dB, rodeado por el nivel de la voz, y después la fuente, el micrófono y el preset de voz.`,
	film: { skip: 'Saltar la animación', again: 'Ver la animación otra vez' },
	controls: { record: 'Grabar', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { title: 'Suena\na buen plan.', text: `Aplicación libre y gratuita para la ${COMPATIBLE}` },
		voice: {
			title: 'Configura tu micrófono',
			text: `Elige el modelo de tu micrófono y habla: ${NAME} te sugiere una ganancia. El interruptor de 48 V, los filtros y el compresor están en la misma página, con los nombres que usa la consola.`
		},
		faders: {
			title: 'Mueve los faders desde cualquier lado',
			text: 'Mueve un fader en la consola y se mueve también en la pantalla. Muévelo en la pantalla y el sonido lo sigue. Los tres faders virtuales aparecen junto a los seis reales.'
		},
		mixes: {
			title: 'Elige qué oye cada persona',
			text: 'Auriculares, altavoces, stream, llamadas: cada salida tiene su propia mezcla. Si un invitado oye el eco de su propia voz, quítasela de lo que recibe de vuelta.'
		},
		pads: {
			title: '64 pads por llenar',
			text: `Elige un archivo de tu PC, recórtalo y ponle un color al pad. MP3, FLAC u otro, ${NAME} lo convierte para la consola.`
		},
		obs: {
			title: 'Maneja OBS desde la consola',
			text: 'Un pad pone una escena en el aire y sigue encendido mientras se ve. Otro inicia el directo o la grabación, y un fader ajusta el volumen de una fuente de OBS.'
		},
		everywhere: {
			title: 'Lleva el sonido de la consola a todas partes',
			text: 'A una radio en línea o a cualquier aparato de casa, con la mezcla de la consola o la tuya.'
		},
		guests: {
			title: 'Haz entrar a un invitado con un enlace',
			text: 'Lo abre en su navegador, sin cuenta y sin instalar nada, y su voz llega a un fader. La sala de control te responde por el intercomunicador.'
		},
		record: {
			title: 'Copia tus grabaciones sin sacar la tarjeta',
			text: 'Empieza a grabar desde el PC o desde la consola y copia los archivos por el cable USB.'
		},
		app: {
			title: 'Una página por canal',
			text: 'El modo simple muestra la ganancia, el micrófono y un preajuste. El modo avanzado añade el ecualizador, el compresor y todo lo demás.'
		},
		setup: {
			title: 'Toda la consola en un archivo',
			text: 'Cuando los canales, las mezclas y los pads estén como quieres, guárdalo todo. Más adelante puedes compararlo o recuperarlo. Las contraseñas se quedan fuera, salvo que las pidas.'
		},
		apps: {
			title: 'Baja el juego, no a tus amigos.',
			text: `En Linux, cada aplicación puede tener su propio fader: la música en uno y Discord en otro.`
		},
		download: { title: `Descarga ${NAME}`, text: '' }
	},
	obs: { scenes: ['Cámara', 'Juego', 'Pantalla', 'Pausa'], live: 'En el aire' },
	everywhere: {
		places: [
			['Radio en línea', 'Icecast, SHOUTcast, AzuraCast'],
			['Red local', 'VLC, VBAN, RTSP, NDI®'],
			['Teléfono', 'un enlace que se abre en el navegador'],
			['OBS', 'cada canal en su pista, con su nombre']
		],
		notice: 'NDI® es una marca registrada de Vizrt NDI AB.',
		guides: 'Guías paso a paso'
	},
	channels: ['Voz', 'Invitado', 'Web', 'Chat', 'Juego', 'Música']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Descargar', soon: 'Próximamente', file: 'Descargar para {name}' },
	title: 'El archivo para tu sistema',
	text: 'No hace falta crear una cuenta y tu configuración se queda en tu PC.',
	soonPrivate: 'Los primeros paquetes están en preparación. El código fuente se publicará con la primera versión.',
	soonText: `Los primeros paquetes están en preparación. Mientras tanto, puedes compilar ${NAME} desde su código fuente.`,
	unknownText: 'GitHub no respondió cuando se generó esta página, así que falta la lista de archivos.',
	beta: 'Esta es una beta y hasta ahora se ha probado poco en una consola real. No la uses por primera vez durante un directo y guarda antes tu configuración.',
	betaShort: 'Versión beta',
	system: 'Sistema',
	family: 'Distribución',
	bsd: 'Qué BSD',
	processor: 'Procesador',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS', bsd: 'BSD' },
	families: { debian: 'Debian, Ubuntu', fedora: 'Fedora', rhel: 'RHEL, AlmaLinux, Rocky', suse: 'openSUSE', arch: 'Arch', alpine: 'Alpine, postmarketOS', void: 'Void', slackware: 'Slackware', nix: 'NixOS, Nix', other: 'Otra' },
	bsds: { freebsd14: 'FreeBSD 14', freebsd15: 'FreeBSD 15', openbsd: 'OpenBSD', netbsd: 'NetBSD', dragonfly: 'DragonFly BSD' },
	distribution: 'Tu distribución',
	distributionHint: 'Escribe su nombre, por ejemplo Ubuntu o Bazzite',
	needsFrom: 'Versión mínima: {base} {from}.',
	install: { title: 'Instalar el archivo', text: 'Ejecuta esto en la carpeta donde guardaste el archivo. Instala el archivo y lo que necesita, y no se actualiza solo.' },
	nix: { title: 'Con Nix', text: 'No hay archivo que descargar: Nix compila el programa a partir del código fuente del proyecto. La guía muestra el módulo de NixOS, que también instala la regla de acceso y la protección contra el bloqueo.' },
	more: 'Otros archivos para este equipo:',
	processors: { 'x86-64': 'Intel o AMD, 64 bits', arm64: 'ARM, 64 bits', armv7: 'ARM, 32 bits', riscv64: 'RISC-V', x86: 'Intel o AMD, 32 bits' },
	preparing: 'El archivo para {name} está en preparación.',
	repository: { title: 'Con tu gestor de paquetes', text: `Es la forma recomendada. Estos comandos añaden el repositorio firmado de packages.baptgosse.eu, que también ofrece otros programas, e instalan una versión ya compilada. Las actualizaciones llegan después junto con las de tu sistema.` },
	setup: 'Un solo archivo para todos los procesadores',
	portable: { exe: 'Programa portátil', exeText: 'Un solo archivo para una memoria USB o un ordenador donde no se puede instalar. Guarda sus ajustes a su lado.', zip: 'Archivo comprimido', zipText: 'Tampoco hay nada que instalar, y además incluye el programa de línea de comandos (bin\\openstentor.exe).' },
	store: 'Descargarlo desde Microsoft Store',
	mac: 'Una sola aplicación para los chips de Apple y los de Intel.',
	bsdNote: 'Probado en una máquina virtual, sin consola. Solo FreeBSD puede llegar a una consola, mediante hidraw; los demás sistemas abren la interfaz con la consola simulada.',
	arch: 'En Arch, crea el paquete con la receta del repositorio.',
	source: 'Compilar desde el código fuente',
	sourceText: 'Necesitas Rust 1.92 o posterior. Añade --demo para probarlo sin consola.',
	checksum: 'Suma de verificación',
	copy: 'Copiar',
	copied: 'Copiado',
	next: 'Cuando esté instalado',
	steps: [
		{ title: 'Protege la consola', text: 'La consola puede bloquearse cuando un programa deja de escucharla. Los paquetes rpm, deb y Arch instalan un pequeño guardián que lo evita, y no hay nada que configurar. El AppImage no puede instalarlo: en ese caso, sigue la guía de instalación.' },
		{ title: 'Conecta la consola', text: `Conecta su puerto USB 1 al PC y abre ${NAME}, que la encuentra solo.` }
	],
	guide: 'Guía de instalación',
	every: 'Todos los archivos',
	needsScript: 'Todos los archivos están en la página de descargas.',
	compatible: {
		title: 'Compatibilidad',
		rows: [
			['Consola', `${COMPATIBLE}, estudiada con el firmware 1.7.7. La Duo no se ha probado.`],
			['Linux', 'Intel y AMD, 64 bits, probado con una consola. ARM, 32 bits y RISC-V: nunca probados.'],
			['Windows y macOS', 'Abierto en máquinas de prueba, nunca con una consola.'],
			['BSD', 'Probado en una máquina virtual, sin consola.'],
			['Aplicaciones en los faders', 'Linux con PipeWire.'],
			['Actualizaciones del firmware', 'Se siguen haciendo desde la consola o con la aplicación oficial.']
		],
		state: `${NAME} es todavía joven y algunos ajustes solo se han probado en una consola simulada. La lista de funciones dice cuáles.`,
		features: 'Lista de funciones',
		tests: 'Resultados de las pruebas'
	}
};
