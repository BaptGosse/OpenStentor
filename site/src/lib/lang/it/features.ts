import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { FeaturesCopy } from '../types.ts';

export const FEATURES: FeaturesCopy = {
	title: `Funzioni di ${NAME} per il ${COMPATIBLE}`,
	description: `Le funzioni del ${COMPATIBLE}: cosa funziona oggi in ${NAME} su Linux, cosa è ancora in prova e cosa si può fare solo sulla console.`,
	heading: 'Funzioni',
	lead: `Qualche pagina dell’applicazione, poi l’elenco di tutto quello che fa la console e di quanto ne copre ${NAME}. «Simulatore» vuol dire che la funzione va con la console simulata integrata, ma non è ancora stata confermata su una console vera. «Solo console» vuol dire che al computer non resta niente da fare.`,
	looks: {
		pads: {
			title: 'I suoni dei pad',
			text: 'Puoi tagliare il silenzio, aggiungere una dissolvenza all’inizio o alla fine, cambiare il gain e scegliere cosa succede quando premi. I pad sono disposti come sulla console, con i loro colori.',
			alt: 'La pagina Pad: gli otto pad colorati di un banco e il suono «Applause», con le maniglie di taglio e di dissolvenza, il gain e cosa succede quando premi.'
		},
		mixes: {
			title: 'Un mix per ogni uscita',
			text: 'Scegli le cuffie, le casse o una chiamata, poi alza o abbassa quello che si sente lì. Quando il cursore è solo un contorno, la sorgente segue il suo fader. Quando è bianco, ha un livello separato in quel mix.',
			alt: 'La pagina Mix: in alto cuffie, casse e chiamate, poi un fader per ogni sorgente che si sente nelle prime cuffie.'
		},
		recordings: {
			title: 'Registrazione',
			text: 'Mentre la console registra, il tempo compare in grande, con le ore che restano sulla scheda. Accanto c’è l’elenco delle registrazioni: spunta quelle che vuoi copiare sul computer.',
			alt: 'La pagina Registrazioni mentre la console registra: un anello rosso attorno al tempo, con Stop e Marker, e l’elenco delle registrazioni sulla scheda.'
		},
		cuts: {
			title: 'Tagliare una registrazione',
			text: 'Riascolta la tua copia, taglia l’inizio, la fine o un passaggio, poi esporta il risultato al volume che chiedono le piattaforme di podcast. I tagli valgono solo per l’esportazione, quindi la copia resta intera.',
			alt: 'Un episodio aperto nella pagina Registrazioni: la forma d’onda a colori, con i marcatori, i passaggi già tagliati e un altro che sta per sparire.'
		},
		computer: {
			title: 'Un’applicazione per fader',
			text: 'Trascina la musica o il gioco sul fader che vuoi. Ogni applicazione mantiene anche il proprio volume. Serve Linux, con PipeWire.',
			alt: 'La pagina Computer: una colonna per ogni fader, con le applicazioni che suonano lì e il volume di ognuna.'
		},
		shows: {
			title: 'Show salvati',
			text: 'Uno show appare come un disegno della console, con i fader al loro posto e i pad colorati. Puoi confrontarlo con le impostazioni attuali prima di ripristinarlo.',
			alt: 'La pagina Shows: due show salvati e il disegno della console come la imposterebbe «Solo».'
		}
	},
	today: 'Cosa funziona oggi',
	point: 'L’elenco completo',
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
