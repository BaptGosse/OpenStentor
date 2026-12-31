import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo en huisstijl van ${NAME}`,
	description: `Hoe het logo van ${NAME} ontstond, van de eerste schets tot de vijftig balken van de Stem, en alle bestanden: SVG, PNG, kleuren en richtlijnen.`,
	heading: 'Logo en\nhuisstijl',
	lead: `Het logo is een draaiknop met balken van geluid eromheen. Op een console draai je aan een knop en hoor je het resultaat, en met ${NAME} doe je hetzelfde vanaf een computer.`,
	kit: 'Download het pakket',
	choose: 'Kies één bestand',
	steps: {
		knob: {
			title: 'De eerste tekening',
			text: 'Het was een zwarte draaiknop met een witte wijzer, in een ring die openbleef waar de wijzer naartoe wijst. Elke latere tekening hield die opening, als herinnering dat de code open is.'
		},
		colours: {
			title: 'De kleuren van de pads',
			text: 'Een andere schets toonde acht pads, elk in een eigen kleur. De draaiknop nam hun kleuren over en zijn ring werd in stukken gesneden.'
		},
		sound: {
			title: 'De balken van het geluid',
			text: 'Er was ook een ring van balken die het geluid voorstelde, met niets in het midden. De draaiknop kwam in het midden te staan en de balken namen de plaats van zijn ring in.'
		},
		bars: {
			title: 'Dertien balken',
			text: 'Dertien is het aantal noten in een octaaf, van de ene C tot de volgende: twaalf halve tonen, en dan de eerste noot opnieuw, een octaaf hoger. De ring volgt dat octaaf. De eerste en de laatste balk zijn even lang, zoals de twee C’s. De langste is twee keer zo lang als de kortste, zoals een noot een octaaf hoger twee keer zo snel trilt. De kleuren van de pads gaan één keer rond de kleurencirkel, van oranje tot rood, en de opening volgt de wijzer, 45° naar rechtsboven.'
		},
		voice: {
			title: 'De Stem',
			text: 'Dit is de ring plat uitgerold, met vijftig balken. Het getal komt uit de Ilias, waar Stentor, de heraut van de Grieken, net zo hard schreeuwt als vijftig mannen samen. De software is naar hem genoemd, met ‘Open’ ervoor omdat de code open is en iedereen kan meedoen.'
		}
	},
	colours: {
		title: 'Kleuren',
		lead: 'Wit, lichtgrijs en inkt vullen negen tiende van het vlak. Felle kleuren zijn er voor dingen die geluid maken, die oplichten en die je kunt aanraken.',
		text: 'Het eerste ontwerp van de interface leek op veel donkere audio-apps, met een bijna zwarte achtergrond, een paars accent en afgeronde kaarten. Niets eraan deed denken aan een mengpaneel. Daarom namen de kleuren van de kanalen de plaats van het accent in, en violet is nu alleen nog voor de belangrijkste knop en de links.',
		press: 'Druk op een kleur om de waarde te kopiëren.',
		copied: '{value} gekopieerd',
		names: { paper: 'Papier', mist: 'Nevel', ink: 'Inkt', graphite: 'Grafiet', violet: 'Violet', blue: 'Blauw', teal: 'Turquoise', green: 'Groen', sun: 'Zon', coral: 'Koraal', raspberry: 'Framboos' },
		roles: {
			ground: 'De ondergrond',
			second: 'De tweede ondergrond',
			text: 'Tekst, en de donkere ondergrond',
			soft: 'Tekst op de tweede plaats',
			action: 'De belangrijkste knop en links',
			titles: 'Grote titels op papier, tekst op inkt',
			shapes: 'Vormen op papier, tekst op inkt'
		}
	},
	typeface: {
		title: 'Het lettertype',
		text: 'Radio Canada is getekend voor de schermen van een publieke omroep. De letters hebben open vormen en alle Franse accenten zitten erin. Omdat de cijfers allemaal even breed zijn, kan een klok of een niveau lopen zonder dat de tekst beweegt.',
		others: 'Russisch en Chinees heeft het niet. In die twee talen gebruikt de site ook Onest en Noto Sans SC.',
		licence: 'Ze is vrij, onder de [SIL Open Font License](https://openfontlicense.org/). Je vindt haar bij [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) of in [haar repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Bestanden om te downloaden',
		text: 'De SVG-bestanden blijven op elke grootte scherp en de PNG-bestanden hebben een transparante achtergrond.',
		light: 'Lichte ondergrond',
		dark: 'Donkere ondergrond',
		everything: { name: 'Het hele pakket', use: 'De logo’s in SVG en PNG, de kleuren en de richtlijnen in het Engels en het Frans.' },
		guidelines: { name: 'De huisstijlrichtlijnen', fr: 'In het Frans', en: 'In het Engels' },
		tokens: 'Kleuren, maten en tijden, voor je code',
		again: 'Opnieuw afspelen',
		items: {
			horizontal: { name: 'Liggend logo', use: 'Gebruik dit eerst, als er plaats is voor de naam.' },
			stacked: { name: 'Gestapeld logo', use: 'Posters, stickers, vierkante formaten.' },
			mark: { name: 'Alleen het beeldmerk', use: 'Pictogram, avatar, favicon. Vanaf 40 px.' },
			small: { name: 'Klein beeldmerk', use: 'Onder 40 px een eigen tekening: negen dikkere balken.' },
			oneColour: { name: 'Eén kleur', use: 'Gravure, stempel, druk in één kleur.' },
			greyscale: { name: 'Logo in grijstinten', use: 'Drukwerk in zwart-wit, een document of een krant zonder kleur. Elke balk houdt zijn eigen tint.' },
			greyMark: { name: 'Beeldmerk in grijstinten', use: 'Het beeldmerk alleen, voor hetzelfde gebruik, vanaf 40 px.' },
			animated: { name: 'Bewegend beeldmerk', use: 'De opening van een app of een video, in 1,2 s.' },
			voice: { name: 'De Stem', use: 'Gebruik hem heel en zonder hem uit te rekken, met de balken in deze volgorde. Hij vervangt het logo niet.' }
		}
	},
	rules: {
		title: 'Zo gebruik je het',
		space: { title: 'Vrije ruimte', text: 'Laat aan elke kant minstens de straal van de draaiknop vrij.' },
		size: { title: 'Kleinste maat', text: 'Liggend logo: 120 px of 30 mm breed. Beeldmerk: 16 px of 5 mm.' },
		name: { title: 'De naam', text: `${NAME}, één woord, twee hoofdletters. Nooit ‘Open Stentor’, ‘OPENSTENTOR’ of ‘OS’.` },
		never: {
			title: 'Wat je beter niet doet',
			items: { recolour: 'De kleuren veranderen', tilt: 'Het kantelen', stretch: 'Het uitrekken', shadow: 'Een schaduw toevoegen', close: 'De cirkel sluiten', busy: 'Op een drukke ondergrond zetten' }
		}
	},
	rights: {
		title: 'Wat je ermee mag doen',
		text: 'De code is vrije software, onder de MPL 2.0. De naam, het logo, de Stem, het motto en de richtlijnen horen niet bij die licentie: ze zijn van hun maker, alle rechten voorbehouden. De bestanden tokens.css en tokens.json volgen wel de licentie van de code.',
		may: {
			title: 'Zonder te vragen',
			items: [
				`${NAME} gratis gebruiken en delen zoals het hier is gepubliceerd, met de naam en het logo.`,
				'Er een pakket van maken voor een distributie of een store, met de aanpassingen die daarvoor nodig zijn.',
				`Erover schrijven, er les over geven, het laten zien, en in gewone tekst zeggen dat je werk ‘gebaseerd is op ${NAME}’ of ‘werkt met ${NAME}’.`
			]
		},
		ask: {
			title: 'Alleen met schriftelijke toestemming',
			items: [
				'Een gewijzigde versie uitbrengen onder deze naam, onder een naam die ermee verward kan worden, of met deze tekens. Een gewijzigde versie krijgt een eigen naam, een eigen pictogram en een eigen app-id.',
				`${NAME}, of een product dat erop is gebouwd, verkopen onder deze naam of met deze tekens.`,
				'De indruk wekken dat het project jouw product steunt of goedkeurt.'
			]
		},
		more: 'Lees de volledige tekst',
		licence: 'De licentie in gewone woorden, met voorbeelden'
	}
};
