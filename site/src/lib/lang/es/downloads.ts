import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `Descargas de ${NAME} para Linux`,
	description: `Descarga ${NAME}, libre y de código abierto, para cada distribución de Linux y cada procesador, con sumas de verificación. Windows y macOS nunca se han probado en una máquina real.`,
	every: 'Todos los archivos',
	released: 'Versión {version}, publicada el {date}.',
	notes: 'Notas de la versión',
	file: 'Archivo',
	size: 'Tamaño',
	groups: {
		rpm: 'Fedora y otras distribuciones RPM',
		deb: 'Debian, Ubuntu y derivadas',
		any: 'Cualquier distribución de Linux',
		windows: 'Windows',
		macos: 'macOS',
		source: 'Código fuente y archivos comprimidos',
		other: 'Otros archivos'
	}
};
