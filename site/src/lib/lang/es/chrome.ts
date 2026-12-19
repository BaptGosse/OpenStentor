import { NAME } from '#lib/brand.ts';
import type { Chrome } from '../types.ts';

export const CHROME: Chrome = {
	features: 'Funciones',
	tour: 'Recorrido',
	docs: 'Ayuda',
	guides: 'Guías',
	linux: 'Usar la RØDECaster Pro II en Linux',
	tests: 'Pruebas',
	download: 'Descargar',
	main: 'Navegación principal',
	more: 'Pie de página',
	motto: ['Alto y claro,', 'libre como el aire'],
	story: 'En la Ilíada, Estentor grita tanto como cincuenta hombres, y por eso el dibujo tiene cincuenta barras.',
	brandStory: 'La historia del logotipo',
	brand: 'Logotipo e identidad visual',
	skip: 'Saltar al contenido',
	legal:
		`${NAME} es un proyecto independiente. No está afiliado a RØDE Microphones, ni aprobado ni respaldado por dicha empresa. RØDE y RØDECaster son marcas de su titular. La consola que se muestra en este sitio es la RØDECaster Pro II, diseñada y fabricada por RØDE.`,
	sourceSoon: 'El código fuente se publicará con la primera versión.',
	licence: ['Software libre bajo la', 'Licencia Pública de Mozilla 2.0'],
	reserved: 'El nombre y el logotipo están reservados.',
	source: 'Código fuente',
	thirdParty: 'Obras de terceros',
	licencePage: 'Licencia',
	footer: { app: 'Programa', docs: 'Documentación', project: 'Proyecto', legal: 'Aspectos legales' },
	language: 'Idioma',
	languages: 'Idiomas',
	theme: 'Tema',
	themes: { system: 'Sistema', light: 'Claro', dark: 'Oscuro' },
	breadcrumb: 'Ruta de navegación',
	legalNotice: 'Aviso legal',
	english: 'en inglés',
	social: `${NAME}, software independiente para la RØDECaster Pro II, una consola diseñada y fabricada por RØDE.`,
	byline: 'Para la RØDECaster Pro II de RØDE. Proyecto independiente.',
	errors: {
		missing: {
			title: 'Esta página no existe',
			seo: 'Página no encontrada',
			text: 'Puede que su dirección haya cambiado al actualizar la documentación. Búscala en la [ayuda](docs) o vuelve a empezar desde el [inicio](home).'
		},
		failed: 'No se pudo mostrar esta página',
		home: 'Ir al inicio'
	}
};
