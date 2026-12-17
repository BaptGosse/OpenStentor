import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logotipo e identidad visual de ${NAME}`,
	description: `Cómo nació el logotipo de ${NAME}, del primer boceto a las cincuenta barras de la Voz, y todos los archivos: SVG, PNG, colores y guía de marca.`,
	heading: 'Un mando\ny su sonido.',
	lead: `${NAME} pone una consola entera en manos de todo el mundo. Su logotipo muestra ese gesto: giras un mando y el sonido responde.`,
	kit: 'Descargar el kit',
	choose: 'Elegir un archivo',
	steps: {
		knob: {
			title: 'Primero, un mando.',
			text: 'Un mando negro, una marca blanca y un anillo que se abre justo donde apunta la marca. Esa abertura se quedó en todos los dibujos siguientes. El círculo nunca se cierra. El código tampoco.'
		},
		colours: {
			title: 'Luego, los colores de los pads.',
			text: 'Otro boceto mostraba ocho pads, cada uno de su color. El mando se los tomó prestados y su anillo se partió en trozos.'
		},
		sound: {
			title: 'Luego, el sonido.',
			text: 'Al lado, un anillo de barras mostraba el sonido solo, sin nada en el centro. Las dos ideas se hicieron una: un mando en medio y, alrededor, el sonido que le responde.'
		},
		bars: {
			title: '¿Quince, trece u once?',
			text: 'El dibujo se probó con quince, trece y once barras. Se quedaron trece, con los colores de los pads. La más larga mide el doble que la más corta, y la abertura sigue a la marca: 45°, arriba a la derecha.'
		},
		voice: {
			title: 'Ahora, desenrolla el anillo.',
			text: 'Y ahí está la Voz. En la Ilíada, Estentor es el heraldo de los griegos y grita tanto como cincuenta hombres juntos: cincuenta barras, una sola voz. Open dice el resto: el código está abierto y cualquiera puede participar.'
		}
	},
	aside: {
		title: 'Se quedaron en el papel.',
		text: 'Se dibujaron otras ideas, sobre blanco, sobre negro y tan pequeñas como en una pestaña del navegador. Aquí van seis, junto a la que se quedó.',
		kept: 'Un mando y trece barras',
		names: {
			onAir: 'En el aire',
			capOnChannels: 'Un fader sobre sus canales',
			threeFaders: 'Tres faders',
			padOnAir: 'Un pad en el aire',
			padsAndKnob: 'Ocho pads alrededor de un mando',
			lamps: 'Un mando y sus luces de nivel'
		}
	},
	colours: {
		title: 'El color es sonido.',
		lead: 'El blanco, el gris claro y la tinta ocupan nueve décimas partes de la superficie. El color llega cuando algo suena, se enciende o se toca.',
		text: 'El primer diseño de la interfaz tenía lo que tienen todas las aplicaciones de audio oscuras: un fondo casi negro, un acento violeta, tarjetas redondeadas. No decía nada de una mesa de mezclas. Los colores de los canales ocuparon el lugar del acento, y el violeta ya solo sirve para el botón principal y los enlaces.',
		press: 'Pulsa un color para copiar su valor.',
		copied: '{value} copiado',
		names: { paper: 'Papel', mist: 'Bruma', ink: 'Tinta', graphite: 'Grafito', violet: 'Violeta', blue: 'Azul', teal: 'Turquesa', green: 'Verde', sun: 'Sol', coral: 'Coral', raspberry: 'Frambuesa' },
		roles: {
			ground: 'El fondo',
			second: 'El segundo fondo',
			text: 'El texto y el fondo oscuro',
			soft: 'El texto secundario',
			action: 'El botón principal y los enlaces',
			titles: 'Títulos grandes sobre papel, texto sobre tinta',
			shapes: 'Formas sobre papel, texto sobre tinta'
		}
	},
	typeface: {
		title: 'Una letra que viene de la radio.',
		text: 'Radio Canada se dibujó para las pantallas de una radio pública. Sus formas son abiertas, tiene todos los acentos del francés y sus cifras miden todas lo mismo de ancho: un cronómetro o un nivel cambia sin temblar.',
		others: 'No escribe ni ruso ni chino: en esas páginas, el sitio le añade Onest y Noto Sans SC.',
		licence: 'Es libre, con [licencia SIL Open Font](https://openfontlicense.org/). La encuentras en [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) o en [su repositorio](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Llévate lo que necesites.',
		text: 'Un SVG se ve nítido a cualquier tamaño. Los PNG tienen el fondo transparente.',
		light: 'Fondo claro',
		dark: 'Fondo oscuro',
		everything: { name: 'Todo el kit', use: 'Los logotipos en SVG y PNG, los colores y la guía de marca en inglés y en francés.' },
		guidelines: { name: 'La guía de marca', fr: 'En francés', en: 'En inglés' },
		tokens: 'Colores, tamaños y duraciones, para tu código',
		again: 'Girar otra vez',
		items: {
			horizontal: { name: 'Logotipo horizontal', use: 'El primero que hay que usar: el símbolo y el nombre van juntos siempre que haya sitio.' },
			stacked: { name: 'Logotipo vertical', use: 'Carteles, pegatinas, formatos cuadrados.' },
			mark: { name: 'Solo el símbolo', use: 'Icono, avatar, favicon. A partir de 40 px.' },
			small: { name: 'Símbolo para tamaños pequeños', use: 'Por debajo de 40 px, un dibujo propio: nueve barras más gruesas.' },
			oneColour: { name: 'Un solo color', use: 'Grabado, sello, impresión a un color.' },
			animated: { name: 'Símbolo animado', use: 'La apertura de una aplicación o de un vídeo, en 1,2 s.' },
			voice: { name: 'La Voz', use: 'Siempre entera, siempre en este orden, nunca estirada y nunca en lugar del logotipo.' }
		}
	},
	rules: {
		title: 'Aire alrededor.',
		space: { title: 'El espacio libre', text: 'Al menos un radio del mando, por cada lado.' },
		size: { title: 'El tamaño mínimo', text: 'Logotipo horizontal: 120 px o 30 mm de ancho. Símbolo: 16 px o 5 mm.' },
		name: { title: 'El nombre', text: `${NAME}, una sola palabra, dos mayúsculas. Nunca «Open Stentor», «OPENSTENTOR» ni «OS».` },
		never: {
			title: 'Lo que nunca le hacemos.',
			items: { recolour: 'Cambiarle los colores', tilt: 'Inclinarlo', stretch: 'Estirarlo', shadow: 'Ponerle sombra', close: 'Cerrar el círculo', busy: 'Ponerlo sobre un fondo recargado' }
		}
	},
	rights: {
		title: 'Lo que puedes hacer con él.',
		text: 'El código es software libre, con licencia MPL 2.0. El nombre, el logotipo, la Voz, el lema y la guía de marca no forman parte de ella: pertenecen a su autor, todos los derechos reservados. Los archivos tokens.css y tokens.json sí siguen la licencia del código.',
		may: {
			title: 'Sin pedir permiso',
			items: [
				`Usar y compartir ${NAME} tal como se publica aquí, con su nombre y su logotipo, de forma gratuita.`,
				'Empaquetarlo para una distribución o una tienda, con los cambios que eso exija.',
				`Escribir sobre él, enseñarlo, mostrarlo y decir, en texto normal, que tu trabajo está «basado en ${NAME}» o «funciona con ${NAME}».`
			]
		},
		ask: {
			title: 'Solo con permiso por escrito',
			items: [
				'Publicar una versión modificada con este nombre, con un nombre que se pueda confundir con él o con estos signos. Una versión modificada lleva su propio nombre, su propio icono y su propio identificador de aplicación.',
				`Vender ${NAME}, o un producto construido sobre él, con este nombre o con estos signos.`,
				'Dar a entender que el proyecto apoya o aprueba tu producto.'
			]
		},
		more: 'Leer el texto completo'
	}
};
