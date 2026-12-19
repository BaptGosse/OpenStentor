import type { CreditsCopy } from '../types.ts';

export const CREDITS: CreditsCopy = {
	title: 'Obras de terceros',
	description: 'Las tipografías, bibliotecas e imágenes de otros autores que contienen estas páginas, cada una con su versión, sus autores, su licencia y su origen.',
	heading: 'Obras de otros en estas páginas',
	lead: 'Estas páginas contienen tipografías, bibliotecas e imágenes que otras personas decidieron compartir. Aquí está cada una, con su licencia. Gracias a sus autores.',
	download: 'Descargar como archivo de texto',
	downloadText: 'Los mismos avisos en un solo archivo, como sus licencias piden conservarlos.',
	kinds: { typeface: 'Tipografías', library: 'Bibliotecas', picture: 'Imágenes' },
	uses: {
		radioCanada: 'La tipografía de todas las páginas.',
		onest: 'Las letras cirílicas de las páginas en ruso.',
		notoSansSC: 'Los caracteres de las páginas en chino, reducidos a los que usan.',
		three: 'Dibuja la consola en tres dimensiones en la página de inicio.',
		svelte: 'Construye las páginas y las hace responder.',
		kit: 'Convierte las páginas en un sitio: direcciones, enlaces y carga.',
		devalue: 'Lleva los datos de cada página de la compilación al navegador.',
		clsx: 'Une los nombres de los estilos de un elemento, para Svelte.',
		twemoji: 'Las banderas del menú de idiomas.'
	},
	version: 'Versión',
	author: 'Autoría',
	licence: 'Licencia',
	source: 'Origen',
	read: 'Leer la licencia',
	app: 'La aplicación agradece a los proyectos en los que se apoya en su propia lista:'
};
