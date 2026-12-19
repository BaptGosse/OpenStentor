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
						['Udgiver', `${named.name}, privatperson, ikke som led i erhvervsmæssig virksomhed`],
						['Ansvarlig for udgivelsen (directeur de la publication)', named.name],
						...(named.address ? ([['Adresse', named.address]] as [string, string][]) : []),
						...(named.telephone ? ([['Telefon', named.telephone]] as [string, string][]) : []),
						['Kontakt', mail ? `${mailto(mail)}, eller se [Kontakt og indberetning](#contact)` : `${source.issues ? 'Via GitHub: se' : 'Se'} [Kontakt og indberetning](#contact)`]
					]
				},
				...(held && !complete
					? [{ p: 'Hostingudbyderen kender udgiverens adresse og telefonnummer, sådan som fransk ret foreskriver for en person, der ikke udgiver som erhverv (»loi pour la confiance dans l’économie numérique«, lov af 21. juni 2004, artikel 1-1, II).' }]
					: [])
			]
		: [
				{
					p: `Dette websted udgives af en privatperson, ikke som led i erhvervsmæssig virksomhed. Vedkommende er anonym, sådan som fransk ret tillader (»loi pour la confiance dans l’économie numérique«, lov af 21. juni 2004, artikel 1-1, II).${held ? ' Hostingudbyderen ved, hvem personen er, og hvordan man kontakter vedkommende.' : ''}`
				}
			];

	return {
		title: 'Juridiske oplysninger',
		seoTitle: 'Juridiske oplysninger og personoplysninger',
		description: `Hvem der udgiver webstedet om ${NAME}, hvem der hoster det, hvad der sker med dine oplysninger, kodens licens, de varemærker, der nævnes, og hvordan du skriver til projektet.`,
		lead: 'Hvem der udgiver dette websted, hvem der hoster det, og hvad der sker med dit besøg. Derefter licensen, varemærkerne, garantierne og hvordan du skriver til projektet.',
		home: 'Forside',
		onThisPage: 'På denne side',
		updated: 'Senest opdateret: {date}.',
		languages: 'Denne side er skrevet på fransk og oversat til andre sprog. Ved uoverensstemmelse har den franske tekst forrang.',
		sections: [
			{
				id: 'publisher',
				title: 'Udgiveren',
				blocks: [...identity, { p: `Webstedet præsenterer ${NAME}, et gratis open source-program. Det sælger ikke noget og viser ingen reklamer.` }]
			},
			{
				id: 'host',
				title: 'Hostingudbyderen',
				blocks: [
					{ p: 'GitHub hoster siderne, pakkearkiverne og de filer, der kan downloades.' },
					{
						facts: [
							['Hostingudbyder', HOST.name],
							['Adresse', `${HOST.street}, USA`],
							['Telefon', 'GitHub oplyser, at det ikke tilbyder telefonisk support'],
							['Kontakt', `[support.github.com](${HOST.support})`]
						]
					}
				]
			},
			{
				id: 'data',
				title: 'Dine personoplysninger',
				blocks: [
					{ p: 'Webstedet beder ikke om noget og følger dig ikke: ingen konto, ingen formular, ingen cookies, ingen besøgsmåling. Siderne henter intet fra andre tjenester.' },
					{
						p: 'Ét spor er der dog, og det ligger hos hostingudbyderen. GitHub registrerer IP-adressen på hver besøgende af hensyn til sikkerheden i sin tjeneste, uanset om du har en konto der eller ej. Pakkearkiverne ligger på samme adresse: din pakkehåndtering sætter det samme spor, når den leder efter en opdatering. Udgiveren af webstedet har ikke adgang til disse logfiler og ser kun totaler, for eksempel hvor mange gange en fil er downloadet.'
					},
					{
						facts: [
							['Dataansvarlig', `GitHub, Inc. (USA) eller GitHub B.V. (Prins Bernhardplein 200, 1097 JB Amsterdam, Nederlandene), ifølge virksomhedens [privatlivspolitik](${HOST.privacy})`],
							['Oplysninger', 'IP-adressen og de tekniske oplysninger, som din browser sender med'],
							['Formål', 'Tjenestens sikkerhed'],
							['Retsgrundlag', 'GitHubs legitime interesse i at beskytte sin tjeneste'],
							['Modtagere', 'GitHub og virksomhedens databehandlere'],
							['Opbevaring', 'GitHub oplyser ikke en præcis varighed for disse logfiler'],
							['Uden for Europa', 'Mulig overførsel til USA i henhold til Data Privacy Framework, som GitHub oplyser at overholde, eller til Europa-Kommissionens standardkontraktbestemmelser'],
							['Dine rettigheder', `Indsigt, berigtigelse, sletning, begrænsning og indsigelse. For disse logfiler sendes anmodningen til GitHub, som har oplysningerne: privacy@github.com. For alt, hvad du skriver til projektet, sendes den til udgiveren: se [Kontakt og indberetning](#contact).`]
						]
					},
					{ p: 'Hvis du ikke er tilfreds med svaret, kan du [klage til CNIL](https://www.cnil.fr/en/plaintes), den franske databeskyttelsesmyndighed, eller til myndigheden i dit eget land.' },
					{
						p: `Det, du skriver til projektet ${mail ? `på e-mail, bliver mellem dig og udgiveren, som bruger det til at svare dig og forbedre programmet, ud fra sin legitime interesse i at holde projektet i live. For at se det, rette det, få det slettet eller gøre indsigelse mod denne brug skal du skrive til ${mailto(mail)}. Du behøver ingen konto.` : 'bruges til at svare dig og forbedre programmet, ud fra udgiverens legitime interesse i at holde projektet i live.'}${source.issues ? ' Det, du skriver på GitHub, er offentligt og vises under navnet på din konto; du kan redigere dine beskeder eller bede om, at en fjernes.' : ''}`
					},
					{ p: 'Programmet kører på din computer. Det sender hverken brugsstatistik eller fejlrapporter til udgiveren.' },
					{ p: 'Programmet kontakter kun webstedet, når du beder det om det: knappen »Søg efter en ny version« gør det én gang, og kontakten »Søg én gang om dagen«, som er slået fra, til du slår den til, gør det højst én gang om dagen, mens programmet kører. En søgning er én almindelig forespørgsel til openstentor.baptgosse.eu efter filen `version.json`, som nævner den nyeste version. Den bærer navnet OpenStentor og intet andet: ingen version, intet system, intet id. Som ethvert besøg på webstedet efterlader den hostingudbyderens spor, som er beskrevet ovenfor, din IP-adresse i GitHubs logfiler. Der hentes og installeres ingenting.' }
				]
			},
			{
				id: 'browser',
				title: 'Det, der bliver i din browser',
				blocks: [
					{ p: 'Webstedet bruger ingen cookies. Det gemmer tre ting i din browser, som aldrig forlader den og ikke kan bruges til at genkende dig. De bruges kun til at gøre det, du beder om: loven kræver derfor ikke dit samtykke, og der vises intet banner.' },
					{
						ul: [
							'**Det sprog, du valgte**, når du vælger et sprog i menuen. Det bliver, indtil du rydder webstedets data i din browser (`site-language`, i lokal lagring).',
							'**Det tema, du valgte**, når du vælger system, lyst eller mørkt i menuen. Det bliver lige så længe (`site-theme`, i lokal lagring).',
							'**Din plads på siderne**, så den kan findes igen, når du går tilbage. Den forsvinder med fanen (`sveltekit`-nøgler, i sessionslagring).'
						]
					}
				]
			},
			{
				id: 'reply',
				title: 'Ret til genmæle',
				blocks: [
					{
						p: `Hvis dette websted nævner dig eller på anden måde udpeger dig, kan du gratis svare på det. Anmod om det inden tre måneder efter offentliggørelsen, ${named ? `ved at skrive til den ansvarlige for udgivelsen ${mail ? `på ${mailto(mail)}` : 'som beskrevet under [Kontakt og indberetning](#contact)'}` : `ved at skrive til [hostingudbyderen](${HOST.support}), som sender anmodningen videre til udgiveren`}.`
					}
				]
			},
			{
				id: 'licence',
				title: 'Licensen, navnet og logoet',
				blocks: [
					{
						p: `Koden til ${NAME} og til dette websted er fri software under [Mozilla Public License 2.0](${source.file('LICENSE') ?? LICENCE_URL}). Du må bruge den, studere den, ændre den og dele den. Hvis du distribuerer filer, du har ændret, forbliver de under denne licens.`
					},
					{
						p: `Navnet ${NAME}, logoet, tegningen af de halvtreds streger og mottoet er ikke omfattet af den licens: alle rettigheder forbeholdes. Du må dele programmet, som det er udgivet, pakke det til en distribution og skrive om det. En ændret version får et andet navn og et andet logo. ${source.file('TRADEMARKS.md') ? `[Hvad der er tilladt, i detaljer](${source.file('TRADEMARKS.md')}).` : 'En detaljeret beskrivelse af, hvad der er tilladt, udgives sammen med kildekoden.'}`
					}
				]
			},
			{
				id: 'rode',
				title: 'RØDE og RØDECaster',
				blocks: [
					{ p: WORDS.independence },
					{ p: '**Konsollen og dens skærm.** RØDECaster Pro II og RØDECaster Duo er designet og fremstillet af RØDE. OpenStentor tegner dem, uden noget logo, så man genkender RØDE-enheden, man styrer. Den viste skærm er ikke RØDEs: Projektet har sammensat sin egen. OpenStentors licens giver ingen ret over disse enheders udseende.' },
					{ p: '**At tale med konsollen.** Vi ville bruge vores egen konsol under Linux. Vi har undersøgt, hvordan den kommunikerer, alene for at lave software, der er kompatibel med den.' },
					{ p: '**Hvad projektet indeholder.** OpenStentor indeholder hverken kode, billeder eller lyd fra RØDEs program. De navne og værdier, som konsollen bruger til at kommunikere, står der, for den forstår ingen andre.' },
					{ p: `**Har du en rettighed her?** ${mail ? `Skriv til ${mailto(mail)}` : 'Skriv til projektet ([Kontakt og indberetning](#contact))'}, og sig, hvilken side eller hvilken fil det drejer sig om. Vi svarer dig og fjerner det, der skal fjernes.` }
				]
			},
			{
				id: 'components',
				title: 'Den software og den skrifttype, der bruges',
				blocks: [
					{ p: 'Siderne indeholder three.js, Svelte, SvelteKit, devalue og clsx under MIT-licensen og skrifttypen Radio Canada under SIL Open Font License 1.1. Tak til deres ophavsfolk. [Læs teksten til disse licenser](licences).' }
				]
			},
			{
				id: 'limits',
				title: 'Garantier og ansvar',
				blocks: [
					{ p: `${NAME} stilles gratis til rådighed, som det er og forefindes, uden garanti, på vilkårene i afsnit 6 og 7 i Mozilla-licensen.` },
					{
						p: 'Programmet styrer et apparat, som en anden fremstiller. Det er ungt, nogle funktioner er endnu ikke prøvet på en rigtig konsol, og en opdatering af konsollen kan ændre, hvad der virker. Gem en kopi af dine indstillinger, og lav en prøve før en vigtig optagelse. [Listen over funktioner](features) viser, hvor hvert punkt står, og guiden forklarer, [hvordan du undgår, at konsollen fryser](guide:linux#freeze).'
					},
					{ p: 'Siderne på dette websted kan indeholde fejl, som rettes, når de er kendt. Links til andre websteder fører til sider, som udgiveren ikke har kontrol over.' },
					{ p: 'Intet på denne side indskrænker de rettigheder, loven giver dig, eller det ansvar, udgiveren ikke kan udelukke, især ved forsæt eller grov uagtsomhed eller ved personskade.' }
				]
			},
			{
				id: 'contact',
				title: 'Kontakt og indberetning',
				blocks: [
					{
						ul: [
							...(mail ? [`**Et spørgsmål, en fejl i programmet eller på en side**: skriv til ${mailto(mail)}. Du behøver ingen konto.`] : []),
							...(source.issues
								? [`**Offentligt**: [opret en issue på GitHub](${source.issues}). Det kræver en konto, og alle kan læse den: skriv hverken adgangskode eller personoplysninger i den.`]
								: mail
									? []
									: ['**Et spørgsmål, en fejl i programmet eller på en side**: projektets kontaktadresse bliver oplyst her, før webstedet går online.']),
							...(mail
								? ['**Et sikkerhedshul eller en privat sag**: skriv til den samme adresse, og skriv ingen detaljer om sikkerhedshullet i emnelinjen.']
								: source.issues
									? ['**Et sikkerhedshul eller en privat sag**: opret en issue, der blot siger, at du ønsker en privat samtale, uden nogen detaljer.']
									: []),
							`**Indhold, som du mener er ulovligt, eller som berører dine rettigheder**: indberet det ${mail ? 'til den samme adresse' : source.issues ? 'på samme måde' : 'til udgiveren'} eller [direkte til hostingudbyderen](${HOST.abuse}).`
						]
					}
				]
			},
			{
				id: 'accessibility',
				title: 'Tilgængelighed',
				blocks: [
					{
						p: `Webstedet er lavet, så det kan bruges med tastatur og med skærmlæser. Det dropper animationer, hvis dit system beder om det, og alle siderne følger det lyse eller mørke tema i dit system eller det, du vælger i menuen. Tilgængeligheden er endnu ikke blevet gennemgået: hvis noget spærrer for dig, så ${mail ? `skriv til ${mailto(mail)}` : '[sig det](#contact)'}, og det behandles som en fejl i softwaren.`
					}
				]
			}
		]
	};
};

export const LEGAL: LegalCopy = { slug: 'legal', write };
