import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { TestsCopy } from '../types.ts';

export const TESTS: TestsCopy = {
	title: `Pruebas y resultados de ${NAME}`,
	description: `Cada comprobación prevista para ${NAME}, con el resultado de la última campaña de pruebas en una consola simulada y en hardware real.`,
	heading: 'Pruebas',
	none: { one: '{count} comprobación está escrita y ninguna se ha ejecutado todavía.', other: '{count} comprobaciones están escritas y ninguna se ha ejecutado todavía.' },
	overall: { one: '{passed} de {count} comprobación ha pasado, {failed} han fallado y {notRun} no se ha ejecutado todavía.', other: '{passed} de {count} comprobaciones han pasado, {failed} han fallado y {notRun} no se han ejecutado todavía.' },
	last: 'Última campaña el {date}, commit {commit}.',
	log: 'Registro completo',
	areas: {
		'01': 'Conocer cada valor de la consola',
		'02': 'Una conexión que nunca se cae',
		'03': 'Sistema de diseño y estructura de la aplicación',
		'04': 'Página de la consola',
		'05': 'Entradas y micrófonos',
		'06': 'Procesamiento de la voz',
		'07': 'Pads y soundboard',
		'08': 'Grabaciones',
		'09': 'Shows y copias de seguridad',
		'10': 'Mezclas, enrutamiento y monitorización',
		'11': 'Ajustes de la consola, red y llamadas',
		'12': 'Integración del audio del PC',
		'13': 'Automatización y control remoto',
		'14': 'Paquetes para Linux',
		'15': 'Todos los sistemas, todos los procesadores',
		'16': 'Idiomas de la aplicación',
		'19': 'Sitio web y resultados de las pruebas',
		'20': 'RØDECaster Duo',
		'21': 'Dos consolas a la vez'
	},
	area: 'Área',
	table: 'Comprobaciones por área y tipo',
	kinds: { static: 'Estática', unit: 'Unitaria', e2e: 'De extremo a extremo', hardware: 'Hardware' },
	states: { passed: 'Superada', failed: 'Fallida', 'not-run': 'Sin ejecutar todavía' },
	count: { passed: '{count} superadas', failed: '{count} fallidas', 'not-run': '{count} sin ejecutar todavía' },
	key: 'Leyenda',
	noCheck: 'Ninguna comprobación',
	total: 'Total',
	ofTotal: '{passed} de {total}',
	book: 'Libro de pruebas',
	byKind: 'Todas las áreas',
	campaigns: {
		title: 'Campañas automáticas',
		date: 'Fecha',
		commit: 'Commit',
		passed: 'Superadas',
		failed: 'Fallidas',
		notRun: 'Sin ejecutar',
		share: 'Reparto',
		empty: 'La primera campaña aparecerá aquí con sus cifras y un enlace a su registro.'
	},
	hardware: {
		title: `Sesiones en una ${COMPATIBLE} real`,
		text: 'Una sesión es una persona ante una consola real, que sigue las maniobras del libro de pruebas y anota el resultado de cada una.',
		date: 'Fecha',
		console: 'Consola',
		firmware: 'Firmware',
		passed: 'Superadas',
		failed: 'Fallidas',
		skipped: 'Omitidas',
		empty: 'Todavía no hay ninguna sesión en una consola real.'
	},
	coverage: {
		title: 'Cobertura',
		crate: 'Crate',
		lines: 'Líneas que ejecutan las pruebas',
		of: '{percent} % de {total}',
		empty: 'Medida con las pruebas unitarias, así que todavía no hay cifra.'
	}
};
