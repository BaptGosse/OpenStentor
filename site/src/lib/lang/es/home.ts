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
	channels: ['Voz', 'Invitado', 'Web', 'Chat', 'Juego', 'Música']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Descargar', soon: 'Próximamente', file: 'Descargar para {name}' },
	title: 'El archivo para tu sistema',
	text: 'No hace falta crear una cuenta. La aplicación no envía nada, así que tu configuración se queda en tu PC.',
	soonPrivate: 'Los primeros paquetes están en preparación. El código fuente se publicará con la primera versión.',
	soonText: `Los primeros paquetes están en preparación. Mientras tanto, puedes compilar ${NAME} desde su código fuente.`,
	unknownText: 'GitHub no respondió cuando se generó esta página, así que falta la lista de archivos.',
	beta: 'Esta es una beta y hasta ahora se ha probado poco en una consola real. No la uses por primera vez durante un directo y guarda antes tu configuración.',
	betaShort: 'Versión beta',
	system: 'Sistema',
	family: 'Distribución',
	processor: 'Procesador',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS' },
	families: { fedora: 'Fedora', debian: 'Debian, Ubuntu', arch: 'Arch', other: 'Otra' },
	processors: { 'x86-64': 'Intel o AMD, 64 bits', arm64: 'ARM, 64 bits', armv7: 'ARM, 32 bits', riscv64: 'RISC-V', x86: 'Intel o AMD, 32 bits' },
	preparing: 'El archivo para {name} está en preparación.',
	repository: { title: 'Con tu gestor de paquetes', text: `Es la forma recomendada. Estos comandos añaden el repositorio firmado de ${NAME} e instalan una versión ya compilada. Las actualizaciones llegan después junto con las de tu sistema.` },
	setup: 'Un solo archivo para todos los procesadores',
	store: 'Descargarlo desde Microsoft Store',
	mac: 'Una sola aplicación para los chips de Apple y los de Intel.',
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
			['Aplicaciones en los faders', 'Linux con PipeWire.'],
			['Actualizaciones del firmware', 'Se siguen haciendo desde la consola o con la aplicación oficial.']
		],
		state: `${NAME} es todavía joven y algunos ajustes solo se han probado en una consola simulada. La lista de funciones dice cuáles.`,
		features: 'Lista de funciones',
		tests: 'Resultados de las pruebas'
	}
};
