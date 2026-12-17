import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DocsCopy } from '../types.ts';

export const DOCS: DocsCopy = {
	title: `Ayuda de ${NAME}: guías, instalación y automatización`,
	description: `Guías para la ${COMPATIBLE} en Linux, cómo instalar y usar ${NAME}, en qué sistemas funciona y cómo automatizarlo con scripts.`,
	heading: 'Ayuda',
	guides: 'Guías',
	using: 'Instalar y usar',
	pages: {
		install: {
			description: `Instalar ${NAME} en Linux: el paquete para Fedora, Debian o Arch, un AppImage, Flatpak o Nix, y después el ajuste que evita que la consola se bloquee.`,
			summary: 'Paquetes, repositorios y archivos para cada sistema, acceso a la consola y protección contra el bloqueo.'
		},
		automation: {
			description: `Controlar la ${COMPATIBLE} con scripts y ${NAME}: línea de comandos, socket local, WebSocket, OSC y MIDI, con ejemplos para el shell, Python, OBS y Stream Deck.`,
			summary: 'Línea de comandos, socket local, WebSocket, OSC y MIDI, con ejemplos para el shell, Python, OBS y Stream Deck.'
		},
		platforms: {
			description: `Para qué sistemas y procesadores se compila ${NAME}, qué cambia en Linux, Windows, macOS y BSD y qué se ha probado hasta ahora con una consola real.`,
			summary: 'Los sistemas y procesadores para los que se compila, qué cambia entre ellos y qué se ha probado con una consola real.'
		}
	},
	search: 'Buscar en la ayuda',
	navigation: 'Ayuda',
	onThisPage: 'En esta página',
	table: 'Tabla',
	soon: `${NAME} todavía no ha salido. Esta página está escrita para su primera versión: los archivos, los comandos y los repositorios que nombra no funcionan antes.`,
	repository: '{file} en el repositorio',
	results: {
		title: 'Búsqueda',
		found: { one: '{count} sección para «{query}»', other: '{count} secciones para «{query}»' },
		none: 'Ninguna sección contiene «{query}».',
		failed: 'No se ha podido cargar el índice de búsqueda. Escribe de nuevo para reintentarlo.',
		in: 'en {page}'
	}
};
