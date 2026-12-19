import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo e identità visiva di ${NAME}`,
	description: `Come è nato il logo di ${NAME}, dal primo schizzo alle cinquanta barre della Voce, e tutti i file da scaricare: SVG, PNG, colori e linee guida.`,
	heading: 'Logo e\nkit del marchio',
	lead: `Il logo è una manopola circondata da barre di suono. Su una console giri una manopola e senti il risultato, e ${NAME} ti permette di fare lo stesso da un computer.`,
	kit: 'Scarica il kit',
	choose: 'Scegli un file',
	steps: {
		knob: {
			title: 'Il primo disegno',
			text: 'Era una manopola nera con una tacca bianca, dentro un anello lasciato aperto dove punta la tacca. Ogni disegno successivo ha tenuto quell’apertura, per ricordare che il codice è aperto.'
		},
		colours: {
			title: 'I colori dei pad',
			text: 'Un altro schizzo mostrava otto pad, ognuno con il suo colore. La manopola ha preso quei colori e il suo anello è stato diviso in pezzi.'
		},
		sound: {
			title: 'Le barre del suono',
			text: 'C’era anche un anello di barre che rappresentava il suono, con il centro vuoto. La manopola è stata messa al centro e le barre hanno preso il posto del suo anello.'
		},
		bars: {
			title: 'Tredici barre',
			text: 'Tredici è il numero delle note di un’ottava, da un do al successivo: dodici semitoni, poi di nuovo la prima nota, un’ottava sopra. L’anello segue quell’ottava. La prima e l’ultima barra hanno la stessa lunghezza, come i due do. La più lunga è il doppio della più corta, così come una nota un’ottava sopra vibra due volte più in fretta. I colori dei pad fanno un giro del cerchio dei colori, dall’arancione al rosso, e l’apertura segue la tacca, a 45° in alto a destra.'
		},
		voice: {
			title: 'La Voce',
			text: 'È l’anello srotolato, con cinquanta barre. Il numero viene dall’Iliade, dove Stentore, l’araldo dei Greci, grida forte quanto cinquanta uomini insieme. Il software porta il suo nome, con «Open» davanti perché il codice è aperto e chiunque può partecipare.'
		}
	},
	colours: {
		title: 'Colori',
		lead: 'Bianco, grigio chiaro e inchiostro occupano nove decimi della superficie. I colori vivaci compaiono solo su ciò che suona o si accende e su ciò che puoi toccare.',
		text: 'Il primo progetto dell’interfaccia somigliava a tante app audio scure: sfondo quasi nero, un accento viola e schede arrotondate. Non faceva pensare a un mixer. Per questo i colori dei canali hanno preso il posto dell’accento, e il viola ora si usa solo per il pulsante principale e per i link.',
		press: 'Premi un colore per copiarne il valore.',
		copied: '{value} copiato',
		names: { paper: 'Carta', mist: 'Nebbia', ink: 'Inchiostro', graphite: 'Grafite', violet: 'Viola', blue: 'Blu', teal: 'Turchese', green: 'Verde', sun: 'Sole', coral: 'Corallo', raspberry: 'Lampone' },
		roles: {
			ground: 'Lo sfondo',
			second: 'Il secondo sfondo',
			text: 'Il testo, e lo sfondo scuro',
			soft: 'Il testo secondario',
			action: 'Il pulsante principale e i link',
			titles: 'Titoli grandi su carta, testo su inchiostro',
			shapes: 'Forme su carta, testo su inchiostro'
		}
	},
	typeface: {
		title: 'Il carattere',
		text: 'Radio Canada è stato disegnato per gli schermi di una radio pubblica. Le lettere hanno forme aperte e ci sono tutti gli accenti del francese. Poiché le cifre hanno tutte la stessa larghezza, un orologio o un livello possono scorrere senza che il testo si muova.',
		others: 'Non ha il russo né il cinese. In queste due lingue il sito usa anche Onest e Noto Sans SC.',
		licence: 'È libero, con [licenza SIL Open Font](https://openfontlicense.org/). Lo trovi su [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) o nel [suo repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'File da scaricare',
		text: 'Gli SVG restano nitidi a qualsiasi dimensione e i PNG hanno lo sfondo trasparente.',
		light: 'Sfondo chiaro',
		dark: 'Sfondo scuro',
		everything: { name: 'Tutto il kit', use: 'I loghi in SVG e PNG, i colori e le linee guida in inglese e in francese.' },
		guidelines: { name: 'Le linee guida', fr: 'In francese', en: 'In inglese' },
		tokens: 'Colori, dimensioni e durate, per il tuo codice',
		again: 'Riproduci di nuovo',
		items: {
			horizontal: { name: 'Logo orizzontale', use: 'Il primo da usare, quando c’è spazio per il nome.' },
			stacked: { name: 'Logo verticale', use: 'Manifesti, adesivi, formati quadrati.' },
			mark: { name: 'Solo il simbolo', use: 'Icona, avatar, favicon. Da 40 px in su.' },
			small: { name: 'Simbolo per dimensioni piccole', use: 'Sotto i 40 px, un disegno a parte: nove barre, più spesse.' },
			oneColour: { name: 'Un solo colore', use: 'Incisione, timbro, stampa a un colore.' },
			greyscale: { name: 'Logo in scala di grigi', use: 'Stampa in bianco e nero, un documento o un giornale senza colore. Ogni barra mantiene la sua sfumatura.' },
			greyMark: { name: 'Marchio in scala di grigi', use: 'Il marchio da solo, per gli stessi usi, da 40 px.' },
			animated: { name: 'Simbolo animato', use: 'L’apertura di un’applicazione o di un video, in 1,2 s.' },
			voice: { name: 'La Voce', use: 'Usala intera e senza deformarla, con le barre in quest’ordine. Non sostituisce il logo.' }
		}
	},
	rules: {
		title: 'Come usarlo',
		space: { title: 'Lo spazio libero', text: 'Lascia almeno un raggio della manopola su ogni lato.' },
		size: { title: 'La dimensione minima', text: 'Logo orizzontale: 120 px o 30 mm di larghezza. Simbolo: 16 px o 5 mm.' },
		name: { title: 'Il nome', text: `${NAME}, una sola parola, due maiuscole. Mai «Open Stentor», «OPENSTENTOR» o «OS».` },
		never: {
			title: 'Cosa evitare',
			items: { recolour: 'Cambiargli i colori', tilt: 'Inclinarlo', stretch: 'Deformarlo', shadow: 'Aggiungergli un’ombra', close: 'Chiudere il cerchio', busy: 'Metterlo su uno sfondo affollato' }
		}
	},
	rights: {
		title: 'Cosa puoi farne',
		text: 'Il codice è software libero, con licenza MPL 2.0. Il nome, il logo, la Voce, il motto e le linee guida non ne fanno parte: appartengono al loro autore, tutti i diritti riservati. I file tokens.css e tokens.json seguono invece la licenza del codice.',
		may: {
			title: 'Senza chiedere',
			items: [
				`Usare e condividere ${NAME} così come è pubblicato qui, con il suo nome e il suo logo, gratuitamente.`,
				'Preparare un pacchetto per una distribuzione o uno store, con le modifiche che questo richiede.',
				`Scriverne, insegnarlo, mostrarlo e dire, in semplice testo, che il tuo lavoro è «basato su ${NAME}» o «funziona con ${NAME}».`
			]
		},
		ask: {
			title: 'Solo con un permesso scritto',
			items: [
				'Pubblicare una versione modificata con questo nome, con un nome che si può confondere con questo, o con questi segni. Una versione modificata prende un suo nome, una sua icona e un suo identificatore di applicazione.',
				`Vendere ${NAME}, o un prodotto costruito su di esso, con questo nome o con questi segni.`,
				'Far credere che il progetto sostenga o approvi il tuo prodotto.'
			]
		},
		more: 'Leggi il testo completo',
		licence: 'La licenza in parole semplici, con esempi'
	}
};
