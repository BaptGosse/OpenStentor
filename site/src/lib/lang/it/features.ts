import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Funzioni di ${NAME} per il ${COMPATIBLE}`,
	description: `Tutte le funzioni del ${COMPATIBLE}: cosa copre ${NAME} oggi, cosa funziona solo nei test e cosa resta sulla console.`,
	heading: 'Funzioni',
	lead: `Cosa sa fare la console e a che punto è ${NAME} su ciascuna funzione. «Simulatore» vuol dire che la funzione va con la console simulata integrata, ma non è ancora stata confermata su una console vera. «Solo console» vuol dire che al computer non resta niente da fare.`,
	looks: {
		pads: {
			title: 'Dai forma a ogni suono.',
			text: 'Taglia il silenzio, aggiungi le dissolvenze in entrata e in uscita e decidi cosa succede quando premi. I pad stanno dove li cercano le dita, con i colori della console.',
			alt: 'La pagina Pad: gli otto pad colorati di un banco e il suono «Applause», con le maniglie di taglio e di dissolvenza, il gain e cosa succede quando premi.'
		},
		mixes: {
			title: 'Decidi cosa devono sentire.',
			text: 'Scegli un’uscita, poi regola il suo mix. Un cursore disegnato solo nel contorno segue il suo fader. Uno bianco ha un livello tutto suo, solo per quelle orecchie.',
			alt: 'La pagina Mix: in alto cuffie, casse e chiamate, poi un fader per ogni sorgente che si sente nelle prime cuffie.'
		},
		recordings: {
			title: 'Si vede che sta registrando.',
			text: 'Il tempo, in grande, dentro un anello che conta i secondi, e quante ore restano sulla scheda. Spunta le registrazioni che ti servono e copiale.',
			alt: 'La pagina Registrazioni mentre la console registra: un anello rosso attorno al tempo, con Stop e Marker, e l’elenco delle registrazioni sulla scheda.'
		},
		cuts: {
			title: 'Togli quello che è andato storto.',
			text: 'Riascolta la tua copia, taglia l’inizio, la fine o un passaggio ed esportala al volume richiesto dai podcast. La copia in sé non cambia mai.',
			alt: 'Un episodio aperto nella pagina Registrazioni: la forma d’onda a colori, con i marcatori, i passaggi già tagliati e un altro che sta per sparire.'
		},
		computer: {
			title: 'Un fader per ogni applicazione.',
			text: 'Trascina la musica, il gioco o la chiamata sul fader che preferisci. Ognuna mantiene il proprio volume. Per Linux, con PipeWire.',
			alt: 'La pagina Computer: una colonna per ogni fader, con le applicazioni che suonano lì e il volume di ognuna.'
		},
		shows: {
			title: 'Guarda uno show prima di richiamarlo.',
			text: 'Ogni show è disegnato come sarebbe la console. Confrontalo con quello che hai adesso, poi ripristinalo.',
			alt: 'La pagina Shows: due show salvati e il disegno della console come la imposterebbe «Solo».'
		}
	},
	today: 'Cosa funziona oggi',
	point: 'Punto per punto',
	state: 'Stato',
	all: 'Tutte',
	states: { available: 'Disponibile', partial: 'Parziale', planned: 'Prevista', 'out-of-scope': 'Non in programma', 'console-only': 'Solo console' },
	search: 'Cerca tra le funzioni',
	shown: { one: '{count} funzione mostrata', other: '{count} funzioni mostrate' },
	feature: 'Funzione',
	stateIn: `Stato in ${NAME}`,
	notes: 'Note',
	simulator: 'Simulatore',
	where: {
		console: 'Solo sulla console',
		app: 'Solo nell’app ufficiale',
		both: 'Sulla console e nell’app ufficiale',
		none: 'Negli strumenti ufficiali non c’è',
		tree: 'Solo nello stato della console',
		article: 'articolo di aiuto'
	},
	since: {
		launch: 'dal lancio',
		firmware: 'dal firmware {version}',
		app: 'dall’app {version}',
		duo: 'dal lancio del Duo',
		beta: 'beta',
		persistent: 'persistente',
		moreControl: 'più controllo dal {version}',
		final: 'definitivo nel {version}'
	},
	nothing: 'Nessuna funzione corrisponde. Togli una parola o scegli «Tutte».',
	leftOut: 'Escluso di proposito'
};
