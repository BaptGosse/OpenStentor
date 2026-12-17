import { NAME } from '#lib/brand.ts';
import type { BrandCopy } from '../types.ts';

export const BRAND: BrandCopy = {
	title: `Logo e identità visiva di ${NAME}`,
	description: `Come è nato il logo di ${NAME}, dal primo schizzo alle cinquanta barre della Voce, e tutti i file da scaricare: SVG, PNG, colori e linee guida.`,
	heading: 'Una manopola\ne il suo suono.',
	lead: `${NAME} mette una console intera nelle mani di tutti. Il suo logo mostra proprio quel gesto: giri una manopola e il suono risponde.`,
	kit: 'Scarica il kit',
	choose: 'Scegli un file',
	steps: {
		knob: {
			title: 'Prima, una manopola.',
			text: 'Una manopola nera, una tacca bianca e un anello che si apre dove punta la tacca. Quell’apertura è rimasta in tutti i disegni successivi. Il cerchio non si chiude mai. Il codice nemmeno.'
		},
		colours: {
			title: 'Poi i colori dei pad.',
			text: 'Un altro schizzo mostrava otto pad, ognuno con il suo colore. La manopola li ha presi in prestito, e il suo anello si è diviso in pezzi.'
		},
		sound: {
			title: 'Poi il suono.',
			text: 'Lì accanto, un anello di barre mostrava il suono da solo, senza niente al centro. Le due idee sono diventate una: una manopola in mezzo, e tutto intorno il suono che le risponde.'
		},
		bars: {
			title: 'Quindici, tredici o undici?',
			text: 'Il disegno è stato provato con quindici, tredici e undici barre. Ne sono rimaste tredici, con i colori dei pad. La più lunga è il doppio della più corta, e l’apertura segue la tacca: 45°, in alto a destra.'
		},
		voice: {
			title: 'Ora srotola l’anello.',
			text: 'Ed ecco la Voce. Nell’Iliade, Stentore è l’araldo dei Greci e grida forte quanto cinquanta uomini insieme: cinquanta barre, una sola voce. Open dice il resto: il codice è aperto e chiunque può partecipare.'
		}
	},
	aside: {
		title: 'Rimaste sul foglio.',
		text: 'Sono state disegnate anche altre idee, su bianco, su nero e piccole come in una scheda del browser. Eccone sei, accanto a quella che è rimasta.',
		kept: 'Una manopola e tredici barre',
		names: {
			onAir: 'In onda',
			capOnChannels: 'Un fader sui suoi canali',
			threeFaders: 'Tre fader',
			padOnAir: 'Un pad in onda',
			padsAndKnob: 'Otto pad intorno a una manopola',
			lamps: 'Una manopola e le sue spie di livello'
		}
	},
	colours: {
		title: 'Il colore è suono.',
		lead: 'Bianco, grigio chiaro e inchiostro occupano nove decimi della superficie. Il colore arriva quando qualcosa suona, si accende o si tocca.',
		text: 'Il primo progetto dell’interfaccia aveva quello che hanno tutte le app audio scure: uno sfondo quasi nero, un accento viola, schede arrotondate. Di un mixer non diceva niente. I colori dei canali hanno preso il posto dell’accento, e il viola ora serve solo per il pulsante principale e per i link.',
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
		title: 'Un carattere che viene dalla radio.',
		text: 'Radio Canada è stato disegnato per gli schermi di una radio pubblica. Le sue forme sono aperte, ha tutti gli accenti del francese e le sue cifre sono larghe uguali: un cronometro o un livello cambia senza tremare.',
		others: 'Non scrive né il russo né il cinese: in quelle pagine il sito gli affianca Onest e Noto Sans SC.',
		licence: 'È libero, con [licenza SIL Open Font](https://openfontlicense.org/). Lo trovi su [Google Fonts](https://fonts.google.com/specimen/Radio+Canada) o nel [suo repository](https://github.com/cbcrc/radiocanadafonts).'
	},
	files: {
		title: 'Prendi quello che ti serve.',
		text: 'Un SVG resta nitido a qualsiasi dimensione. I PNG hanno lo sfondo trasparente.',
		light: 'Sfondo chiaro',
		dark: 'Sfondo scuro',
		everything: { name: 'Tutto il kit', use: 'I loghi in SVG e PNG, i colori e le linee guida in inglese e in francese.' },
		guidelines: { name: 'Le linee guida', fr: 'In francese', en: 'In inglese' },
		tokens: 'Colori, dimensioni e durate, per il tuo codice',
		again: 'Gira ancora',
		items: {
			horizontal: { name: 'Logo orizzontale', use: 'Il primo da usare: il simbolo e il nome viaggiano insieme finché c’è spazio.' },
			stacked: { name: 'Logo verticale', use: 'Manifesti, adesivi, formati quadrati.' },
			mark: { name: 'Solo il simbolo', use: 'Icona, avatar, favicon. Da 40 px in su.' },
			small: { name: 'Simbolo per dimensioni piccole', use: 'Sotto i 40 px, un disegno a parte: nove barre, più spesse.' },
			oneColour: { name: 'Un solo colore', use: 'Incisione, timbro, stampa a un colore.' },
			animated: { name: 'Simbolo animato', use: 'L’apertura di un’applicazione o di un video, in 1,2 s.' },
			voice: { name: 'La Voce', use: 'Sempre intera, sempre in quest’ordine, mai deformata e mai al posto del logo.' }
		}
	},
	rules: {
		title: 'Aria intorno.',
		space: { title: 'Lo spazio libero', text: 'Almeno un raggio della manopola, su ogni lato.' },
		size: { title: 'La dimensione minima', text: 'Logo orizzontale: 120 px o 30 mm di larghezza. Simbolo: 16 px o 5 mm.' },
		name: { title: 'Il nome', text: `${NAME}, una sola parola, due maiuscole. Mai «Open Stentor», «OPENSTENTOR» o «OS».` },
		never: {
			title: 'Cosa non gli facciamo mai.',
			items: { recolour: 'Cambiargli i colori', tilt: 'Inclinarlo', stretch: 'Deformarlo', shadow: 'Aggiungergli un’ombra', close: 'Chiudere il cerchio', busy: 'Metterlo su uno sfondo affollato' }
		}
	},
	rights: {
		title: 'Cosa puoi farne.',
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
		more: 'Leggi il testo completo'
	}
};
