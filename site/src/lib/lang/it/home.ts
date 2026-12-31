import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: app gratuita e open source per il ${COMPATIBLE}`,
	description: `App gratuita e open source per controllare il ${COMPATIBLE} da Linux: microfoni, fader, mix, pad, registrazioni. Windows e macOS: ancora in prova.`,
	note: 'Progetto indipendente, non affiliato a RØDE.',
	pictured: `${COMPATIBLE} di RØDE`,
	plain: `${NAME} è un software libero e gratuito per controllare il tuo ${COMPATIBLE}.`,
	console: 'Console simulata',
	screen: `La pagina di un canale in ${NAME}: una grande manopola del gain a 39 dB, circondata dal livello della voce, poi la sorgente, il microfono e il preset della voce.`,
	film: { skip: 'Salta il filmato', again: 'Rivedi il filmato' },
	controls: { record: 'Registra', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { title: 'Suona\nbene.', text: `App gratuita e open source per il ${COMPATIBLE}` },
		voice: {
			title: 'Imposta il microfono',
			text: `Scegli il modello di microfono e parla: ${NAME} ti suggerisce un gain. L’interruttore dei 48 V, i filtri e il compressore sono nella stessa pagina, con i nomi che usa la console.`
		},
		faders: {
			title: 'Muovi i fader da entrambe le parti',
			text: 'Muovi un fader sulla console e si muove anche sullo schermo. Muovilo sullo schermo e il suono lo segue. I tre fader virtuali sono disegnati accanto ai sei veri.'
		},
		mixes: {
			title: 'Scegli cosa sente ognuno',
			text: 'Cuffie, casse, diretta, chiamate: ogni uscita ha il suo mix. Se un ospite sente l’eco della propria voce, toglila da quello che gli torna indietro.'
		},
		pads: {
			title: '64 pad da riempire',
			text: `Scegli un file dal computer, taglialo e dai un colore al pad. MP3, FLAC o altro, ${NAME} lo converte per la console.`
		},
		obs: {
			title: 'Comanda OBS dalla console',
			text: 'Un pad manda in onda una scena e resta acceso finché la si vede. Un altro avvia la diretta o la registrazione, e un fader regola il volume di una sorgente di OBS.'
		},
		everywhere: {
			title: 'Manda il suono della console ovunque',
			text: 'A una radio online o a ogni dispositivo di casa, con il mix della console o il tuo.'
		},
		guests: {
			title: 'Fai entrare un ospite con un link',
			text: 'Lo apre nel browser, senza account e senza installare nulla, e la sua voce arriva su un fader. La regia ti risponde con l’interfono.'
		},
		record: {
			title: 'Copia le registrazioni senza togliere la scheda',
			text: 'Avvia la registrazione dal computer o dalla console, poi copia i file con il cavo USB.'
		},
		app: {
			title: 'Una pagina per canale',
			text: 'La modalità semplice mostra il gain, il microfono e un preset. Quella avanzata aggiunge l’EQ, il compressore e tutto il resto.'
		},
		setup: {
			title: 'Tutta la console in un file',
			text: 'Quando canali, mix e pad sono come li vuoi, salva tutto. Più avanti puoi confrontare il file o rimettere tutto com’era. Le password restano fuori, a meno che tu non le chieda.'
		},
		apps: {
			title: 'Abbassa il gioco, non gli amici.',
			text: `Su Linux ogni applicazione può avere il suo fader: la musica su uno, Discord su un altro.`
		},
		download: { title: `Scarica ${NAME}`, text: '' }
	},
	obs: { scenes: ['Camera', 'Gioco', 'Schermo', 'Pausa'], live: 'In onda' },
	everywhere: {
		places: [
			['Radio online', 'Icecast, SHOUTcast, AzuraCast'],
			['Rete locale', 'VLC, VBAN, RTSP, NDI®'],
			['Telefono', 'un link da aprire nel browser'],
			['OBS', 'ogni canale sulla sua traccia, con il suo nome']
		],
		notice: 'NDI® è un marchio registrato di Vizrt NDI AB.',
		guides: 'Le guide passo passo'
	},
	channels: ['Voce', 'Ospite', 'Web', 'Chat', 'Gioco', 'Musica']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Scarica', soon: 'In arrivo', file: 'Scarica per {name}' },
	title: 'Il file per il tuo sistema',
	text: 'Non serve creare nessun account e le tue impostazioni restano sul computer.',
	soonPrivate: 'I primi pacchetti sono in preparazione. Il codice sorgente sarà pubblicato con la prima versione.',
	soonText: `I primi pacchetti sono in preparazione. Nel frattempo puoi compilare ${NAME} dal codice sorgente.`,
	unknownText: 'GitHub non ha risposto quando è stata generata questa pagina, perciò manca l’elenco dei file.',
	beta: 'Questa è una beta e finora poco è stato provato su una console vera. Non usarla per la prima volta durante una diretta e salva prima le tue impostazioni.',
	betaShort: 'Versione beta',
	system: 'Sistema',
	family: 'Distribuzione',
	bsd: 'Quale BSD',
	processor: 'Processore',
	systems: { linux: 'Linux', windows: 'Windows', macos: 'macOS', bsd: 'BSD' },
	families: { debian: 'Debian, Ubuntu', fedora: 'Fedora', rhel: 'RHEL, AlmaLinux, Rocky', suse: 'openSUSE', arch: 'Arch', alpine: 'Alpine, postmarketOS', void: 'Void', slackware: 'Slackware', nix: 'NixOS, Nix', other: 'Un’altra' },
	bsds: { freebsd14: 'FreeBSD 14', freebsd15: 'FreeBSD 15', openbsd: 'OpenBSD', netbsd: 'NetBSD', dragonfly: 'DragonFly BSD' },
	distribution: 'La tua distribuzione',
	distributionHint: 'Scrivi il suo nome, per esempio Ubuntu o Bazzite',
	needsFrom: 'Versione minima: {base} {from}.',
	install: { title: 'Installare il file', text: 'Esegui questo nella cartella in cui hai salvato il file. Installa il file e ciò che serve, e non si aggiorna da solo.' },
	nix: { title: 'Con Nix', text: 'Non c’è nessun file da scaricare: Nix compila il programma dal codice sorgente del progetto. La guida mostra il modulo NixOS, che installa anche la regola di accesso e la protezione dal blocco.' },
	more: 'Altri file per questo computer:',
	processors: { 'x86-64': 'Intel o AMD, 64 bit', arm64: 'ARM, 64 bit', armv7: 'ARM, 32 bit', riscv64: 'RISC-V', x86: 'Intel o AMD, 32 bit' },
	preparing: 'Il file per {name} è in preparazione.',
	repository: { title: 'Con il tuo gestore di pacchetti', text: `È il modo consigliato. Questi comandi aggiungono il repository firmato di packages.baptgosse.eu, che offre anche altri programmi, e installano una versione già compilata. Gli aggiornamenti arrivano poi insieme a quelli del sistema.` },
	setup: 'Un solo file per tutti i processori',
	portable: { exe: 'Programma portatile', exeText: 'Un solo file per una chiavetta USB o un computer su cui non si può installare. Tiene le sue impostazioni accanto a sé.', zip: 'Archivio', zipText: 'Neanche qui c’è nulla da installare, e contiene anche il programma da riga di comando (bin\\openstentor.exe).' },
	store: 'Scaricalo da Microsoft Store',
	mac: 'Un’unica applicazione per i chip Apple e per Intel.',
	bsdNote: 'Provato in una macchina virtuale, senza console. Solo FreeBSD può raggiungere una console, tramite hidraw; gli altri sistemi aprono l’interfaccia con la console simulata.',
	arch: 'Su Arch, crea il pacchetto con la ricetta del repository.',
	source: 'Compila dal sorgente',
	sourceText: 'Serve Rust 1.92 o successivo. Aggiungi --demo per provarlo senza console.',
	checksum: 'Somma di controllo',
	copy: 'Copia',
	copied: 'Copiato',
	next: 'Dopo l’installazione',
	steps: [
		{ title: 'Proteggi la console', text: 'La console può bloccarsi quando un programma smette di ascoltarla. I pacchetti rpm, deb e Arch installano un piccolo guardiano che lo evita, e non c’è nulla da impostare. L’AppImage non può installarlo: in quel caso segui la guida all’installazione.' },
		{ title: 'Collega la console', text: `Collega la porta USB 1 al computer e apri ${NAME}, che la trova da solo.` }
	],
	guide: 'Guida all’installazione',
	every: 'Tutti i file',
	needsScript: 'Tutti i file sono nella pagina dei download.',
	compatible: {
		title: 'Compatibilità',
		rows: [
			['Console', `${COMPATIBLE}, studiato con il firmware 1.7.7. Il Duo non è stato provato.`],
			['Linux', 'Intel e AMD, 64 bit, provato con una console. ARM, 32 bit e RISC-V: mai provati.'],
			['Windows e macOS', 'Aperto su macchine di prova, mai con una console.'],
			['BSD', 'Provato in una macchina virtuale, senza console.'],
			['Applicazioni sui fader', 'Linux con PipeWire.'],
			['Aggiornamenti del firmware', 'Si fanno ancora dalla console o con l’applicazione ufficiale.']
		],
		state: `${NAME} è ancora giovane e alcune impostazioni sono state provate solo su una console simulata. L’elenco delle funzioni dice quali.`,
		features: 'Elenco delle funzioni',
		tests: 'Risultati dei test'
	}
};
