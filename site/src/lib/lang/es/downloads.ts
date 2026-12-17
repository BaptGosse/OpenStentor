import { NAME } from '#lib/brand.ts';
import type { DownloadsPage } from '../types.ts';

export const DOWNLOADS: DownloadsPage = {
	title: `Descargas de ${NAME} para Linux`,
	description: `Descarga ${NAME} gratis para Fedora, Debian, Ubuntu, Arch u otra distribución de Linux, o compílalo desde el código fuente. Windows y macOS: en pruebas.`,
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
		bsd: 'BSD',
		source: 'Código fuente y archivos comprimidos',
		other: 'Otros archivos'
	}
};
