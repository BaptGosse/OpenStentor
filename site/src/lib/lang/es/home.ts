import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: software libre para la ${COMPATIBLE}`,
	description: `Aplicación libre y gratuita para controlar la ${COMPATIBLE} desde Linux: faders, mezclas, pads, grabaciones y shows. Windows y macOS: en pruebas.`,
	note: 'Proyecto independiente, no afiliado a RØDE.',
	pictured: `${COMPATIBLE}, de RØDE`,
	plain: `${NAME} es una aplicación libre y gratuita para controlar tu ${COMPATIBLE}.`,
	console: 'Consola simulada',
	screen: `La página de un canal en ${NAME}: un gran control de ganancia en 39 dB, rodeado por el nivel de la voz, y después la fuente, el micrófono y el preset de voz.`,
	film: { skip: 'Saltar la animación', again: 'Ver la animación otra vez' },
	controls: { record: 'Grabar', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { above: 'Software libre para tu consola', title: 'Suena\na buen plan.', text: '' },
		voice: {
			above: 'Micrófonos',
			title: 'Que se te oiga.',
			text: `Elige tu micrófono y habla: ${NAME} te dice cuánta ganancia necesita. La alimentación phantom, los filtros y el compresor están ahí mismo, con los nombres que les da la consola.`
		},
		faders: {
			above: 'Faders',
			title: 'Siempre en sintonía.',
			text: 'Sube un fader en la consola y se mueve también en la pantalla. Muévelo en la pantalla y el sonido lo sigue. Están los nueve canales, incluso los tres que no alcanzas con la mano.'
		},
		mixes: {
			above: 'Mezclas',
			title: 'Cada oído, su mezcla.',
			text: 'Cuatro pares de auriculares, los altavoces, el stream, la llamada: cada salida tiene su propia mezcla. Quítale a quien llama el retorno de su voz y desaparece también el eco.'
		},
		pads: {
			above: 'Sesenta y cuatro pads',
			title: 'Toca y suena.',
			text: `Dale un archivo a un pad, recorta lo que sobre, elige su color y decide qué hace al pulsarlo. Sirven casi todos los formatos de audio: ${NAME} los convierte para la consola.`
		},
		record: {
			above: 'Grabación',
			title: 'Para que conste.',
			text: 'Inicia y pausa desde la consola o desde la pantalla, y luego pasa las grabaciones a tu PC. La tarjeta se queda donde está.'
		},
		app: {
			above: 'La aplicación',
			title: 'A lo grande.',
			text: 'Cada canal tiene una página entera, con su ganancia en el centro. Sencillo el primer día: activa un interruptor cuando quieras el ecualizador y todo lo demás.'
		},
		setup: {
			above: 'Shows',
			title: 'Todo como lo dejaste.',
			text: 'Toda la consola cabe en un archivo. Prueba lo que quieras, cambia lo que quieras y luego recupéralo todo. Las contraseñas se quedan fuera, salvo que las pidas.'
		},
		apps: {
			above: 'El sonido de tu PC',
			title: 'Baja el juego, no a tus amigos.',
			text: `En Linux, ${NAME} envía cada aplicación al fader que elijas: la música a uno, el juego a otro, el chat a un tercero.`
		},
		download: { above: '', title: 'Que suene.', text: '' }
	},
	channels: ['Voz', 'Invitado', 'Web', 'Chat', 'Juego', 'Música']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Descargar', soon: 'Próximamente', file: 'Descargar para {name}' },
	title: 'Un archivo y listo.',
	text: 'Sin cuenta ni registro. Todo se queda en tu PC.',
	soonPrivate: 'Los primeros paquetes están en preparación. El código fuente se publicará con la primera versión.',
	soonText: `Los primeros paquetes están en preparación. Mientras tanto, ${NAME} se compila desde su código fuente.`,
	unknownText: 'GitHub no respondió cuando se generó esta página, así que aquí no se pueden listar los archivos.',
	beta: 'Esta es una versión beta: se ha confirmado poco en una consola real. No la uses por primera vez durante un directo y guarda antes tu configuración.',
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
	needsFrom: 'Requiere una versión basada en {base} {from} o posterior.',
	install: { title: 'Instalar el archivo', text: 'Ejecuta esto en la carpeta donde guardaste el archivo. Instala el archivo y lo que necesita, y no se actualiza solo.' },
	nix: { title: 'Con Nix', text: 'No hay archivo que descargar: Nix compila el programa a partir del código fuente del proyecto. La guía muestra el módulo de NixOS, que también instala la regla de acceso y la protección contra el bloqueo.' },
	more: 'Otros archivos para este equipo:',
	processors: { 'x86-64': 'Intel o AMD, 64 bits', arm64: 'ARM, 64 bits', armv7: 'ARM, 32 bits', riscv64: 'RISC-V', x86: 'Intel o AMD, 32 bits' },
	preparing: 'El archivo para {name} está en preparación.',
	repository: { title: 'Con tu gestor de paquetes', text: `La forma recomendada. Estos comandos añaden el repositorio firmado de ${NAME} e instalan la versión ya compilada. Las versiones nuevas llegan después con las actualizaciones de tu sistema.` },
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
	next: 'Después, dos pasos',
	steps: [
		{ title: 'Protege la consola', text: 'Los paquetes rpm, deb y Arch instalan un pequeño guardián que evita que la consola se bloquee cuando un programa deja de escucharla: no hay nada que configurar. El AppImage no puede, así que lee la guía de instalación.' },
		{ title: 'Conéctala', text: `Conecta el puerto USB 1 de la consola a tu PC y abre ${NAME}: la encuentra solo.` }
	],
	guide: 'Guía de instalación',
	every: 'Todos los archivos',
	needsScript: 'Todos los archivos están en la página de descargas.',
	compatible: {
		title: 'Con qué funciona',
		rows: [
			['Consola', `${COMPATIBLE}, estudiada con el firmware 1.7.7. La Duo no se ha probado.`],
			['Linux', 'Intel y AMD, 64 bits, probado con una consola. ARM, 32 bits y RISC-V: nunca probados.'],
			['Windows y macOS', 'Abierto en máquinas de prueba, nunca con una consola.'],
			['BSD', 'Probado en una máquina virtual, sin consola.'],
			['Aplicaciones en los faders', 'Linux con PipeWire.'],
			['Actualizaciones del firmware', 'Se siguen haciendo desde la consola o con la aplicación oficial.']
		],
		state: `${NAME} es joven y algunos ajustes solo se han probado en una consola simulada. La lista de funciones dice cuáles, una por una.`,
		features: 'Lista de funciones',
		tests: 'Resultados de las pruebas'
	}
};
