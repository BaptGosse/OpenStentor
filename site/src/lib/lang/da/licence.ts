import { NAME } from '#lib/brand.ts';
import type { LicenceCopy } from '../types.ts';

export const LICENCE: LicenceCopy = {
	title: 'Licens og forbeholdte rettigheder',
	description: `Hvad Mozilla Public License 2.0 lader dig gøre med koden til ${NAME}, hvad den kræver til gengæld, og hvad der er forbeholdt, med eksempler på genbrug.`,
	heading: 'Licensen i almindelige ord',
	lead: `Koden til ${NAME} er fri software under Mozilla Public License 2.0. Navnet og tegnene er ikke under den licens. Her er, hvad hver af dem tillader, med eksempler.`,
	advice: 'Denne side er ikke juridisk rådgivning: kun teksterne, der linkes til nederst, er bindende.',
	mpl: {
		title: 'Koden: Mozilla Public License 2.0',
		text: `Den dækker kildekoden til ${NAME}. Dens regel virker fil for fil: projektets filer forbliver frie, og det, du selv skriver, forbliver dit.`,
		may: {
			title: 'Du må',
			items: [
				'Bruge den til ethvert formål, hjemme eller på arbejdet, uden at betale.',
				'Læse den, kopiere den, ændre den og dele den, ændret eller ej.',
				'Kombinere den med din egen kode i et større program og dele det program på vilkår, du selv vælger, så længe projektets filer forbliver under MPL.',
				'Sætte nye filer, du skriver uden kode fra projektet i dem, under en hvilken som helst licens.',
				'Regne med en patentlicens: hver bidragyder giver også de af sine patenter, som bidragyderens kode har brug for. Den, der anlægger sag med påstand om, at softwaren krænker et patent, mister de rettigheder, licensen gav (afsnit 5.2).'
			]
		},
		asks: {
			title: 'Til gengæld, når du deler den',
			text: 'At bruge den, eller ændre den til dig selv, kræver intet. Disse betingelser gælder, når du giver andre en kopi, som kildekode eller som program.',
			items: [
				'De filer fra projektet, du deler, ændret eller ej, forbliver under MPL 2.0.',
				'Den, der får programmet af dig, kan få kildekoden til de filer, højst for prisen for at sende den, og du fortæller hvordan.',
				'Bevar meddelelserne: licensen, ophavsretslinjerne og ansvarsfraskrivelserne forbliver, som de er (afsnit 3.4).',
				'Begræns ikke de rettigheder, licensen giver dem, der får den af dig.'
			]
		},
		not: {
			title: 'Hvad den ikke giver',
			items: [
				'Ingen ret til navnet, logoet eller projektets andre tegn: licensen siger det selv (afsnit 2.3).',
				'Ingen garanti: softwaren leveres, som den er, og dens bidragydere hæfter ikke for, hvad den gør (afsnit 6 og 7).'
			]
		}
	},
	reserved: {
		title: 'Hvad der er forbeholdt',
		text: 'Disse er ikke under MPL. De tilhører {holder}, alle rettigheder forbeholdes. [Logoets side](brand) giver deres filer og reglerne for at bruge dem.',
		items: [`Navnet ${NAME}.`, 'Logoet, drejeknappen med sine tretten streger.', 'Stemmen, de halvtreds streger.', 'Mottoet.', 'Tegningerne i `assets/logo` og `assets/icons` og retningslinjerne i `docs/brand`.'],
		tokens: 'De andre filer i disse mapper, `tokens.css`, `tokens.json` og scriptene, er under kodens licens.',
		consoles: 'Konsollerne, der er tegnet i programmet, i dets billeder og i retningslinjerne, er produkter fra RØDE. Deres udseende er ikke vores: intet her, og intet i kodens licens, giver dig en ret til det.'
	},
	examples: {
		title: 'Eksempler',
		text: 'Hvert svar kommer fra MPL 2.0 og fra `TRADEMARKS.md`. »Spørg først« betyder, at du skal have skriftlig tilladelse.',
		verdicts: { yes: 'Ja', if: 'Ja, hvis', ask: 'Spørg først' },
		cases: {
			use: { case: 'Bruge det til udsendelser, der tjener penge, eller på arbejdet', answer: 'Brug kræver intet, uanset formålet.' },
			package: { case: 'Pakke det til en Linux-distribution eller en butik', answer: 'Med navn og ikon og kun de ændringer, pakningen kræver. Fortæl brugerne, hvor kildekoden findes, dine patches medregnet.' },
			video: { case: 'Lave en videovejledning, der viser programmet', answer: 'At vise det, forklare det og nævne det kræver ingen tilladelse. Navnet og logoet må optræde, som de er.' },
			article: { case: 'Skrive en artikel med logoet', answer: 'Tag filerne fra [logoets side](brand), og brug dem, som de er tegnet, efter dens regler.' },
			fork: {
				case: 'Udgive din egen version under et andet navn og ikon',
				answer: `De filer fra projektet, du har ændret, forbliver under MPL med deres kildekode tilgængelig. Din version får sit eget navn, sit eget ikon og sit eget program-id og må sige, at den er »baseret på ${NAME}«.`
			},
			file: {
				case: 'Lægge en af dets filer, eller en hel crate, i et andet program, også et lukket',
				answer: 'Den kode forbliver under MPL: bevar dens meddelelser, og gør dens kildekode, med dine ændringer, tilgængelig for dem, der får dit program. Dine egne filer kan være under den licens, du vælger.'
			},
			support: { case: 'Sælge support eller installation', answer: `Gør det klart, at tilbuddet kun kommer fra dig (afsnit 3.5), tag betaling for dit arbejde og ikke for ${NAME} selv, og giv ikke indtryk af, at projektet godkender dig.` },
			renamed: { case: `Udgive en ændret version, der stadig hedder ${NAME}`, answer: 'En ændret version får sit eget navn, sit eget ikon og sit eget program-id. Kun de ændringer, pakningen kræver, beholder navnet.' },
			sell: { case: `Sælge ${NAME} eller et produkt bygget på det under dets navn eller logo`, answer: 'Kodens licens tillader salg, men navnet og tegnene kræver skriftlig tilladelse.' },
			approved: { case: 'Fremstille dit produkt som støttet eller godkendt af projektet', answer: `Det kræver skriftlig tilladelse. At sige i almindelig tekst, at det »virker med ${NAME}«, kræver det ikke.` },
			signs: { case: 'Bruge logoet, Stemmen eller mottoet til dit eget projekt', answer: 'De tilhører deres indehaver, alle rettigheder forbeholdes, og er ikke under MPL.' }
		}
	},
	texts: {
		title: 'De bindende tekster',
		licence: 'Mozilla Public License 2.0 i fuld længde',
		faq: 'Spørgsmål og svar om MPL 2.0 fra Mozilla',
		trademarks: '`TRADEMARKS.md`, reglerne for navnet og tegnene',
		credits: 'Andres værker på disse sider beholder deres egne licenser: se [tredjepartsværker](credits).'
	}
};
