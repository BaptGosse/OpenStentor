import { NAME } from '#lib/brand.ts';
import type { LicenceCopy } from '../types.ts';

export const LICENCE: LicenceCopy = {
	title: 'Licentie en voorbehouden rechten',
	description: `Wat de Mozilla Public License 2.0 je laat doen met de code van ${NAME}, wat ze ervoor vraagt en wat voorbehouden blijft, met voorbeelden van hergebruik.`,
	heading: 'De licentie in gewone woorden',
	lead: `De code van ${NAME} is vrije software onder de Mozilla Public License 2.0. De naam en de tekens vallen niet onder die licentie. Hier staat wat elk toestaat, met voorbeelden.`,
	advice: 'Deze pagina is geen juridisch advies: alleen de teksten onderaan zijn bindend.',
	mpl: {
		title: 'De code: Mozilla Public License 2.0',
		text: `Ze geldt voor de broncode van ${NAME}. Haar regel werkt per bestand: de bestanden van het project blijven vrij, en wat je zelf schrijft blijft van jou.`,
		may: {
			title: 'Je mag',
			items: [
				'Hem gebruiken voor elk doel, thuis of op het werk, zonder te betalen.',
				'Hem lezen, kopiëren, wijzigen en delen, gewijzigd of niet.',
				'Hem met je eigen code combineren in een groter programma, en dat programma delen onder voorwaarden die je zelf kiest, zolang de bestanden van het project onder de MPL blijven.',
				'Nieuwe bestanden die je schrijft, zonder code van het project erin, onder elke licentie zetten.',
				'Rekenen op een octrooilicentie: elke bijdrager geeft ook de eigen octrooien die zijn code nodig heeft. Wie een rechtszaak begint omdat de software een octrooi zou schenden, verliest de rechten die de licentie gaf (artikel 5.2).'
			]
		},
		asks: {
			title: 'In ruil, als je hem deelt',
			text: 'Hem gebruiken, of voor jezelf wijzigen, vraagt niets. Deze voorwaarden gelden als je anderen een kopie geeft, als broncode of als programma.',
			items: [
				'De bestanden van het project die je deelt, gewijzigd of niet, blijven onder de MPL 2.0.',
				'Wie het programma van jou krijgt, kan de broncode van die bestanden krijgen, voor hooguit de kosten van het versturen, en jij zegt hoe.',
				'Laat de vermeldingen staan: de licentie, de copyrightregels en de afwijzingen van garantie blijven zoals ze zijn (artikel 3.4).',
				'Beperk de rechten niet die de licentie geeft aan wie hem van jou krijgt.'
			]
		},
		not: {
			title: 'Wat ze niet geeft',
			items: [
				'Geen recht op de naam, het logo of de andere tekens van het project: de licentie zegt dat zelf (artikel 2.3).',
				'Geen garantie: de software komt zoals ze is, en haar bijdragers zijn niet aansprakelijk voor wat ze doet (artikelen 6 en 7).'
			]
		}
	},
	reserved: {
		title: 'Wat voorbehouden blijft',
		text: 'Deze vallen niet onder de MPL. Ze zijn van {holder}, alle rechten voorbehouden. [De pagina van het logo](brand) geeft hun bestanden en de regels om ze te gebruiken.',
		items: [`De naam ${NAME}.`, 'Het logo, de draaiknop met zijn dertien balken.', 'De Stem, de vijftig balken.', 'Het motto.', 'De tekeningen in `assets/logo` en `assets/icons`, en de richtlijnen in `docs/brand`.'],
		tokens: 'De andere bestanden van deze mappen, `tokens.css`, `tokens.json` en de scripts, vallen onder de licentie van de code.',
		consoles: 'De consoles die getekend zijn in de applicatie, in haar afbeeldingen en in de richtlijnen zijn producten van RØDE. Hun uiterlijk is niet van ons: niets hier, en niets in de licentie van de code, geeft je er een recht op.'
	},
	examples: {
		title: 'Voorbeelden',
		text: 'Elk antwoord komt uit de MPL 2.0 en uit `TRADEMARKS.md`. ‘Eerst vragen’ betekent dat je schriftelijke toestemming nodig hebt.',
		verdicts: { yes: 'Ja', if: 'Ja, als', ask: 'Eerst vragen' },
		cases: {
			use: { case: 'Het gebruiken voor shows die geld opbrengen, of op het werk', answer: 'Gebruiken vraagt niets, voor welk doel ook.' },
			package: { case: 'Er een pakket van maken voor een Linux-distributie of een store', answer: 'Met de naam en het pictogram, en alleen de aanpassingen die het verpakken vraagt. Zeg waar de broncode te vinden is, je patches inbegrepen.' },
			video: { case: 'Een videohandleiding maken die de applicatie laat zien', answer: 'Haar laten zien, uitleggen en noemen vraagt geen toestemming. De naam en het logo mogen verschijnen zoals ze zijn.' },
			article: { case: 'Een artikel schrijven met het logo erin', answer: 'Neem de bestanden van [de pagina van het logo](brand) en gebruik ze zoals ze getekend zijn, volgens haar regels.' },
			fork: {
				case: 'Je eigen versie uitbrengen, onder een andere naam en een ander pictogram',
				answer: `De bestanden van het project die je hebt gewijzigd, blijven onder de MPL, met hun broncode beschikbaar. Je versie krijgt een eigen naam, een eigen pictogram en een eigen app-id, en mag zeggen dat ze ‘gebaseerd is op ${NAME}’.`
			},
			file: {
				case: 'Een van zijn bestanden, of een hele crate, in een ander programma zetten, zelfs een gesloten',
				answer: 'Die code blijft onder de MPL: laat de vermeldingen staan, en maak de broncode, met je wijzigingen, beschikbaar voor wie je programma krijgt. Je eigen bestanden kunnen onder de licentie van je keuze vallen.'
			},
			support: { case: 'Ondersteuning of installatie verkopen', answer: `Maak duidelijk dat het aanbod alleen van jou komt (artikel 3.5), reken je werk aan en niet ${NAME} zelf, en wek niet de indruk dat het project je goedkeurt.` },
			renamed: { case: `Een gewijzigde versie uitbrengen die nog steeds ${NAME} heet`, answer: 'Een gewijzigde versie krijgt een eigen naam, een eigen pictogram en een eigen app-id. Alleen de aanpassingen die het verpakken vraagt, houden de naam.' },
			sell: { case: `${NAME}, of een product dat erop is gebouwd, verkopen onder zijn naam of logo`, answer: 'De licentie van de code staat verkoop toe, maar de naam en de tekens vragen schriftelijke toestemming.' },
			approved: { case: 'Je product voorstellen als gesteund of goedgekeurd door het project', answer: `Daarvoor is schriftelijke toestemming nodig. In gewone tekst zeggen dat het ‘werkt met ${NAME}’ vraagt dat niet.` },
			signs: { case: 'Het logo, de Stem of het motto gebruiken voor je eigen project', answer: 'Ze zijn van hun houder, alle rechten voorbehouden, en vallen niet onder de MPL.' }
		}
	},
	texts: {
		title: 'De teksten die bindend zijn',
		licence: 'De Mozilla Public License 2.0, volledig',
		faq: 'Vragen en antwoorden over de MPL 2.0, door Mozilla',
		trademarks: '`TRADEMARKS.md`, de regels voor de naam en de tekens',
		credits: 'Het werk van anderen in deze pagina’s houdt zijn eigen licenties: zie [het werk van derden](credits).'
	}
};
