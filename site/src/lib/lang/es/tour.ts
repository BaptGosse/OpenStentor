import { NAME } from '#lib/brand.ts';
import type { TourCopy } from '../types.ts';

export const TOUR: TourCopy = {
	title: `Recorrido por ${NAME}`,
	description: `${NAME} página por página, con imágenes de la aplicación: consola, canales, pads, mezclas, grabaciones, shows, audio del ordenador, emisión y ajustes.`,
	heading: 'Recorrido por la aplicación',
	lead: 'Estas son las páginas de la aplicación, tal como se ven con la consola simulada. Cada imagen sigue tu tema claro u oscuro.',
	simple: 'Modo sencillo',
	advanced: 'Modo avanzado',
	advancedNote: 'El modo avanzado muestra más controles y los valores que guarda la consola. Nunca mueve nada por sí solo.',
	pages: {
		console: {
			title: 'Consola',
			text: 'La primera página muestra tu consola tal como está: los seis canales, sus niveles y sus teclas. Elige un canal para ajustarlo.',
			alt: 'La página Consola: un dibujo de la consola con sus faders, sus niveles y sus teclas.'
		},
		channels: {
			title: 'Canales',
			text: 'Elige la fuente, el micrófono y el tratamiento de la voz, y mira el nivel mientras hablas. La página te avisa cuando un canal satura o a un micrófono de condensador le faltan los 48 V.',
			alt: 'La página Canales: el mando de ganancia rodeado por su nivel, la fuente, el micrófono y el tratamiento de la voz.'
		},
		pads: {
			title: 'Pads',
			text: 'Los pads están colocados como en la consola, con sus colores. Elige uno para recortar su sonido, ajustar su ganancia y decidir qué hace una pulsación.',
			alt: 'La página Pads: los ocho pads de colores de un banco y los ajustes del sonido de uno de ellos.'
		},
		mixes: {
			title: 'Mezclas',
			text: 'Elige una salida: auriculares, altavoces, el PC o una llamada. Una línea gris bajo el título dice quién la oye y qué significa su modo. Sube o baja lo que oye; una fuente puede seguir su fader o tener un nivel propio en esa mezcla.',
			alt: 'La página Mezclas: arriba las salidas, una línea que dice quién oye la elegida y un fader para cada fuente.'
		},
		recordings: {
			title: 'Grabaciones',
			text: 'Mira las grabaciones de la tarjeta, copia al ordenador las que marques y escucha una copia con «Escuchar en este ordenador». Mientras la consola graba, el tiempo se ve grande, con lo que queda en la tarjeta.',
			alt: 'La página Grabaciones: la lista de grabaciones de la tarjeta y los controles para copiarlas.'
		},
		shows: {
			title: 'Shows',
			text: 'Un show es un ajuste de la consola que has guardado. Compáralo con los ajustes actuales antes de restaurarlo.',
			alt: 'La página Shows: los shows guardados y un dibujo de la consola como la dejaría uno de ellos.'
		},
		computer: {
			title: 'Ordenador',
			text: 'Cuatro pestañas. Reproducción: cada canal de la consola es una banda, y cada aplicación una línea con su volumen y su tecla de silencio; arrastra una línea a otra banda. Canales virtuales: un micrófono hecho con tus canales, limpio para Discord u OBS. Micrófonos y Comprobaciones lo completan. La reproducción necesita Linux con PipeWire.',
			alt: 'La página PC, pestaña Reproducción: una banda para cada canal de la consola, con una línea por cada aplicación que suena en ella.'
		},
		broadcast: {
			title: 'Emisión',
			text: 'Todo lo que sale de la aplicación, en cuatro pestañas: Radio, Red local, Mezclas e Invitados. La línea de arriba dice lo que está en el aire, con una tecla que lo detiene. Radio se abre con la tecla para salir al aire, y luego los servidores como líneas. Justo después, la página OBS cambia de escena desde los pads y lanza composiciones.',
			alt: 'La página Emisión, pestaña Radio: la tecla para salir al aire, el nombre del programa y la lista de servidores de radio.'
		},
		settings: {
			title: 'Ajustes',
			text: 'Todo lo de la consola y de la aplicación está en una sola lista, con un buscador arriba. Escribe una palabra como «noche» y el ajuste que coincide aparece primero.',
			alt: 'La página Ajustes: el campo de búsqueda, la lista de secciones y la sección abierta.'
		}
	},
	extras: {
		network: {
			title: 'Red local',
			text: 'Una línea por cada forma de escuchar: un interruptor, lo que hace activarlo y para quién, su estado con palabras, su dirección y «Copiar la dirección». Sus ajustes se abren en el sitio.',
			alt: 'La pestaña Red local con la primera línea activada: su dirección, la tecla que la copia y sus ajustes abiertos debajo.'
		},
		desk: {
			title: 'Mezclas, hechas en este ordenador',
			text: 'La pestaña Mezclas es una mesa de mezclas para este ordenador: una tira por cada canal de la consola, con su tecla, su fader, su medidor y su tecla de silencio, y un master. Una mezcla puede ser lo que envía la radio o una salida.',
			alt: 'La pestaña Mezclas de Emisión: una tira por cada canal de la consola y la tira master.'
		},
		deskAdvanced: {
			title: 'La mesa en modo avanzado',
			text: 'El modo avanzado añade un panorama bajo cada tecla y el limitador. Bajo la mesa vienen los efectos de un canal, el retardo de la mezcla y sus preajustes.',
			alt: 'La pestaña Mezclas de Emisión en modo avanzado: el panorama de cada canal y, bajo la mesa, los efectos de un canal.'
		}
	}
};
