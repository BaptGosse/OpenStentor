import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo en huisstijl van ${NAME}`,
	description: `Hoe het logo van ${NAME} ontstond, van de eerste schets tot de vijftig balken van de Stem, en alle bestanden: SVG, PNG, kleuren en richtlijnen.`,
	heading: 'Een draaiknop\nen zijn geluid.',
	lead: `${NAME} geeft iedereen een hele console in handen. Het logo laat dat gebaar zien: je draait aan een knop en het geluid antwoordt.`,
	kit: 'Download het pakket',
	choose: 'Kies één bestand',
	steps: {
		knob: {
			title: 'Eerst een draaiknop.',
			text: 'Een zwarte knop, een witte wijzer en een ring die opengaat waar de wijzer naartoe wijst. Die opening is in alle latere tekeningen gebleven. De cirkel sluit nooit. De code ook niet.'
		},
		colours: {
			title: 'Dan de kleuren van de pads.',
			text: 'Een andere schets toonde acht pads, elk in een eigen kleur. De draaiknop nam ze over en zijn ring werd in stukken gesneden.'
		},
		sound: {
			title: 'Dan het geluid.',
			text: 'Ernaast toonde een ring van balken alleen het geluid, met niets in het midden. De twee ideeën werden er één: een draaiknop in het midden, en eromheen het geluid dat antwoordt.'
		},
		bars: {
			title: 'Vijftien, dertien of elf?',
			text: 'De tekening is geprobeerd met vijftien, dertien en elf balken. Dertien is het gebleven, in de kleuren van de pads. De langste is twee keer zo lang als de kortste, en de opening volgt de wijzer: 45°, naar rechtsboven.'
		},
		voice: {
			title: 'Rol nu de ring uit.',
			text: 'En daar is de Stem. In de Ilias is Stentor de heraut van de Grieken, zo luid als vijftig mannen samen: vijftig balken, één stem. Open zegt de rest: de code is open en iedereen kan meedoen.'
		}
	},
	aside: {
		title: 'Op papier gebleven.',
		text: 'Er zijn nog meer ideeën getekend, op wit, op zwart en zo klein als in een tabblad. Hier zijn er zes, naast het ene dat gebleven is.',
		kept: 'Een draaiknop en dertien balken',
		names: {
			onAir: 'In de uitzending',
			capOnChannels: 'Een fader op zijn kanalen',
			threeFaders: 'Drie faders',
			padOnAir: 'Een pad in de uitzending',
			padsAndKnob: 'Acht pads rond een draaiknop',
			lamps: 'Een draaiknop en zijn niveaulampjes'
		}
	},
	colours: {
		title: 'Kleur is geluid.',
		lead: 'Wit, lichtgrijs en inkt vullen negen tiende van het vlak. Kleur komt pas als er iets klinkt, oplicht of wordt aangeraakt.',
		text: 'Het eerste ontwerp van de interface had wat elke donkere audio-app heeft: een bijna zwarte achtergrond, één paars accent, afgeronde kaarten. Het zei niets over een mengpaneel. De kleuren van de kanalen kwamen in de plaats van het accent, en violet is nu alleen voor de belangrijkste knop en de links.',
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
		title: 'Een letter van de radio.',
		text: 'Radio Canada is getekend voor de schermen van een publieke omroep. De vormen zijn open, alle Franse accenten zitten erin, en de cijfers zijn allemaal even breed: een klok of een niveau verandert zonder te trillen.',
		others: 'Russisch en Chinees schrijft ze niet: op die pagina’s voegt de site Onest en Noto Sans SC toe.',
		licence: 'Ze is vrij, onder de [SIL Open Font License](https://openfontlicense.org/). Je vindt haar bij [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) of in [haar repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Pak wat je nodig hebt.',
		text: 'Een SVG blijft scherp op elke grootte. De PNG-bestanden hebben een transparante achtergrond.',
		light: 'Lichte ondergrond',
		dark: 'Donkere ondergrond',
		everything: { name: 'Het hele pakket', use: 'De logo’s in SVG en PNG, de kleuren en de richtlijnen in het Engels en het Frans.' },
		guidelines: { name: 'De huisstijlrichtlijnen', fr: 'In het Frans', en: 'In het Engels' },
		tokens: 'Kleuren, maten en tijden, voor je code',
		again: 'Nog eens draaien',
		items: {
			horizontal: { name: 'Liggend logo', use: 'Altijd de eerste keuze: het beeldmerk en de naam blijven samen zolang er plaats is.' },
			stacked: { name: 'Gestapeld logo', use: 'Posters, stickers, vierkante formaten.' },
			mark: { name: 'Alleen het beeldmerk', use: 'Pictogram, avatar, favicon. Vanaf 40 px.' },
			small: { name: 'Klein beeldmerk', use: 'Onder 40 px een eigen tekening: negen dikkere balken.' },
			oneColour: { name: 'Eén kleur', use: 'Gravure, stempel, druk in één kleur.' },
			animated: { name: 'Bewegend beeldmerk', use: 'De opening van een app of een video, in 1,2 s.' },
			voice: { name: 'De Stem', use: 'Altijd heel, altijd in deze volgorde, nooit uitgerekt en nooit in plaats van het logo.' }
		}
	},
	rules: {
		title: 'Ruimte om te ademen.',
		space: { title: 'Vrije ruimte', text: 'Minstens de straal van de draaiknop, aan elke kant.' },
		size: { title: 'Kleinste maat', text: 'Liggend logo: 120 px of 30 mm breed. Beeldmerk: 16 px of 5 mm.' },
		name: { title: 'De naam', text: `${NAME}, één woord, twee hoofdletters. Nooit ‘Open Stentor’, ‘OPENSTENTOR’ of ‘OS’.` },
		never: {
			title: 'Wat we er nooit mee doen.',
			items: { recolour: 'De kleuren veranderen', tilt: 'Het kantelen', stretch: 'Het uitrekken', shadow: 'Een schaduw toevoegen', close: 'De cirkel sluiten', busy: 'Op een drukke ondergrond zetten' }
		}
	},
	rights: {
		title: 'Wat je ermee mag doen.',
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
		more: 'Lees de volledige tekst'
	}
};
