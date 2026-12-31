import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Funciones de ${NAME} para la ${COMPATIBLE}`,
	description: `Las funciones de la ${COMPATIBLE}: lo que ya funciona en ${NAME} con Linux, lo que sigue en pruebas y lo que solo se puede hacer en la consola.`,
	heading: 'Funciones',
	lead: `Algunas páginas de la aplicación y, después, la lista de todo lo que hace la consola y cuánto cubre ${NAME}. «Simulador» significa que la función va con la consola simulada integrada y que aún falta confirmarla en una real. «Solo en la consola» significa que desde el PC no hay nada que hacer.`,
	looks: {
		pads: {
			title: 'Los sonidos de los pads',
			text: 'Puedes recortar el silencio, añadir un fundido al principio o al final, cambiar la ganancia y elegir qué ocurre al pulsar. Los pads están dispuestos como en la consola, con sus colores.',
			alt: 'La página Pads: los ocho pads de colores de un banco y el sonido «Applause», con sus tiradores de recorte y de fundido, su ganancia y lo que hace cada pulsación.'
		},
		mixes: {
			title: 'Una mezcla por salida',
			text: 'Elige unos auriculares, los altavoces o una llamada y sube o baja lo que se oye allí. Cuando el cursor es solo un contorno, la fuente sigue a su fader. Cuando es blanco, tiene un nivel aparte en esa mezcla.',
			alt: 'La página Mezclas: los auriculares, los altavoces y las llamadas arriba, y un fader por cada fuente que se oye en los primeros auriculares.'
		},
		recordings: {
			title: 'Grabación',
			text: 'Mientras la consola graba, el tiempo se muestra en grande, junto con las horas que le quedan a la tarjeta. A su lado está la lista de grabaciones: marca las que quieras copiar al PC.',
			alt: 'La página Grabaciones mientras la consola graba: un anillo rojo alrededor del tiempo, con los botones de detener y de marcador, y la lista de las grabaciones de la tarjeta.'
		},
		cuts: {
			title: 'Cortar una grabación',
			text: 'Escucha tu copia, corta el inicio, el final o un pasaje y exporta el resultado al volumen que piden las plataformas de pódcast. Los cortes solo se aplican a la exportación, así que la copia se queda entera.',
			alt: 'Un episodio abierto en la página Grabaciones: su forma de onda en colores, con los marcadores, los pasajes ya cortados y otro a punto de desaparecer.'
		},
		computer: {
			title: 'Una aplicación por fader',
			text: 'Arrastra la música o el juego al fader que quieras. Cada aplicación conserva además su propio volumen. Necesita Linux, con PipeWire.',
			alt: 'La página PC: una columna por cada fader, con las aplicaciones que suenan en él y el volumen de cada una.'
		},
		shows: {
			title: 'Shows guardados',
			text: 'Un show aparece como un dibujo de la consola, con sus faders en su sitio y sus pads de color. Puedes compararlo con los ajustes actuales antes de restaurarlo.',
			alt: 'La página Shows: dos shows guardados y un dibujo de la consola como la dejaría «Solo».'
		}
	},
	today: 'Lo que funciona hoy',
	point: 'La lista completa',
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
