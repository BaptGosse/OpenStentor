import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Funciones de ${NAME} para la ${COMPATIBLE}`,
	description: `Todas las funciones de la ${COMPATIBLE}, con lo que ${NAME} cubre hoy, lo que solo hace en pruebas y lo que se queda en la consola.`,
	heading: 'Funciones',
	lead: `Lo que puede hacer la consola y en qué punto está ${NAME} en cada cosa. «Simulador» significa que la función va con la consola simulada integrada y que aún falta confirmarla en una real. «Solo en la consola» significa que desde el PC no hay nada que hacer.`,
	looks: {
		pads: {
			title: 'Dale forma a cada sonido.',
			text: 'Corta el silencio, aplica fundidos de entrada y de salida y decide qué hace cada pulsación. Los pads están donde tus dedos los esperan, con los colores de la consola.',
			alt: 'La página Pads: los ocho pads de colores de un banco y el sonido «Applause», con sus tiradores de recorte y de fundido, su ganancia y lo que hace cada pulsación.'
		},
		mixes: {
			title: 'Decide qué oye cada uno.',
			text: 'Elige una salida y ajusta su mezcla. Un cursor dibujado solo con el contorno sigue a su fader. Uno blanco tiene un nivel propio, solo para esos oídos.',
			alt: 'La página Mezclas: los auriculares, los altavoces y las llamadas arriba, y un fader por cada fuente que se oye en los primeros auriculares.'
		},
		recordings: {
			title: 'Comprueba que está grabando.',
			text: 'El tiempo, en grande, dentro de un anillo que cuenta los segundos, y las horas que aún le caben a la tarjeta. Marca las grabaciones que quieras y cópialas.',
			alt: 'La página Grabaciones mientras la consola graba: un anillo rojo alrededor del tiempo, con los botones de detener y de marcador, y la lista de las grabaciones de la tarjeta.'
		},
		cuts: {
			title: 'Quita lo que salió mal.',
			text: 'Escucha tu copia, corta el inicio, el final o un pasaje y expórtala al volumen que piden los pódcast. La copia en sí no cambia nunca.',
			alt: 'Un episodio abierto en la página Grabaciones: su forma de onda en colores, con los marcadores, los pasajes ya cortados y otro a punto de desaparecer.'
		},
		computer: {
			title: 'Pon cada aplicación en un fader.',
			text: 'Arrastra la música, el juego o la llamada al fader que quieras. Cada una conserva su propio volumen. Para Linux, con PipeWire.',
			alt: 'La página PC: una columna por cada fader, con las aplicaciones que suenan en él y el volumen de cada una.'
		},
		shows: {
			title: 'Mira un show antes de recuperarlo.',
			text: 'Cada show se dibuja tal como quedaría la consola. Compáralo con lo que tienes ahora y luego restáuralo.',
			alt: 'La página Shows: dos shows guardados y un dibujo de la consola como la dejaría «Solo».'
		}
	},
	today: 'Lo que funciona hoy',
	point: 'Punto por punto',
	state: 'Estado',
	all: 'Todos',
	states: { available: 'Disponible', partial: 'Parcial', planned: 'Previsto', 'out-of-scope': 'Fuera del proyecto', 'console-only': 'Solo en la consola' },
	search: 'Buscar funciones',
	shown: { one: '{count} función mostrada', other: '{count} funciones mostradas' },
	feature: 'Función',
	stateIn: `Estado en ${NAME}`,
	notes: 'Notas',
	simulator: 'Simulador',
	where: {
		console: 'Solo en la consola',
		app: 'Solo en la aplicación oficial',
		both: 'En la consola y en la aplicación oficial',
		none: 'No está en las herramientas oficiales',
		tree: 'Solo en el estado de la consola',
		article: 'artículo de ayuda'
	},
	since: {
		launch: 'desde el lanzamiento',
		firmware: 'desde el firmware {version}',
		app: 'desde la aplicación {version}',
		duo: 'desde el lanzamiento de la Duo',
		beta: 'beta',
		persistent: 'persistente',
		moreControl: 'más control desde {version}',
		final: 'definitivo en {version}'
	},
	nothing: 'Ninguna función coincide. Quita una palabra o elige «Todos».',
	leftOut: 'Descartado a propósito'
};
