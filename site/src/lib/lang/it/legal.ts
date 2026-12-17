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
						['Editore del sito', `${named.name}, persona fisica, al di fuori di ogni attività professionale`],
						['Direttore della pubblicazione (directeur de la publication)', named.name],
						...(named.address ? ([['Indirizzo', named.address]] as [string, string][]) : []),
						...(named.telephone ? ([['Telefono', named.telephone]] as [string, string][]) : []),
						['Contatto', mail ? `${mailto(mail)}, oppure vedi [Contatti e segnalazioni](#contact)` : `${source.issues ? 'Tramite GitHub: vedi' : 'Vedi'} [Contatti e segnalazioni](#contact)`]
					]
				},
				...(held && !complete
					? [{ p: 'Il fornitore di hosting conosce l’indirizzo e il numero di telefono dell’editore, come prevede la legge francese per chi pubblica senza farne un’attività professionale (loi du 21 juin 2004, articolo 1-1, II, la legge francese sulla fiducia nell’economia digitale).' }]
					: [])
			]
		: [
				{
					p: `Questo sito è pubblicato al di fuori di ogni attività professionale da un privato, che resta anonimo come la legge francese gli consente (loi du 21 juin 2004, articolo 1-1, II, la legge francese sulla fiducia nell’economia digitale).${held ? ' Il fornitore di hosting sa chi è e come contattarlo.' : ''}`
				}
			];

	return {
		title: 'Note legali',
		seoTitle: 'Note legali e dati personali',
		description: `Chi pubblica il sito di ${NAME}, chi lo ospita, che fine fanno i tuoi dati, la licenza del codice, i marchi citati e come scrivere al progetto.`,
		lead: 'Chi pubblica questo sito, chi lo ospita e che cosa resta della tua visita. Poi la licenza, i marchi, le garanzie e come scrivere al progetto.',
		home: 'Home',
		onThisPage: 'In questa pagina',
		updated: 'Ultimo aggiornamento: {date}.',
		languages: 'Questa pagina è scritta in francese e tradotta in altre lingue. In caso di divergenze, prevale il testo francese.',
		sections: [
			{
				id: 'publisher',
				title: 'L’editore',
				blocks: [...identity, { p: `Il sito presenta ${NAME}, un’applicazione libera, gratuita e open source. Non vende niente e non mostra pubblicità.` }]
			},
			{
				id: 'host',
				title: 'Il fornitore di hosting',
				blocks: [
					{ p: 'GitHub ospita le pagine, i repository dei pacchetti e i file da scaricare.' },
					{
						facts: [
							['Fornitore', HOST.name],
							['Indirizzo', `${HOST.street}, Stati Uniti`],
							['Telefono', 'GitHub dichiara di non offrire assistenza telefonica'],
							['Contatto', `[support.github.com](${HOST.support})`]
						]
					}
				]
			},
			{
				id: 'data',
				title: 'I tuoi dati personali',
				blocks: [
					{ p: 'Il sito non ti chiede niente e non ti traccia: né account, né moduli, né cookie, né misurazione delle visite. Le sue pagine non caricano nulla da altri servizi.' },
					{
						p: 'Resta una traccia, quella del fornitore di hosting. GitHub registra l’indirizzo IP di ogni visitatore per la sicurezza del suo servizio, che tu abbia un account o no. I repository dei pacchetti si trovano allo stesso indirizzo: il tuo gestore di pacchetti lascia la stessa traccia quando cerca un aggiornamento. L’editore del sito non ha accesso a questi registri e vede solo dei totali, come il numero di download di un file.'
					},
					{
						facts: [
							['Titolare del trattamento', `GitHub, Inc. (Stati Uniti) o GitHub B.V. (Prins Bernhardplein 200, 1097 JB Amsterdam, Paesi Bassi), secondo la sua [informativa sulla privacy](${HOST.privacy})`],
							['Dati', 'L’indirizzo IP e le informazioni tecniche che il tuo browser invia insieme a esso'],
							['Finalità', 'La sicurezza del servizio'],
							['Base giuridica', 'Il legittimo interesse di GitHub a proteggere il proprio servizio'],
							['Destinatari', 'GitHub e i suoi responsabili del trattamento'],
							['Durata', 'GitHub non indica una durata precisa per questi registri'],
							['Fuori dall’Europa', 'Possibile trasferimento verso gli Stati Uniti, nel quadro del Data Privacy Framework, a cui GitHub dichiara di aderire, o delle clausole contrattuali tipo della Commissione europea'],
							['I tuoi diritti', `Accesso, rettifica, cancellazione, limitazione e opposizione. Per questi registri la richiesta va rivolta a GitHub, che detiene i dati: privacy@github.com. Per tutto ciò che scrivi al progetto, va rivolta all’editore: vedi [Contatti e segnalazioni](#contact).`]
						]
					},
					{ p: 'Se la risposta non ti soddisfa, puoi [presentare un reclamo alla CNIL](https://www.cnil.fr/en/plaintes), l’autorità francese per la protezione dei dati, oppure all’autorità del tuo paese.' },
					{
						p: `Ciò che scrivi al progetto ${mail ? `per e-mail resta tra te e l’editore, che lo usa per risponderti e migliorare l’applicazione, nel suo legittimo interesse a far vivere il progetto. Per consultarlo, correggerlo, farlo cancellare o opporti a questo uso, scrivi a ${mailto(mail)}. Non serve alcun account.` : 'serve a risponderti e a migliorare l’applicazione, nel legittimo interesse dell’editore a far vivere il progetto.'}${source.issues ? ' Ciò che scrivi su GitHub è pubblico e porta il nome del tuo account; puoi modificare i tuoi messaggi o chiedere che uno venga rimosso.' : ''}`
					},
					{ p: 'L’applicazione lavora sul tuo computer. Non invia all’editore né statistiche d’uso né segnalazioni di errore.' },
					{ p: 'L’applicazione contatta il sito solo quando glielo chiedi: il pulsante «Cerca una nuova versione» lo fa una volta, e l’interruttore «Controlla una volta al giorno», spento finché non lo attivi, lo fa al massimo una volta al giorno mentre l’applicazione è in esecuzione. Una ricerca è una normale richiesta a openstentor.baptgosse.eu per il file `version.json`, che indica l’ultima versione. Porta il nome OpenStentor e nient’altro: né versione, né sistema, né identificatore. Come ogni visita al sito, lascia la traccia dell’host descritta sopra, il tuo indirizzo IP nei registri di GitHub. Non viene scaricato né installato nulla.' }
				]
			},
			{
				id: 'browser',
				title: 'Cosa resta nel tuo browser',
				blocks: [
					{ p: 'Il sito non usa alcun cookie. Conserva tre cose nel tuo browser, che non ne escono mai e non permettono di riconoscerti. Servono solo a fare ciò che chiedi: la legge non richiede quindi il tuo consenso e non compare nessun banner.' },
					{
						ul: [
							'**La lingua scelta**, quando scegli una lingua nel menu. Resta finché non cancelli i dati del sito nel browser (`site-language`, nel local storage).',
							'**Il tema scelto**, quando scegli sistema, chiaro o scuro nel menu. Resta altrettanto a lungo (`site-theme`, nel local storage).',
							'**La tua posizione nelle pagine**, per ritrovarla quando torni indietro. Sparisce con la scheda (chiavi `sveltekit`, nel session storage).'
						]
					}
				]
			},
			{
				id: 'reply',
				title: 'Diritto di replica',
				blocks: [
					{
						p: `Se questo sito ti nomina o si riferisce a te, puoi replicare qui gratuitamente. Chiedilo entro tre mesi dalla pubblicazione, ${named ? `scrivendo al direttore della pubblicazione ${mail ? `a ${mailto(mail)}` : 'nei modi indicati in [Contatti e segnalazioni](#contact)'}` : `scrivendo al [fornitore di hosting](${HOST.support}), che inoltra la richiesta all’editore`}.`
					}
				]
			},
			{
				id: 'licence',
				title: 'La licenza, il nome e il logo',
				blocks: [
					{
						p: `Il codice di ${NAME} e di questo sito è software libero, con licenza [Mozilla Public License 2.0](${source.file('LICENSE') ?? LICENCE_URL}). Puoi usarlo, studiarlo, modificarlo e condividerlo. Se distribuisci file che hai modificato, restano sotto questa licenza.`
					},
					{
						p: `Il nome ${NAME}, il logo, il disegno delle cinquanta barre e il motto non fanno parte di questa licenza: tutti i diritti sono riservati. Puoi condividere l’applicazione così com’è pubblicata, impacchettarla per una distribuzione e parlarne. Una versione modificata prende un altro nome e un altro logo. ${source.file('TRADEMARKS.md') ? `[Cosa è permesso, nel dettaglio](${source.file('TRADEMARKS.md')}).` : 'Il dettaglio di ciò che è permesso sarà pubblicato con il codice sorgente.'}`
					}
				]
			},
			{
				id: 'rode',
				title: 'RØDE e RØDECaster',
				blocks: [
					{ p: WORDS.independence },
					{ p: '**La console e il suo display.** La RØDECaster Pro II e la RØDECaster Duo sono progettate e prodotte da RØDE. OpenStentor le disegna, senza alcun logo, perché si riconosca l’apparecchio di RØDE che si sta controllando. Il display mostrato non è quello di RØDE: il progetto ne ha composto uno proprio. La licenza di OpenStentor non dà alcun diritto sull’aspetto di questi apparecchi.' },
					{ p: '**Parlare con la console.** Volevamo usare la nostra console su Linux. Abbiamo studiato come comunica, al solo scopo di realizzare un software compatibile con essa.' },
					{ p: '**Che cosa contiene il progetto.** OpenStentor non contiene alcun codice, immagine o suono dell’applicazione di RØDE. I nomi e i valori che la console usa per comunicare ci sono, perché non ne capisce altri.' },
					{ p: `**Sei titolare di un diritto su qualcosa che si trova qui?** ${mail ? `Scrivi a ${mailto(mail)}` : 'Scrivi al progetto ([Contatti e segnalazioni](#contact))'} indicando quale pagina o quale file. Ti risponderemo e toglieremo ciò che va tolto.` }
				]
			},
			{
				id: 'components',
				title: 'I software e il carattere usati',
				blocks: [
					{ p: 'Le pagine contengono three.js, Svelte, SvelteKit, devalue e clsx, con licenza MIT, e il carattere Radio Canada, con licenza SIL Open Font License 1.1. Grazie ai loro autori. [Leggi il testo di queste licenze](licences).' }
				]
			},
			{
				id: 'limits',
				title: 'Garanzie e responsabilità',
				blocks: [
					{ p: `${NAME} è offerto gratuitamente e così com’è, senza garanzia, alle condizioni delle sezioni 6 e 7 della licenza Mozilla.` },
					{
						p: 'Controlla un apparecchio fabbricato da altri. È giovane, alcune funzioni non sono ancora state provate su una console vera e un aggiornamento della console può cambiare ciò che funziona. Prima di una registrazione importante, tieni una copia delle tue impostazioni e fai una prova. L’[elenco delle funzioni](features) dice a che punto è ogni voce, e la guida spiega [come evitare che la console si blocchi](guide:linux#freeze).'
					},
					{ p: 'Le pagine di questo sito possono contenere errori, corretti appena noti. I link verso altri siti portano a pagine che l’editore non controlla.' },
					{ p: 'Nulla qui riduce i diritti che la legge ti riconosce, né la responsabilità che l’editore non può escludere, in particolare per colpa grave o dolo, o per danni alla persona.' }
				]
			},
			{
				id: 'contact',
				title: 'Contatti e segnalazioni',
				blocks: [
					{
						ul: [
							...(mail ? [`**Una domanda, un difetto, un errore in una pagina**: scrivi a ${mailto(mail)}. Non serve alcun account.`] : []),
							...(source.issues
								? [`**In pubblico**: [apri una segnalazione su GitHub](${source.issues}). Serve un account e chiunque può leggerla: non metterci password né dati personali.`]
								: mail
									? []
									: ['**Una domanda, un difetto, un errore in una pagina**: l’indirizzo di contatto del progetto sarà indicato qui prima dell’apertura del sito.']),
							...(mail
								? ['**Una falla di sicurezza o una questione privata**: scrivi allo stesso indirizzo, senza dettagli della falla nell’oggetto.']
								: source.issues
									? ['**Una falla di sicurezza o una questione privata**: apri una segnalazione che dica soltanto che vuoi parlarne in privato, senza dettagli.']
									: []),
							`**Un contenuto che ti sembra illecito o che tocca i tuoi diritti**: segnalalo ${mail ? 'allo stesso indirizzo' : source.issues ? 'allo stesso modo' : 'all’editore'}, oppure [direttamente al fornitore di hosting](${HOST.abuse}).`
						]
					}
				]
			},
			{
				id: 'accessibility',
				title: 'Accessibilità',
				blocks: [
					{
						p: `Il sito è pensato per essere usato con la tastiera e con uno screen reader. Rinuncia alle animazioni se il tuo sistema lo chiede e tutte le sue pagine seguono il tema chiaro o scuro del tuo sistema, oppure quello che scegli nel menu. Non è ancora stato fatto nessun audit: se qualcosa ti ostacola, ${mail ? `scrivi a ${mailto(mail)}` : '[faccelo sapere](#contact)'}, sarà trattato come un difetto del software.`
					}
				]
			}
		]
	};
};

export const LEGAL: LegalCopy = { slug: 'note-legali', write };
