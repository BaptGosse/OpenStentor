import type { CreditsCopy } from '../types.ts';

export const CREDITS: CreditsCopy = {
	title: 'Tredjepartsværker',
	description: 'Skrifttyperne, bibliotekerne og billederne fra andre, som disse sider indeholder, hver med sin version, sine ophavsfolk, sin licens og sin oprindelse.',
	heading: 'Andres værker på disse sider',
	lead: 'Disse sider indeholder skrifttyper, biblioteker og billeder, som andre har valgt at dele. Her er hvert af dem med sin licens. Tak til ophavsfolkene.',
	download: 'Hent som tekstfil',
	downloadText: 'De samme meddelelser i én fil, som deres licenser beder om at bevare dem.',
	kinds: { typeface: 'Skrifttyper', library: 'Biblioteker', picture: 'Billeder' },
	uses: {
		radioCanada: 'Skrifttypen på alle sider.',
		onest: 'De kyrilliske bogstaver på de russiske sider.',
		notoSansSC: 'Tegnene på de kinesiske sider, skåret ned til dem, de bruger.',
		three: 'Tegner konsollen i tre dimensioner på forsiden.',
		svelte: 'Bygger siderne og får dem til at reagere.',
		kit: 'Gør siderne til et websted: adresser, links og indlæsning.',
		devalue: 'Bringer hver sides data fra bygningen til browseren.',
		clsx: 'Sætter navnene på et elements stilarter sammen, for Svelte.',
		twemoji: 'Flagene i sprogmenuen.'
	},
	version: 'Version',
	author: 'Ophav',
	licence: 'Licens',
	source: 'Kilde',
	read: 'Læs licensen',
	app: 'Programmet takker de projekter, det bygger på, i sin egen liste:'
};
