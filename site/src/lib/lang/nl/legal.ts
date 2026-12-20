import { NAME } from '#lib/brand.ts';
import { LICENCE_URL } from '#lib/config.ts';
import { HOST, mailto } from '#lib/legal/publisher.ts';
import type { Block, Write } from '#lib/legal/types.ts';
import type { LegalCopy } from '../types.ts';
import { WORDS } from './guides.ts';

const write: Write = (publisher, held, source) => {
	const named = publisher.form === 'named' ? publisher : undefined;
	const complete = Boolean(named?.address && named.telephone);
	const mail = named?.email;

	const identity: Block[] = named
		? [
				{
					facts: [
						['Uitgever', `${named.name}, particulier, niet in het kader van een beroepsactiviteit`],
						['Verantwoordelijke uitgever (directeur de la publication)', named.name],
						...(named.address ? ([['Adres', named.address]] as [string, string][]) : []),
						...(named.telephone ? ([['Telefoon', named.telephone]] as [string, string][]) : []),
						['Contact', mail ? `${mailto(mail)}, of zie [Schrijven en melden](#contact)` : `${source.issues ? 'Via GitHub: zie' : 'Zie'} [Schrijven en melden](#contact)`]
					]
				},
				...(held && !complete
					? [{ p: 'De hoster kent het adres en het telefoonnummer van de uitgever, zoals de Franse wet bepaalt voor iemand die niet beroepsmatig publiceert (‘loi pour la confiance dans l’économie numérique’, wet van 21 juni 2004, artikel 1-1, II).' }]
					: [])
			]
		: [
				{
					p: `Deze site wordt uitgegeven door een particulier, niet in het kader van een beroepsactiviteit. Die blijft anoniem, zoals de Franse wet toestaat (‘loi pour la confiance dans l’économie numérique’, wet van 21 juni 2004, artikel 1-1, II).${held ? ' De hoster weet wie het is en hoe hij of zij te bereiken is.' : ''}`
				}
			];

	return {
		title: 'Juridische informatie',
		seoTitle: 'Juridische informatie en persoonsgegevens',
		description: `Wie de site van ${NAME} uitgeeft, wie hem host, wat er met je gegevens gebeurt, de licentie van de code, de genoemde handelsmerken en hoe je het project schrijft.`,
		lead: 'Wie deze site uitgeeft, wie hem host en wat er met je bezoek gebeurt. Daarna de licentie, de handelsmerken, de garanties en hoe je het project kunt schrijven.',
		home: 'Startpagina',
		onThisPage: 'Op deze pagina',
		updated: 'Laatst bijgewerkt: {date}.',
		languages: 'Deze pagina is in het Frans opgesteld en in andere talen vertaald. Bij verschillen prevaleert de Franse tekst.',
		sections: [
			{
				id: 'publisher',
				title: 'De uitgever',
				blocks: [...identity, { p: `De site presenteert ${NAME}, een gratis opensource-app. Er wordt niets verkocht en er staat geen reclame op.` }]
			},
			{
				id: 'host',
				title: 'De hoster',
				blocks: [
					{ p: 'GitHub host de pagina’s, de pakketrepository’s en de bestanden die je kunt downloaden.' },
					{
						facts: [
							['Hoster', HOST.name],
							['Adres', `${HOST.street}, Verenigde Staten`],
							['Telefoon', 'GitHub geeft aan geen telefonische ondersteuning te bieden'],
							['Contact', `[support.github.com](${HOST.support})`]
						]
					}
				]
			},
			{
				id: 'data',
				title: 'Je persoonsgegevens',
				blocks: [
					{ p: 'De site vraagt je om niets en volgt je niet: geen account, geen formulier, geen cookies, geen bezoekersmeting. De pagina’s laden niets van een andere dienst.' },
					{
						p: 'Eén spoor blijft er wel, bij de hoster. GitHub legt het IP-adres van elke bezoeker vast voor de beveiliging van zijn dienst, of je daar nu een account hebt of niet. De pakketrepository’s staan op hetzelfde adres: je pakketbeheerder laat daar hetzelfde spoor achter wanneer hij naar een update zoekt. De uitgever van de site heeft geen toegang tot deze logboeken en ziet alleen totalen, zoals hoe vaak een bestand is gedownload.'
					},
					{
						facts: [
							['Verwerkingsverantwoordelijke', `GitHub, Inc. (Verenigde Staten) of GitHub B.V. (Prins Bernhardplein 200, 1097 JB Amsterdam, Nederland), volgens zijn [privacyverklaring](${HOST.privacy})`],
							['Gegevens', 'Het IP-adres en de technische gegevens die je browser daarmee meestuurt'],
							['Doel', 'De beveiliging van de dienst'],
							['Rechtsgrond', 'Het gerechtvaardigd belang van GitHub om zijn dienst te beschermen'],
							['Ontvangers', 'GitHub en zijn verwerkers'],
							['Bewaartermijn', 'GitHub geeft geen precieze termijn voor deze logboeken'],
							['Buiten Europa', 'Mogelijke doorgifte naar de Verenigde Staten, onder het Data Privacy Framework, waaraan GitHub zegt zich te houden, of onder de modelcontractbepalingen van de Europese Commissie'],
							['Je rechten', `Inzage, rectificatie, wissing, beperking en bezwaar. Voor deze logboeken gaat het verzoek naar GitHub, dat de gegevens bewaart: privacy@github.com. Voor alles wat je het project schrijft, gaat het naar de uitgever: zie [Schrijven en melden](#contact).`]
						]
					},
					{ p: 'Als je niet tevreden bent met het antwoord, kun je [een klacht indienen bij de CNIL](https://www.cnil.fr/en/plaintes), de Franse toezichthouder voor gegevensbescherming, of bij die van je eigen land.' },
					{
						p: `Wat je het project ${mail ? `per e-mail schrijft, blijft tussen jou en de uitgever, die het gebruikt om je te antwoorden en de app te verbeteren, uit zijn gerechtvaardigd belang om het project in leven te houden. Wil je het inzien, laten verbeteren of laten wissen, of bezwaar maken tegen dit gebruik, schrijf dan naar ${mailto(mail)}. Een account is niet nodig.` : 'schrijft, wordt gebruikt om je te antwoorden en de app te verbeteren, uit het gerechtvaardigd belang van de uitgever om het project in leven te houden.'}${source.issues ? ' Wat je op GitHub schrijft, is openbaar en staat onder de naam van je account; je kunt je berichten wijzigen of vragen een bericht te verwijderen.' : ''}`
					},
					{ p: 'De app werkt op je computer. Hij stuurt de uitgever geen gebruiksstatistieken en geen foutrapporten.' },
					{ p: 'De app neemt alleen contact op met de site als jij erom vraagt: de knop “Zoeken naar een nieuwe versie” doet het één keer, en de schakelaar “Eén keer per dag zoeken”, die uit staat tot je hem aanzet, doet het hooguit één keer per dag zolang de app draait. Een zoekopdracht is één gewoon verzoek naar openstentor.baptgosse.eu om het bestand `version.json`, dat de nieuwste versie noemt. Het draagt de naam OpenStentor en verder niets: geen versie, geen systeem, geen identificatie. Zoals elk bezoek aan de site laat het het hierboven beschreven spoor van de hoster achter, je IP-adres in de logboeken van GitHub. Er wordt niets gedownload of geïnstalleerd.' }
				]
			},
			{
				id: 'browser',
				title: 'Wat in je browser blijft',
				blocks: [
					{ p: 'De site gebruikt geen cookies. Hij bewaart drie dingen in je browser, die daar nooit uit gaan en waarmee je niet te herkennen bent. Ze zijn er alleen om te doen wat je vraagt: de wet eist daarom geen toestemming en er verschijnt geen banner.' },
					{
						ul: [
							'**De taal die je koos**, wanneer je een taal kiest in het menu. Die blijft staan tot je de gegevens van de site in je browser wist (`site-language`, in de lokale opslag).',
							'**Het thema dat je koos**, wanneer je systeem, licht of donker kiest in het menu. Dat blijft even lang staan (`site-theme`, in de lokale opslag).',
							'**Je plaats in de pagina’s**, om die terug te vinden als je teruggaat. Die verdwijnt met het tabblad (sleutels `sveltekit`, in de sessieopslag).'
						]
					}
				]
			},
			{
				id: 'reply',
				title: 'Recht van antwoord',
				blocks: [
					{
						p: `Als deze site je noemt of aanwijst, kun je er kosteloos op antwoorden. Vraag dat aan binnen drie maanden na de publicatie, ${named ? `door te schrijven naar de verantwoordelijke uitgever ${mail ? `op ${mailto(mail)}` : 'zoals beschreven in [Schrijven en melden](#contact)'}` : `door te schrijven naar [de hoster](${HOST.support}), die het verzoek aan de uitgever doorgeeft`}.`
					}
				]
			},
			{
				id: 'licence',
				title: 'De licentie, de naam en het logo',
				blocks: [
					{
						p: `De code van ${NAME} en van deze site is vrije software onder de [Mozilla Public License 2.0](${source.file('LICENSE') ?? LICENCE_URL}). Je mag hem gebruiken, bestuderen, wijzigen en delen. Als je bestanden verspreidt die je hebt gewijzigd, blijven ze onder deze licentie.`
					},
					{
						p: `De naam ${NAME}, het logo, de tekening van vijftig balken en het motto vallen niet onder die licentie: alle rechten voorbehouden. Je mag de app delen zoals hij is uitgegeven, hem voor een distributie verpakken en erover schrijven. Een gewijzigde versie krijgt een andere naam en een ander logo. ${source.file('TRADEMARKS.md') ? `[Wat mag, in detail](${source.file('TRADEMARKS.md')}).` : 'Wat precies mag, wordt met de broncode gepubliceerd.'}`
					}
				]
			},
			{
				id: 'rode',
				title: 'RØDE en RØDECaster',
				blocks: [
					{ p: WORDS.independence },
					{ p: '**De console en haar scherm.** De RØDECaster Pro II en de RØDECaster Duo zijn ontworpen en gebouwd door RØDE. OpenStentor tekent ze, zonder enig logo, zodat mensen het apparaat van RØDE herkennen dat ze bedienen. Het getoonde scherm is niet dat van RØDE: het project heeft een eigen scherm samengesteld. De licentie van OpenStentor geeft geen enkel recht op het uiterlijk van deze apparaten.' },
					{ p: '**Met de console praten.** We wilden onze eigen console onder Linux gebruiken. We hebben bestudeerd hoe ze communiceert, met als enig doel software te maken die ermee compatibel is.' },
					{ p: '**Wat het project bevat.** OpenStentor bevat geen code, afbeelding of geluid uit de app van RØDE. De namen en waarden die de console gebruikt om te communiceren staan er wel in, want ze begrijpt geen andere.' },
					{ p: `**Ben je rechthebbende?** ${mail ? `Schrijf naar ${mailto(mail)}` : 'Schrijf naar het project ([Schrijven en melden](#contact))'} en zeg om welke pagina of welk bestand het gaat. We antwoorden je en halen weg wat weg moet.` }
				]
			},
			{
				id: 'components',
				title: 'De gebruikte software en het lettertype',
				blocks: [
					{ p: 'De pagina’s bevatten three.js, Svelte, SvelteKit, devalue en clsx, onder de MIT-licentie, en het lettertype Radio Canada, onder de SIL Open Font License 1.1. Dank aan hun makers. [Lees de tekst van deze licenties](licences).' }
				]
			},
			{
				id: 'limits',
				title: 'Garanties en aansprakelijkheid',
				blocks: [
					{ p: `${NAME} wordt gratis en in de huidige staat aangeboden, zonder garantie, onder de voorwaarden van de artikelen 6 en 7 van de Mozilla-licentie.` },
					{
						p: 'De app bedient een apparaat dat iemand anders maakt. Hij is jong, sommige functies zijn nog niet op een echte console geprobeerd, en een update van de console kan veranderen wat werkt. Bewaar vóór een opname die telt een kopie van je instellingen en maak eerst een proefopname. De [lijst met functies](features) zegt hoe ver elk punt is, en de handleiding legt uit [hoe je voorkomt dat de console vastloopt](guide:linux#freeze).'
					},
					{ p: 'De pagina’s van deze site kunnen fouten bevatten, die worden verbeterd zodra ze bekend zijn. Links naar andere sites leiden naar pagina’s waar de uitgever geen controle over heeft.' },
					{ p: 'Niets op deze pagina beperkt de rechten die de wet je geeft, of de aansprakelijkheid die de uitgever niet kan uitsluiten, met name bij opzet of grove schuld, of bij lichamelijk letsel.' }
				]
			},
			{
				id: 'contact',
				title: 'Schrijven en melden',
				blocks: [
					{
						ul: [
							...(mail ? [`**Een vraag, een fout in de app of op een pagina**: schrijf naar ${mailto(mail)}. Een account is niet nodig.`] : []),
							...(source.issues
								? [`**In het openbaar**: [open een issue op GitHub](${source.issues}). Daarvoor heb je een account nodig en iedereen kan het lezen: zet er geen wachtwoord en geen persoonsgegevens in.`]
								: mail
									? []
									: ['**Een vraag, een fout in de app of op een pagina**: het contactadres van het project wordt hier vermeld voordat de site online gaat.']),
							...(mail
								? ['**Een beveiligingslek of een privékwestie**: schrijf naar hetzelfde adres en zet geen details van het lek in de onderwerpregel.']
								: source.issues
									? ['**Een beveiligingslek of een privékwestie**: open een issue dat alleen zegt dat je een privégesprek wilt, zonder details.']
									: []),
							`**Inhoud die je onwettig lijkt of die je rechten raakt**: meld die ${mail ? 'op hetzelfde adres' : source.issues ? 'op dezelfde manier' : 'bij de uitgever'}, of [rechtstreeks bij de hoster](${HOST.abuse}).`
						]
					}
				]
			},
			{
				id: 'accessibility',
				title: 'Toegankelijkheid',
				blocks: [
					{
						p: `De site is gemaakt om met een toetsenbord en met een schermlezer te gebruiken. Hij laat de animaties achterwege als je systeem erom vraagt, en alle pagina’s volgen het lichte of donkere thema van je systeem, of het thema dat je in het menu kiest. Er is nog geen audit gedaan: als iets je tegenhoudt, ${mail ? `schrijf naar ${mailto(mail)}` : '[laat het weten](#contact)'}. Dat wordt behandeld als een fout in de software.`
					}
				]
			}
		]
	};
};

export const LEGAL: LegalCopy = { slug: 'juridische-informatie', write };
