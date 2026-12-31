import { NAME } from '#lib/brand.ts';
import { LICENCE_URL } from '#lib/config.ts';
import { HOST, mailto } from '#lib/legal/publisher.ts';
import type { Block, Write } from '#lib/legal/types.ts';
import type { LegalCopy } from '../types.ts';
import { WORDS } from './guides.ts';

const write: Write = (publisher, held, source) => {
	const named = publisher.form === 'named' ? publisher : undefined;
	const mail = named?.email;
	const complete = Boolean(named?.address && named.telephone);

	const identity: Block[] = named
		? [
				{
					facts: [
						['Editor del sitio', `${named.name}, persona física, al margen de cualquier actividad profesional`],
						['Director de la publicación (directeur de la publication)', named.name],
						...(named.address ? ([['Dirección', named.address]] as [string, string][]) : []),
						...(named.telephone ? ([['Teléfono', named.telephone]] as [string, string][]) : []),
						['Contacto', mail ? `${mailto(mail)}, o consulta [Contacto y avisos](#contact)` : `${source.issues ? 'A través de GitHub: consulta' : 'Consulta'} [Contacto y avisos](#contact)`]
					]
				},
				...(held && !complete
					? [{ p: 'El proveedor de alojamiento conoce la dirección y el número de teléfono del editor, como prevé la ley francesa para quien publica sin hacer de ello su actividad profesional (loi du 21 juin 2004, artículo 1-1, II, la ley francesa para la confianza en la economía digital).' }]
					: [])
			]
		: [
				{
					p: `Este sitio lo publica, al margen de cualquier actividad profesional, una persona física que permanece en el anonimato, como le permite la ley francesa (loi du 21 juin 2004, artículo 1-1, II, la ley francesa para la confianza en la economía digital).${held ? ' El proveedor de alojamiento sabe quién es y cómo contactar con ella.' : ''}`
				}
			];

	return {
		title: 'Aviso legal',
		seoTitle: 'Aviso legal y datos personales',
		description: `Quién publica el sitio de ${NAME}, quién lo aloja, qué pasa con tus datos, la licencia del código, las marcas citadas y cómo escribir al proyecto.`,
		lead: 'Quién publica este sitio, quién lo aloja y qué pasa con tu visita. Después, la licencia, las marcas, las garantías y cómo escribir al proyecto.',
		home: 'Inicio',
		onThisPage: 'En esta página',
		updated: 'Última actualización: {date}.',
		languages: 'Esta página está escrita en francés y traducida a otros idiomas. En caso de discrepancia, prevalece el texto en francés.',
		sections: [
			{
				id: 'publisher',
				title: 'El editor',
				blocks: [...identity, { p: `El sitio presenta ${NAME}, una aplicación libre, gratuita y de código abierto. No vende nada y no muestra publicidad.` }]
			},
			{
				id: 'host',
				title: 'El proveedor de alojamiento',
				blocks: [
					{ p: 'GitHub aloja las páginas, los repositorios de paquetes y los archivos que se descargan.' },
					{
						facts: [
							['Proveedor', HOST.name],
							['Dirección', `${HOST.street}, Estados Unidos`],
							['Teléfono', 'GitHub indica que no ofrece asistencia telefónica'],
							['Contacto', `[support.github.com](${HOST.support})`]
						]
					}
				]
			},
			{
				id: 'data',
				title: 'Tus datos personales',
				blocks: [
					{ p: 'El sitio no te pide nada y no te rastrea: ni cuenta, ni formulario, ni cookies, ni medición de audiencia. Sus páginas no cargan nada de otro servicio.' },
					{
						p: 'Queda un rastro, el del proveedor de alojamiento. GitHub registra la dirección IP de cada visitante para la seguridad de su servicio, tengas o no una cuenta allí. Los repositorios de paquetes están en la misma dirección: tu gestor de paquetes deja el mismo rastro cuando busca una actualización. El editor del sitio no tiene acceso a esos registros y solo ve totales, como el número de veces que se descargó un archivo.'
					},
					{
						facts: [
							['Responsable del tratamiento', `GitHub, Inc. (Estados Unidos) o GitHub B.V. (Prins Bernhardplein 200, 1097 JB Ámsterdam, Países Bajos), según su [declaración de privacidad](${HOST.privacy})`],
							['Datos', 'La dirección IP y la información técnica que tu navegador envía con ella'],
							['Finalidad', 'La seguridad del servicio'],
							['Base jurídica', 'El interés legítimo de GitHub en proteger su servicio'],
							['Destinatarios', 'GitHub y sus encargados del tratamiento'],
							['Duración', 'GitHub no indica una duración precisa para esos registros'],
							['Fuera de Europa', 'Posible transferencia a Estados Unidos, en el marco del Data Privacy Framework, al que GitHub declara estar adherido, o de las cláusulas contractuales tipo de la Comisión Europea'],
							['Tus derechos', `Acceso, rectificación, supresión, limitación y oposición. Para esos registros, la solicitud se dirige a GitHub, que conserva los datos: privacy@github.com. Para todo lo que escribas al proyecto, se dirige al editor: consulta [Contacto y avisos](#contact).`]
						]
					},
					{ p: 'Si la respuesta no te satisface, puedes [presentar una reclamación ante la CNIL](https://www.cnil.fr/en/plaintes) (Commission nationale de l’informatique et des libertés, la autoridad francesa de protección de datos) o ante la autoridad de tu país.' },
					{
						p: `Lo que escribes al proyecto ${mail ? `por correo electrónico queda entre tú y el editor, que lo usa para responderte y mejorar la aplicación, en su interés legítimo de mantener vivo el proyecto. Para acceder a ello, corregirlo, hacer que se borre u oponerte a este uso, escribe a ${mailto(mail)}. No hace falta ninguna cuenta.` : 'sirve para responderte y mejorar la aplicación, en el interés legítimo del editor de mantener vivo el proyecto.'}${source.issues ? ' Lo que escribes en GitHub es público y lleva el nombre de tu cuenta; puedes editar tus mensajes o pedir que se retire uno.' : ''}`
					},
					{ p: 'La aplicación funciona en tu PC. No envía al editor ni estadísticas de uso ni informes de errores.' },
					{ p: 'La aplicación solo contacta con el sitio cuando se lo pides: el botón «Buscar una versión nueva» lo hace una vez, y el interruptor «Buscar una vez al día», desactivado hasta que lo actives, lo hace como máximo una vez al día mientras la aplicación está en marcha. Una búsqueda es una petición normal a openstentor.baptgosse.eu para el archivo `version.json`, que nombra la última versión. Lleva el nombre OpenStentor y nada más: ni versión, ni sistema, ni identificador. Como toda visita al sitio, deja el rastro del alojamiento descrito más arriba, tu dirección IP en los registros de GitHub. No se descarga ni se instala nada.' }
				]
			},
			{
				id: 'browser',
				title: 'Lo que se queda en tu navegador',
				blocks: [
					{ p: 'El sitio no usa ninguna cookie. Guarda tres cosas en tu navegador, que no salen de él y no sirven para reconocerte. Solo sirven para hacer lo que pides: por eso la ley no exige tu consentimiento y no aparece ningún aviso.' },
					{
						ul: [
							'**El idioma que elegiste**, cuando eliges un idioma en el menú. Se queda hasta que borres los datos del sitio en tu navegador (`site-language`, en el almacenamiento local).',
							'**El tema que elegiste**, cuando eliges sistema, claro u oscuro en el menú. Se queda el mismo tiempo (`site-theme`, en el almacenamiento local).',
							'**Tu posición en las páginas**, para recuperarla cuando vuelves atrás. Desaparece con la pestaña (claves `sveltekit`, en el almacenamiento de sesión).'
						]
					}
				]
			},
			{
				id: 'reply',
				title: 'Derecho de réplica',
				blocks: [
					{
						p: `Si este sitio te nombra o se refiere a ti, puedes responder en él de forma gratuita. Solicítalo en los tres meses siguientes a la publicación, ${named ? `dirigiéndote al director de la publicación ${mail ? `en ${mailto(mail)}` : 'por los medios indicados en [Contacto y avisos](#contact)'}` : `dirigiéndote al [proveedor de alojamiento](${HOST.support}), que transmite la solicitud al editor`}.`
					}
				]
			},
			{
				id: 'licence',
				title: 'La licencia, el nombre y el logotipo',
				blocks: [
					{
						p: `El código de ${NAME} y de este sitio es software libre bajo la [Licencia Pública de Mozilla 2.0](${source.file('LICENSE') ?? LICENCE_URL}). Puedes usarlo, estudiarlo, modificarlo y compartirlo. Si distribuyes archivos que has modificado, siguen bajo esta licencia.`
					},
					{
						p: `El nombre ${NAME}, el logotipo, el dibujo de las cincuenta barras y el lema no forman parte de esa licencia: todos los derechos reservados. Puedes compartir la aplicación tal como se publica, empaquetarla para una distribución y hablar de ella. Una versión modificada lleva otro nombre y otro logotipo. ${source.file('TRADEMARKS.md') ? `[Lo que está permitido, en detalle](${source.file('TRADEMARKS.md')}).` : 'El detalle de lo que está permitido se publicará con el código fuente.'}`
					}
				]
			},
			{
				id: 'rode',
				title: 'RØDE y RØDECaster',
				blocks: [
					{ p: WORDS.independence },
					{ p: '**La consola y su pantalla.** La RØDECaster Pro II y la RØDECaster Duo están diseñadas y fabricadas por RØDE. OpenStentor las dibuja, sin ningún logotipo, para que se reconozca el aparato de RØDE que se controla. La pantalla que se muestra no es la de RØDE: el proyecto compuso la suya. La licencia de OpenStentor no da ningún derecho sobre el aspecto de estos aparatos.' },
					{ p: '**Hablar con la consola.** Queríamos usar nuestra propia consola en Linux. Hemos estudiado cómo se comunica, con el único fin de hacer un software compatible con ella.' },
					{ p: '**Lo que contiene el proyecto.** OpenStentor no contiene ningún código, imagen ni sonido de la aplicación de RØDE. Los nombres y los valores que la consola usa para comunicarse sí figuran, porque no entiende otros.' },
					{ p: `**¿Eres titular de algún derecho sobre algo de aquí?** ${mail ? `Escribe a ${mailto(mail)}` : 'Escribe al proyecto ([Contacto y avisos](#contact))'} e indica qué página o qué archivo. Te responderemos y retiraremos lo que haya que retirar.` }
				]
			},
			{
				id: 'components',
				title: 'El software y la tipografía utilizados',
				blocks: [
					{ p: 'Las páginas contienen three.js, Svelte, SvelteKit, devalue y clsx, con licencia MIT, y la tipografía Radio Canada, con licencia SIL Open Font License 1.1. Gracias a sus autores. [Lee el texto de estas licencias](licences).' }
				]
			},
			{
				id: 'limits',
				title: 'Garantías y responsabilidad',
				blocks: [
					{ p: `${NAME} se ofrece de forma gratuita y tal cual, sin garantía, en los términos de las secciones 6 y 7 de la licencia de Mozilla.` },
					{
						p: 'Controla un aparato fabricado por otra empresa. Es joven, algunas funciones aún no se han probado en una consola real y una actualización de la consola puede cambiar lo que funciona. Antes de una grabación importante, guarda una copia de tus ajustes y haz una prueba. La [lista de funciones](features) dice en qué punto está cada cosa, y la guía explica [cómo evitar que la consola se bloquee](guide:linux#freeze).'
					},
					{ p: 'Las páginas de este sitio pueden contener errores, que se corrigen cuando se detectan. Los enlaces a otros sitios llevan a páginas que el editor no controla.' },
					{ p: 'Nada de lo aquí escrito reduce los derechos que te da la ley ni la responsabilidad que el editor no puede excluir, en particular por culpa grave o dolo, o por daños corporales.' }
				]
			},
			{
				id: 'contact',
				title: 'Contacto y avisos',
				blocks: [
					{
						ul: [
							...(mail ? [`**Una pregunta, un fallo, un error en una página**: escribe a ${mailto(mail)}. No hace falta ninguna cuenta.`] : []),
							...(source.issues
								? [`**En público**: [abre una incidencia en GitHub](${source.issues}). Hace falta una cuenta y cualquiera puede leerla: no pongas contraseñas ni datos personales.`]
								: mail
									? []
									: ['**Una pregunta, un fallo, un error en una página**: la dirección de contacto del proyecto se dará aquí antes de que se abra el sitio.']),
							...(mail
								? ['**Un fallo de seguridad o un asunto privado**: escribe a la misma dirección, sin dar detalles del fallo en el asunto.']
								: source.issues
									? ['**Un fallo de seguridad o un asunto privado**: abre una incidencia que solo diga que quieres una conversación privada, sin dar detalles.']
									: []),
							`**Un contenido que te parezca ilícito o que afecte a tus derechos**: comunícalo ${mail ? 'a la misma dirección' : source.issues ? 'del mismo modo' : 'al editor'}, o [directamente al proveedor de alojamiento](${HOST.abuse}).`
						]
					}
				]
			},
			{
				id: 'accessibility',
				title: 'Accesibilidad',
				blocks: [
					{
						p: `El sitio está pensado para usarse con teclado y con lector de pantalla. Prescinde de las animaciones si tu sistema lo pide, y todas sus páginas siguen el tema claro u oscuro de tu sistema, o el que eliges en el menú. Aún no se ha hecho ninguna auditoría: si encuentras un obstáculo, ${mail ? `escribe a ${mailto(mail)}` : '[cuéntanoslo](#contact)'}, y se tratará como un fallo del software.`
					}
				]
			}
		]
	};
};

export const LEGAL: LegalCopy = { slug: 'aviso-legal', write };
