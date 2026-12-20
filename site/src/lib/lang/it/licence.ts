import { NAME } from '#lib/brand.ts';
import type { LicenceCopy } from '../types.ts';

export const LICENCE: LicenceCopy = {
	title: 'Licenza e diritti riservati',
	description: `Cosa ti permette di fare la Mozilla Public License 2.0 con il codice di ${NAME}, cosa chiede in cambio e cosa resta riservato, con esempi di riuso.`,
	heading: 'La licenza in parole semplici',
	lead: `Il codice di ${NAME} è software libero con licenza Mozilla Public License 2.0. Il nome e i segni non sono sotto questa licenza. Ecco cosa permette ciascuno, con esempi.`,
	advice: 'Questa pagina non è una consulenza legale: fanno fede solo i testi indicati in fondo.',
	mpl: {
		title: 'Il codice: Mozilla Public License 2.0',
		text: `Copre il codice sorgente di ${NAME}. La sua regola vale file per file: i file del progetto restano liberi, e ciò che scrivi tu resta tuo.`,
		may: {
			title: 'Puoi',
			items: [
				'Usarlo per qualsiasi scopo, a casa o al lavoro, senza pagare.',
				'Leggerlo, copiarlo, modificarlo e condividerlo, modificato o no.',
				'Unirlo al tuo codice in un programma più grande, e distribuire quel programma alle condizioni che scegli, purché i file del progetto restino sotto la MPL.',
				'Mettere sotto qualsiasi licenza i nuovi file che scrivi, se non contengono codice del progetto.',
				'Contare su una licenza di brevetto: ogni contributore concede anche i propri brevetti di cui il suo codice ha bisogno. Chi avvia una causa sostenendo che il software viola un brevetto perde i diritti che la licenza gli dava (sezione 5.2).'
			]
		},
		asks: {
			title: 'In cambio, quando lo condividi',
			text: 'Usarlo, o modificarlo per te, non chiede nulla. Queste condizioni valgono quando dai una copia ad altri, come codice sorgente o come programma.',
			items: [
				'I file del progetto che condividi, modificati o no, restano sotto la MPL 2.0.',
				'Chi riceve il programma da te può avere il codice sorgente di quei file, al massimo al costo dell’invio, e tu gli dici come.',
				'Conserva le note: la licenza, le righe di copyright e le esclusioni di garanzia restano come sono (sezione 3.4).',
				'Non limitare i diritti che la licenza dà a chi lo riceve da te.'
			]
		},
		not: {
			title: 'Cosa non dà',
			items: [
				'Nessun diritto sul nome, sul logo o sugli altri segni del progetto: lo dice la licenza stessa (sezione 2.3).',
				'Nessuna garanzia: il software è fornito così com’è, e i suoi contributori non rispondono di ciò che fa (sezioni 6 e 7).'
			]
		}
	},
	reserved: {
		title: 'Cosa resta riservato',
		text: 'Questi elementi non sono sotto la MPL. Appartengono a {holder}, tutti i diritti riservati. [La pagina del logo](brand) offre i loro file e le regole per usarli.',
		items: [`Il nome ${NAME}.`, 'Il suo logo, la manopola con le sue tredici barre.', 'La Voce, le cinquanta barre.', 'Il suo motto.', 'I disegni in `assets/logo` e `assets/icons`, e le linee guida in `docs/brand`.'],
		tokens: 'Gli altri file di queste cartelle, `tokens.css`, `tokens.json` e gli script, sono sotto la licenza del codice.',
		consoles: 'Le console disegnate nell’applicazione, nelle sue immagini e nelle linee guida sono prodotti di RØDE. Il loro aspetto non è nostro: niente qui, e niente nella licenza del codice, ti dà un diritto su di esso.'
	},
	examples: {
		title: 'Esempi',
		text: 'Ogni risposta viene dalla MPL 2.0 e da `TRADEMARKS.md`. «Prima chiedi» vuol dire che ti serve un permesso scritto.',
		verdicts: { yes: 'Sì', if: 'Sì, se', ask: 'Prima chiedi' },
		cases: {
			use: { case: 'Usarlo per trasmissioni che rendono, o al lavoro', answer: 'Usarlo non chiede nulla, qualunque sia lo scopo.' },
			package: { case: 'Preparare un pacchetto per una distribuzione Linux o uno store', answer: 'Con il suo nome e la sua icona, e solo le modifiche che il pacchetto richiede. Indica dove trovare il codice sorgente, comprese le tue patch.' },
			video: { case: 'Fare un video tutorial che mostra l’applicazione', answer: 'Mostrarla, spiegarla e nominarla non richiede permesso. Il nome e il logo possono apparire così come sono.' },
			article: { case: 'Scrivere un articolo con il logo', answer: 'Prendi i file della [pagina del logo](brand) e usali così come sono disegnati, secondo le sue regole.' },
			fork: {
				case: 'Pubblicare una tua versione, con un altro nome e un’altra icona',
				answer: `I file del progetto che hai modificato restano sotto la MPL, con il loro codice sorgente disponibile. La tua versione prende un suo nome, una sua icona e un suo identificatore di applicazione, e può dire di essere «basata su ${NAME}».`
			},
			file: {
				case: 'Mettere uno dei suoi file, o un intero crate, in un altro programma, anche chiuso',
				answer: 'Quel codice resta sotto la MPL: conserva le sue note, e rendi disponibile il suo codice sorgente, con le tue modifiche, a chi riceve il tuo programma. I tuoi file possono avere la licenza che scegli.'
			},
			support: { case: 'Vendere assistenza o installazione', answer: `Rendi chiaro che l’offerta viene solo da te (sezione 3.5), fai pagare il tuo lavoro e non ${NAME} stesso, e non far credere che il progetto ti approvi.` },
			renamed: { case: `Pubblicare una versione modificata che si chiama ancora ${NAME}`, answer: 'Una versione modificata prende un suo nome, una sua icona e un suo identificatore di applicazione. Solo le modifiche che il pacchetto richiede tengono il nome.' },
			sell: { case: `Vendere ${NAME}, o un prodotto costruito su di esso, con il suo nome o il suo logo`, answer: 'La licenza del codice permette la vendita, ma il nome e i segni richiedono un permesso scritto.' },
			approved: { case: 'Presentare il tuo prodotto come sostenuto o approvato dal progetto', answer: `Serve un permesso scritto. Dire in semplice testo che «funziona con ${NAME}» non lo richiede.` },
			signs: { case: 'Usare il logo, la Voce o il motto per un tuo progetto', answer: 'Appartengono al loro titolare, tutti i diritti riservati, e non sono sotto la MPL.' }
		}
	},
	texts: {
		title: 'I testi che fanno fede',
		licence: 'La Mozilla Public License 2.0, per intero',
		faq: 'Domande e risposte sulla MPL 2.0, di Mozilla',
		trademarks: '`TRADEMARKS.md`, le regole del nome e dei segni',
		credits: 'Le opere di altri in queste pagine mantengono le loro licenze: vedi [le opere di terzi](credits).'
	}
};
