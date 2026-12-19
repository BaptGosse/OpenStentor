import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logotipo e identidad visual de ${NAME}`,
	description: `Cómo nació el logotipo de ${NAME}, del primer boceto a las cincuenta barras de la Voz, y todos los archivos: SVG, PNG, colores y guía de marca.`,
	heading: 'Logotipo y\nkit de marca',
	lead: `El logotipo es un mando rodeado de barras de sonido. En una consola giras un mando y oyes el resultado, y ${NAME} te deja hacer lo mismo desde el PC.`,
	kit: 'Descargar el kit',
	choose: 'Elegir un archivo',
	steps: {
		knob: {
			title: 'El primer dibujo',
			text: 'Era un mando negro con una marca blanca, dentro de un anillo dejado abierto donde apunta la marca. Todos los dibujos siguientes conservaron esa abertura, para recordar que el código es abierto.'
		},
		colours: {
			title: 'Los colores de los pads',
			text: 'Otro boceto mostraba ocho pads, cada uno de su color. El mando tomó esos colores y su anillo se partió en trozos.'
		},
		sound: {
			title: 'Las barras de sonido',
			text: 'También había un anillo de barras que representaba el sonido, con el centro vacío. Se puso el mando en el centro y las barras ocuparon el lugar de su anillo.'
		},
		bars: {
			title: 'Trece barras',
			text: 'Trece es el número de notas de una octava, de un do al siguiente: doce semitonos y luego otra vez la primera nota, una octava más arriba. El anillo sigue esa octava. La primera y la última barra miden lo mismo, como los dos do. La más larga mide el doble que la más corta, igual que una nota una octava más arriba vibra el doble de rápido. Los colores de los pads dan una vuelta a la rueda de colores, del naranja al rojo, y la abertura sigue a la marca, a 45° arriba a la derecha.'
		},
		voice: {
			title: 'La Voz',
			text: 'Es el anillo desenrollado, con cincuenta barras. El número viene de la Ilíada, donde Estentor, el heraldo de los griegos, grita tanto como cincuenta hombres juntos. El software lleva su nombre, con «Open» delante porque el código es abierto y cualquiera puede participar.'
		}
	},
	colours: {
		title: 'Colores',
		lead: 'El blanco, el gris claro y la tinta ocupan nueve décimas partes de la superficie. Los colores vivos solo aparecen en lo que suena o se enciende y en lo que puedes tocar.',
		text: 'El primer diseño de la interfaz se parecía al de muchas aplicaciones de audio oscuras: fondo casi negro, un acento violeta y tarjetas redondeadas. No hacía pensar en una mesa de mezclas. Por eso los colores de los canales ocuparon el lugar del acento, y el violeta ya solo se usa en el botón principal y en los enlaces.',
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
		title: 'La tipografía',
		text: 'Radio Canada se dibujó para las pantallas de una radio pública. Sus letras tienen formas abiertas y incluye todos los acentos del francés. Como sus cifras miden todas lo mismo de ancho, un reloj o un nivel pueden cambiar sin que el texto se mueva.',
		others: 'No tiene ruso ni chino. En esos dos idiomas, el sitio usa también Onest y Noto Sans SC.',
		licence: 'Es libre, con [licencia SIL Open Font](https://openfontlicense.org/). La encuentras en [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) o en [su repositorio](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Archivos para descargar',
		text: 'Los SVG se ven nítidos a cualquier tamaño y los PNG tienen el fondo transparente.',
		light: 'Fondo claro',
		dark: 'Fondo oscuro',
		everything: { name: 'Todo el kit', use: 'Los logotipos en SVG y PNG, los colores y la guía de marca en inglés y en francés.' },
		guidelines: { name: 'La guía de marca', fr: 'En francés', en: 'En inglés' },
		tokens: 'Colores, tamaños y duraciones, para tu código',
		again: 'Reproducir otra vez',
		items: {
			horizontal: { name: 'Logotipo horizontal', use: 'El primero que usar, siempre que haya sitio para el nombre.' },
			stacked: { name: 'Logotipo vertical', use: 'Carteles, pegatinas, formatos cuadrados.' },
			mark: { name: 'Solo el símbolo', use: 'Icono, avatar, favicon. A partir de 40 px.' },
			small: { name: 'Símbolo para tamaños pequeños', use: 'Por debajo de 40 px, un dibujo propio: nueve barras más gruesas.' },
			oneColour: { name: 'Un solo color', use: 'Grabado, sello, impresión a un color.' },
			greyscale: { name: 'Logo en escala de grises', use: 'Impresión en blanco y negro, un documento o un periódico sin color. Cada barra conserva su propio tono.' },
			greyMark: { name: 'Símbolo en escala de grises', use: 'El símbolo solo, para los mismos usos, desde 40 px.' },
			animated: { name: 'Símbolo animado', use: 'La apertura de una aplicación o de un vídeo, en 1,2 s.' },
			voice: { name: 'La Voz', use: 'Úsala entera y sin estirarla, con las barras en este orden. No sustituye al logotipo.' }
		}
	},
	rules: {
		title: 'Cómo usarlo',
		space: { title: 'El espacio libre', text: 'Deja al menos un radio del mando por cada lado.' },
		size: { title: 'El tamaño mínimo', text: 'Logotipo horizontal: 120 px o 30 mm de ancho. Símbolo: 16 px o 5 mm.' },
		name: { title: 'El nombre', text: `${NAME}, una sola palabra, dos mayúsculas. Nunca «Open Stentor», «OPENSTENTOR» ni «OS».` },
		never: {
			title: 'Qué evitar',
			items: { recolour: 'Cambiarle los colores', tilt: 'Inclinarlo', stretch: 'Estirarlo', shadow: 'Ponerle sombra', close: 'Cerrar el círculo', busy: 'Ponerlo sobre un fondo recargado' }
		}
	},
	rights: {
		title: 'Lo que puedes hacer con él',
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
		more: 'Leer el texto completo',
		licence: 'La licencia en palabras sencillas, con ejemplos'
	}
};
