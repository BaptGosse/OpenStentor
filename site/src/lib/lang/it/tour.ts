import { NAME } from '#lib/brand.ts';
import type { TourCopy } from '../types.ts';

export const TOUR: TourCopy = {
	title: `Visita guidata di ${NAME}`,
	description: `${NAME} pagina per pagina, in immagini dell’applicazione: console, canali, pad, mix, registrazioni, show, audio del computer, trasmissione e impostazioni.`,
	heading: 'Visita guidata dell’applicazione',
	lead: 'Ecco le pagine dell’applicazione, come appaiono con la console simulata. Ogni immagine segue il tuo tema chiaro o scuro.',
	simple: 'Modalità semplice',
	advanced: 'Modalità avanzata',
	advancedNote: 'La modalità avanzata mostra più comandi e i valori che la console conserva. Non sposta mai nulla da sola.',
	pages: {
		console: {
			title: 'Console',
			text: 'La prima pagina mostra la tua console com’è adesso: i sei canali, i loro livelli e i loro tasti. Scegli un canale per regolarlo.',
			alt: 'La pagina Console: un disegno della console con i suoi fader, i livelli e i tasti.'
		},
		channels: {
			title: 'Canali',
			text: 'Scegli la sorgente, il microfono e l’elaborazione della voce, e guarda il livello mentre parli. La pagina ti avvisa quando un canale satura o un microfono a condensatore non ha i 48 V.',
			alt: 'La pagina Canali: la manopola del guadagno cerchiata dal suo livello, la sorgente, il microfono e l’elaborazione della voce.'
		},
		pads: {
			title: 'Pad',
			text: 'I pad sono disposti come sulla console, con i loro colori. Sceglierne uno permette di tagliarne il suono, regolarne il guadagno e decidere che cosa fa una pressione.',
			alt: 'La pagina Pad: gli otto pad colorati di un banco e le impostazioni del suono di uno di essi.'
		},
		mixes: {
			title: 'Mix',
			text: 'Scegli un’uscita: cuffie, altoparlanti, il computer o una chiamata. Una riga grigia sotto il titolo dice chi la sente e cosa significa la sua modalità. Alza o abbassa ciò che sente; una sorgente può seguire il suo fader o avere un livello suo in quel mix.',
			alt: 'La pagina Mix: in alto le uscite, una riga che dice chi sente quella scelta e un fader per ogni sorgente.'
		},
		recordings: {
			title: 'Registrazioni',
			text: 'Guarda le registrazioni sulla scheda, copia sul computer quelle che selezioni e ascolta una copia con «Ascolta su questo computer». Mentre la console registra, il tempo appare grande, con ciò che resta sulla scheda.',
			alt: 'La pagina Registrazioni: l’elenco delle registrazioni della scheda e i comandi per copiarle.'
		},
		shows: {
			title: 'Show',
			text: 'Uno show è una configurazione della console che hai salvato. Confrontalo con le impostazioni attuali prima di ripristinarlo.',
			alt: 'La pagina Show: gli show salvati e un disegno della console come la imposterebbe uno di essi.'
		},
		computer: {
			title: 'Audio del computer',
			text: 'Quattro schede. Riproduzione: ogni canale della console è una banda, e ogni applicazione una riga con il suo volume e il suo tasto mute; trascina una riga su un’altra banda. Canali virtuali: un microfono fatto dei tuoi canali, pulito per Discord o OBS. Microfoni e Verifiche completano il quadro. La riproduzione richiede Linux con PipeWire.',
			alt: 'La pagina Computer, scheda Riproduzione: una banda per ogni canale della console, con una riga per ogni applicazione che ci suona.'
		},
		broadcast: {
			title: 'Trasmissione',
			text: 'Tutto ciò che esce dall’applicazione, in quattro schede: Radio, Rete locale, Mix e Ospiti. La riga in alto dice cosa è in onda, con un tasto che lo ferma. Radio si apre sul tasto per andare in onda, poi i server come righe. Subito dopo, la pagina OBS cambia le scene dai pad e avvia le composizioni.',
			alt: 'La pagina Trasmissione, scheda Radio: il tasto per andare in onda, il nome del programma e l’elenco dei server radio.'
		},
		settings: {
			title: 'Impostazioni',
			text: 'Tutto ciò che riguarda la console e l’applicazione sta in un unico elenco, con una ricerca in alto. Scrivi una parola come «notte» e l’impostazione corrispondente compare per prima.',
			alt: 'La pagina Impostazioni: il campo di ricerca, l’elenco delle sezioni e la sezione aperta.'
		}
	},
	extras: {
		network: {
			title: 'Rete locale',
			text: 'Una riga per ogni modo di ascoltare: un interruttore, cosa fa attivarlo e per chi, il suo stato a parole, il suo indirizzo e «Copia l’indirizzo». Le sue impostazioni si aprono sul posto.',
			alt: 'La scheda Rete locale con la prima riga attiva: il suo indirizzo, il tasto che lo copia e le sue impostazioni aperte sotto.'
		},
		desk: {
			title: 'Mix, fatti su questo computer',
			text: 'La scheda Mix è un banco di missaggio per questo computer: una striscia per ogni canale della console, con il suo tasto, il suo fader, il suo indicatore e il suo tasto mute, e un master. Un mix può essere ciò che la radio o un’uscita invia.',
			alt: 'La scheda Mix di Trasmissione: una striscia per ogni canale della console e la striscia master.'
		},
		deskAdvanced: {
			title: 'Il banco in modalità avanzata',
			text: 'La modalità avanzata aggiunge un panning sotto ogni tasto e il limiter. Sotto il banco arrivano gli effetti di un canale, il ritardo del mix e i suoi preset.',
			alt: 'La scheda Mix di Trasmissione in modalità avanzata: il panning di ogni canale e, sotto il banco, gli effetti di un canale.'
		}
	}
};
