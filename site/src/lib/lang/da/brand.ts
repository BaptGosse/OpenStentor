import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo og designguide til ${NAME}`,
	description: `Sådan blev logoet til ${NAME} til, fra den første skitse til Stemmens halvtreds streger. Hent alle filer: SVG, PNG, farver og retningslinjer.`,
	heading: 'Logo og\ndesignpakke',
	lead: `Logoet er en drejeknap med lydstreger rundt om. På en konsol drejer du på en knap og hører resultatet, og med ${NAME} kan du gøre det samme fra en computer.`,
	kit: 'Hent hele pakken',
	choose: 'Vælg en enkelt fil',
	steps: {
		knob: {
			title: 'Den første tegning',
			text: 'Det var en sort drejeknap med en hvid markør, i en ring der blev åben, hvor markøren peger. Hver senere tegning beholdt den åbning, som en påmindelse om, at koden er åben.'
		},
		colours: {
			title: 'Padsenes farver',
			text: 'En anden skitse viste otte pads, hver i sin egen farve. Drejeknappen overtog farverne, og dens ring blev delt i stykker.'
		},
		sound: {
			title: 'Lydstregerne',
			text: 'Der var også en ring af streger, som stod for lyd, med ingenting i midten. Drejeknappen kom ind i midten, og stregerne trådte i stedet for dens ring.'
		},
		bars: {
			title: 'Tretten streger',
			text: 'Tretten er antallet af toner i en oktav, fra ét C til det næste: tolv halvtoner og så den første tone igen, en oktav højere. Ringen følger den oktav. Den første og den sidste streg er lige lange, som de to C’er. Den længste er dobbelt så lang som den korteste, ligesom en tone en oktav højere svinger dobbelt så hurtigt. Padsenes farver går én gang rundt i farvecirklen, fra orange til rød, og åbningen følger markøren, 45° opad mod højre.'
		},
		voice: {
			title: 'Stemmen',
			text: 'Det er ringen rullet ud, med halvtreds streger. Tallet kommer fra Iliaden, hvor Stentor, grækernes herold, råber lige så højt som halvtreds mænd tilsammen. Programmet er opkaldt efter ham, med »Open« foran, fordi koden er åben, og alle kan være med.'
		}
	},
	colours: {
		title: 'Farver',
		lead: 'Hvid, lysegrå og blæk fylder ni tiendedele af fladen. Kraftige farver er til ting, der giver lyd, der lyser, og som du kan røre ved.',
		text: 'Det første udkast til brugerfladen lignede mange mørke lydprogrammer, med en næsten sort baggrund, en violet accent og afrundede kort. Intet i det mindede om en mixer. Derfor tog kanalernes farver accentens plads, og violet bruges nu kun til hovedknappen og links.',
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
		title: 'Skrifttypen',
		text: 'Radio Canada er tegnet til skærmene hos en offentlig radio- og tv-station. Bogstaverne har åbne former, og alle de franske accenter er med. Fordi tallene alle er lige brede, kan et ur eller et niveau løbe uden at teksten flytter sig.',
		others: 'Den har hverken russisk eller kinesisk. På de to sprog bruger webstedet også Onest og Noto Sans SC.',
		licence: 'Den er fri, under [SIL Open Font-licensen](https://openfontlicense.org/). Hent den hos [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) eller i [dens repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Filer til download',
		text: 'SVG-filerne er skarpe i enhver størrelse, og PNG-filerne har en gennemsigtig baggrund.',
		light: 'Lys bund',
		dark: 'Mørk bund',
		everything: { name: 'Hele pakken', use: 'Logoerne i SVG og PNG, farverne og retningslinjerne på engelsk og fransk.' },
		guidelines: { name: 'Retningslinjerne', fr: 'På fransk', en: 'På engelsk' },
		tokens: 'Farver, størrelser og tider til din kode',
		again: 'Afspil igen',
		items: {
			horizontal: { name: 'Vandret logo', use: 'Brug den først, når der er plads til navnet.' },
			stacked: { name: 'Lodret logo', use: 'Plakater, klistermærker, kvadratiske formater.' },
			mark: { name: 'Kun mærket', use: 'Ikon, avatar, favicon. Fra 40 px.' },
			small: { name: 'Mærket i små størrelser', use: 'Under 40 px sin egen tegning: ni tykkere streger.' },
			oneColour: { name: 'Én farve', use: 'Gravering, stempel, tryk i én farve.' },
			greyscale: { name: 'Logo i gråtoner', use: 'Tryk i sort-hvid, et dokument eller en avis uden farver. Hver streg beholder sin egen tone.' },
			greyMark: { name: 'Mærke i gråtoner', use: 'Mærket alene, til de samme formål, fra 40 px.' },
			animated: { name: 'Mærket i bevægelse', use: 'Åbningen af et program eller en video på 1,2 s.' },
			voice: { name: 'Stemmen', use: 'Brug den hel og uden at strække den, med stregerne i denne rækkefølge. Den erstatter ikke logoet.' }
		}
	},
	rules: {
		title: 'Sådan bruger du det',
		space: { title: 'Den frie plads', text: 'Lad mindst én radius af drejeknappen være fri på hver side.' },
		size: { title: 'Den mindste størrelse', text: 'Vandret logo: 120 px eller 30 mm bredt. Mærket: 16 px eller 5 mm.' },
		name: { title: 'Navnet', text: `${NAME}, ét ord, to store bogstaver. Aldrig »Open Stentor«, »OPENSTENTOR« eller »OS«.` },
		never: {
			title: 'Det skal du undgå',
			items: { recolour: 'Ændrer farverne', tilt: 'Vipper det', stretch: 'Strækker det', shadow: 'Giver det skygge', close: 'Lukker cirklen', busy: 'Lægger det på en urolig bund' }
		}
	},
	rights: {
		title: 'Det må du gøre med det',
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
		more: 'Læs hele teksten',
		licence: 'Licensen i almindelige ord, med eksempler'
	}
};
