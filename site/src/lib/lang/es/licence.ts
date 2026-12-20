import { NAME } from '#lib/brand.ts';
import type { LicenceCopy } from '../types.ts';

export const LICENCE: LicenceCopy = {
	title: 'Licencia y derechos reservados',
	description: `Lo que la Licencia Pública de Mozilla 2.0 te permite hacer con el código de ${NAME}, lo que pide a cambio y lo que queda reservado, con ejemplos.`,
	heading: 'La licencia en palabras sencillas',
	lead: `El código de ${NAME} es software libre bajo la Licencia Pública de Mozilla 2.0. Su nombre y sus signos no están bajo esa licencia. Aquí está lo que permite cada uno, con ejemplos.`,
	advice: 'Esta página no es asesoramiento jurídico: solo hacen fe los textos enlazados al final.',
	mpl: {
		title: 'El código: Licencia Pública de Mozilla 2.0',
		text: `Cubre el código fuente de ${NAME}. Su regla funciona archivo por archivo: los archivos del proyecto siguen siendo libres, y lo que escribes tú sigue siendo tuyo.`,
		may: {
			title: 'Puedes',
			items: [
				'Usarlo para cualquier fin, en casa o en el trabajo, sin pagar.',
				'Leerlo, copiarlo, modificarlo y compartirlo, modificado o no.',
				'Combinarlo con tu propio código en un programa más grande, y distribuir ese programa en las condiciones que elijas, siempre que los archivos del proyecto sigan bajo la MPL.',
				'Poner bajo cualquier licencia los archivos nuevos que escribas, si no contienen código del proyecto.',
				'Contar con una licencia de patentes: cada contribuidor concede también las patentes suyas que su código necesita. Quien inicia un pleito alegando que el software infringe una patente pierde los derechos que la licencia le daba (sección 5.2).'
			]
		},
		asks: {
			title: 'A cambio, cuando lo compartes',
			text: 'Usarlo, o modificarlo para ti, no pide nada. Estas condiciones se aplican cuando das una copia a otros, como código fuente o como programa.',
			items: [
				'Los archivos del proyecto que compartes, modificados o no, siguen bajo la MPL 2.0.',
				'Quien recibe el programa de ti puede obtener el código fuente de esos archivos, como mucho al coste del envío, y tú le dices cómo.',
				'Conserva los avisos: la licencia, las líneas de copyright y las exenciones de garantía se quedan como están (sección 3.4).',
				'No restrinjas los derechos que la licencia da a quienes lo reciben de ti.'
			]
		},
		not: {
			title: 'Lo que no da',
			items: [
				'Ningún derecho sobre el nombre, el logotipo u otros signos del proyecto: lo dice la propia licencia (sección 2.3).',
				'Ninguna garantía: el software se ofrece tal cual, y sus contribuidores no responden de lo que hace (secciones 6 y 7).'
			]
		}
	},
	reserved: {
		title: 'Lo que queda reservado',
		text: 'Estos elementos no están bajo la MPL. Pertenecen a {holder}, todos los derechos reservados. [La página del logotipo](brand) ofrece sus archivos y las reglas para usarlos.',
		items: [`El nombre ${NAME}.`, 'Su logotipo, el mando con sus trece barras.', 'La Voz, las cincuenta barras.', 'Su lema.', 'Los dibujos de `assets/logo` y `assets/icons`, y la guía de marca de `docs/brand`.'],
		tokens: 'Los demás archivos de esas carpetas, `tokens.css`, `tokens.json` y los scripts, están bajo la licencia del código.',
		consoles: 'Las consolas dibujadas en la aplicación, en sus imágenes y en la guía de marca son productos de RØDE. Su aspecto no es nuestro: nada de lo que hay aquí, ni nada en la licencia del código, te da un derecho sobre él.'
	},
	examples: {
		title: 'Ejemplos',
		text: 'Cada respuesta viene de la MPL 2.0 y de `TRADEMARKS.md`. «Pregunta antes» quiere decir que necesitas un permiso por escrito.',
		verdicts: { yes: 'Sí', if: 'Sí, si', ask: 'Pregunta antes' },
		cases: {
			use: { case: 'Usarlo para programas que dan dinero, o en el trabajo', answer: 'Usarlo no pide nada, sea cual sea el fin.' },
			package: { case: 'Empaquetarlo para una distribución Linux o una tienda', answer: 'Con su nombre y su icono, y solo los cambios que exige el empaquetado. Indica dónde conseguir el código fuente, con tus parches.' },
			video: { case: 'Hacer un videotutorial que muestre la aplicación', answer: 'Mostrarla, explicarla y nombrarla no necesita permiso. El nombre y el logotipo pueden aparecer tal como son.' },
			article: { case: 'Escribir un artículo con el logotipo', answer: 'Toma los archivos de [la página del logotipo](brand) y úsalos tal como están dibujados, según sus reglas.' },
			fork: {
				case: 'Publicar tu propia versión, con otro nombre y otro icono',
				answer: `Los archivos del proyecto que cambiaste siguen bajo la MPL, con su código fuente disponible. Tu versión lleva su propio nombre, su propio icono y su propio identificador de aplicación, y puede decir que está «basada en ${NAME}».`
			},
			file: {
				case: 'Poner uno de sus archivos, o un crate entero, en otro programa, incluso cerrado',
				answer: 'Ese código sigue bajo la MPL: conserva sus avisos, y pon su código fuente, con tus cambios, a disposición de quienes reciben tu programa. Tus propios archivos pueden ir con la licencia que elijas.'
			},
			support: { case: 'Vender soporte o instalación', answer: `Deja claro que la oferta es solo tuya (sección 3.5), cobra por tu trabajo y no por ${NAME} en sí, y no des a entender que el proyecto te aprueba.` },
			renamed: { case: `Publicar una versión modificada que siga llamándose ${NAME}`, answer: 'Una versión modificada lleva su propio nombre, su propio icono y su propio identificador de aplicación. Solo los cambios que exige el empaquetado conservan el nombre.' },
			sell: { case: `Vender ${NAME}, o un producto construido sobre él, con su nombre o su logotipo`, answer: 'La licencia del código permite la venta, pero el nombre y los signos necesitan un permiso por escrito.' },
			approved: { case: 'Presentar tu producto como apoyado o aprobado por el proyecto', answer: `Hace falta un permiso por escrito. Decir en texto normal que «funciona con ${NAME}» no lo necesita.` },
			signs: { case: 'Usar el logotipo, la Voz o el lema para tu propio proyecto', answer: 'Pertenecen a su titular, todos los derechos reservados, y no están bajo la MPL.' }
		}
	},
	texts: {
		title: 'Los textos que hacen fe',
		licence: 'La Licencia Pública de Mozilla 2.0, completa',
		faq: 'Preguntas y respuestas sobre la MPL 2.0, de Mozilla',
		trademarks: '`TRADEMARKS.md`, las reglas del nombre y de los signos',
		credits: 'Las obras de otros en estas páginas conservan sus propias licencias: consulta [las obras de terceros](credits).'
	}
};
