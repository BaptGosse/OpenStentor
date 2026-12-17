import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo og designguide til ${NAME}`,
	description: `Sådan blev logoet til ${NAME} til, fra den første skitse til Stemmens halvtreds streger. Hent alle filer: SVG, PNG, farver og retningslinjer.`,
	heading: 'En drejeknap\nog dens lyd.',
	lead: `${NAME} lægger en hel konsol i hænderne på alle. Logoet viser netop den bevægelse: Du drejer på en knap, og lyden svarer.`,
	kit: 'Hent hele pakken',
	choose: 'Vælg en enkelt fil',
	steps: {
		knob: {
			title: 'Først en drejeknap.',
			text: 'En sort knap, en hvid markør og en ring, der åbner sig dér, hvor markøren peger. Den åbning blev i alle de tegninger, der fulgte. Cirklen lukker sig aldrig. Det gør koden heller ikke.'
		},
		colours: {
			title: 'Så farverne fra dine pads.',
			text: 'En anden skitse viste otte pads, hver i sin farve. Drejeknappen lånte dem, og dens ring blev delt i stykker.'
		},
		sound: {
			title: 'Så lyden.',
			text: 'Ved siden af viste en ring af streger lyden helt alene, uden noget i midten. De to ideer blev til én: en drejeknap i midten og lyden, der svarer den hele vejen rundt.'
		},
		bars: {
			title: 'Femten, tretten eller elleve?',
			text: 'Tegningen blev prøvet med femten, tretten og elleve streger. De tretten blev, i samme farver som dine pads. Den længste er dobbelt så lang som den korteste, og åbningen følger markøren: 45°, opad mod højre.'
		},
		voice: {
			title: 'Rul så ringen ud.',
			text: 'Og dér er Stemmen. I Iliaden er Stentor grækernes herold, og han råber lige så højt som halvtreds mænd tilsammen: halvtreds streger, én stemme. Open siger resten: Koden er åben, og alle kan være med.'
		}
	},
	aside: {
		title: 'De blev på papiret.',
		text: 'Der blev tegnet andre ideer, på hvidt, på sort og så små som i en fane i browseren. Her er seks af dem ved siden af den, der blev.',
		kept: 'En drejeknap og tretten streger',
		names: {
			onAir: 'I luften',
			capOnChannels: 'En fader på sine kanaler',
			threeFaders: 'Tre fadere',
			padOnAir: 'En pad i luften',
			padsAndKnob: 'Otte pads rundt om en drejeknap',
			lamps: 'En drejeknap og dens niveaulamper'
		}
	},
	colours: {
		title: 'Farve er lyd.',
		lead: 'Hvid, lysegrå og blæk fylder ni tiendedele af fladen. Farven kommer først, når noget lyder, lyser eller bliver rørt.',
		text: 'Det første udkast til brugerfladen lignede alle andre mørke lydprogrammer: en næsten sort baggrund, en enkelt violet accent, afrundede kort. Det sagde intet om en mixer. Kanalernes farver tog accentens plads, og violet er nu kun til hovedknappen og links.',
		press: 'Tryk på en farve for at kopiere dens værdi.',
		copied: '{value} kopieret',
		names: { paper: 'Papir', mist: 'Tåge', ink: 'Blæk', graphite: 'Grafit', violet: 'Violet', blue: 'Blå', teal: 'Turkis', green: 'Grøn', sun: 'Sol', coral: 'Koral', raspberry: 'Hindbær' },
		roles: {
			ground: 'Bunden',
			second: 'Den anden bund',
			text: 'Tekst og den mørke bund',
			soft: 'Tekst i anden række',
			action: 'Hovedknappen og links',
			titles: 'Store titler på papir, tekst på blæk',
			shapes: 'Former på papir, tekst på blæk'
		}
	},
	typeface: {
		title: 'En skrift fra radioen.',
		text: 'Radio Canada er tegnet til skærmene hos en offentlig radiofoni. Formerne er åbne, alle de franske accenter er med, og tallene er lige brede: Et ur eller et niveau skifter uden at ryste.',
		others: 'Den kan hverken skrive russisk eller kinesisk: På de sider lægger webstedet Onest og Noto Sans SC til.',
		licence: 'Den er fri, under [SIL Open Font-licensen](https://openfontlicense.org/). Hent den hos [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) eller i [dens repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Tag, hvad du skal bruge.',
		text: 'En SVG er skarp i alle størrelser. PNG-filerne har gennemsigtig baggrund.',
		light: 'Lys bund',
		dark: 'Mørk bund',
		everything: { name: 'Hele pakken', use: 'Logoerne i SVG og PNG, farverne og retningslinjerne på engelsk og fransk.' },
		guidelines: { name: 'Retningslinjerne', fr: 'På fransk', en: 'På engelsk' },
		tokens: 'Farver, størrelser og tider til din kode',
		again: 'Drej igen',
		items: {
			horizontal: { name: 'Vandret logo', use: 'Altid førstevalget: Mærket og navnet følges ad, så længe der er plads.' },
			stacked: { name: 'Lodret logo', use: 'Plakater, klistermærker, kvadratiske formater.' },
			mark: { name: 'Kun mærket', use: 'Ikon, avatar, favicon. Fra 40 px.' },
			small: { name: 'Mærket i små størrelser', use: 'Under 40 px sin egen tegning: ni tykkere streger.' },
			oneColour: { name: 'Én farve', use: 'Gravering, stempel, tryk i én farve.' },
			animated: { name: 'Mærket i bevægelse', use: 'Åbningen af et program eller en video på 1,2 s.' },
			voice: { name: 'Stemmen', use: 'Altid hel, altid i denne rækkefølge, aldrig strakt og aldrig i stedet for logoet.' }
		}
	},
	rules: {
		title: 'Luft omkring.',
		space: { title: 'Den frie plads', text: 'Mindst én radius af drejeknappen på hver side.' },
		size: { title: 'Den mindste størrelse', text: 'Vandret logo: 120 px eller 30 mm bredt. Mærket: 16 px eller 5 mm.' },
		name: { title: 'Navnet', text: `${NAME}, ét ord, to store bogstaver. Aldrig »Open Stentor«, »OPENSTENTOR« eller »OS«.` },
		never: {
			title: 'Det gør vi aldrig ved det.',
			items: { recolour: 'Ændrer farverne', tilt: 'Vipper det', stretch: 'Strækker det', shadow: 'Giver det skygge', close: 'Lukker cirklen', busy: 'Lægger det på en urolig bund' }
		}
	},
	rights: {
		title: 'Hvad du må bruge det til.',
		text: 'Koden er fri software under MPL 2.0. Navnet, logoet, Stemmen, mottoet og retningslinjerne er ikke en del af den licens: De tilhører deres ophavsmand, alle rettigheder forbeholdes. Filerne tokens.css og tokens.json følger derimod kodens licens.',
		may: {
			title: 'Uden at spørge',
			items: [
				`Bruge og dele ${NAME}, som det er udgivet her, med navn og logo, gratis.`,
				'Pakke det til en distribution eller en butik med de ændringer, det kræver.',
				`Skrive om det, undervise i det, vise det frem og sige i almindelig tekst, at dit arbejde er »baseret på ${NAME}« eller »virker med ${NAME}«.`
			]
		},
		ask: {
			title: 'Kun med skriftlig tilladelse',
			items: [
				'Udgive en ændret version under dette navn, under et navn, der kan forveksles med det, eller med disse tegn. En ændret version får sit eget navn, sit eget ikon og sit eget program-id.',
				`Sælge ${NAME} eller et produkt bygget på det under dette navn eller med disse tegn.`,
				'Give indtryk af, at projektet støtter eller godkender dit produkt.'
			]
		},
		more: 'Læs hele teksten'
	}
};
