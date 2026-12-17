import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { DownloadCopy, HomeCopy } from '../types.ts';


export const COPY: HomeCopy = {
	title: `${NAME}: app gratuita e open source per il ${COMPATIBLE}`,
	description: `App gratuita e open source che controlla il ${COMPATIBLE} da Linux: fader, mix, pad, registrazioni e show. Windows e macOS: in prova.`,
	note: 'Progetto indipendente, non affiliato a RØDE.',
	pictured: `${COMPATIBLE} di RØDE`,
	plain: `${NAME} è un software libero e gratuito per controllare il tuo ${COMPATIBLE}.`,
	console: 'Console simulata',
	screen: `La pagina di un canale in ${NAME}: una grande manopola del gain a 39 dB, circondata dal livello della voce, poi la sorgente, il microfono e il preset della voce.`,
	film: { skip: 'Salta il filmato', again: 'Rivedi il filmato' },
	controls: { record: 'Registra', fader: 'Fader {number}', pad: 'Pad {number}, {name}' },
	scenes: {
		opening: { above: 'Software libero per la tua console', title: 'Suona\nbene.', text: '' },
		voice: {
			above: 'Microfoni',
			title: 'Parla chiaro.',
			text: `Scegli il microfono, comincia a parlare e ${NAME} ti dice quanto gain serve. Alimentazione phantom, filtri e compressore sono lì a portata di mano, con i nomi che usa la console.`
		},
		faders: {
			above: 'Fader',
			title: 'Sempre in sintonia.',
			text: 'Alza un fader sulla console e si muove anche sullo schermo. Spostalo sullo schermo e il suono lo segue. Ci sono tutti e nove i canali, anche i tre che con la mano non raggiungi.'
		},
		mixes: {
			above: 'Mix',
			title: 'Ognuno sente il suo.',
			text: 'Quattro cuffie, le casse, la diretta, la chiamata: ogni uscita ha il suo mix. Togli a chi è in chiamata il ritorno della sua voce e sparisce anche l’eco.'
		},
		pads: {
			above: 'Sessantaquattro pad',
			title: 'Un tocco e parte.',
			text: `Assegna un file a un pad, taglialo, scegli il colore e decidi cosa succede quando lo premi. Va bene quasi ogni formato audio: ${NAME} lo converte per la console.`
		},
		record: {
			above: 'Registrazione',
			title: 'Buona la prima.',
			text: 'Avvia e metti in pausa dalla console o dallo schermo, poi porta le registrazioni sul computer. La scheda resta dov’è.'
		},
		app: {
			above: 'L’applicazione',
			title: 'Pensa in grande.',
			text: 'Ogni canale ha una pagina tutta sua, con il gain al centro. Semplice il primo giorno: quando ti servono l’equalizzatore e il resto, basta un interruttore.'
		},
		setup: {
			above: 'Show',
			title: 'Tutto come l’avevi lasciato.',
			text: 'Tutta la console sta in un solo file. Prova tutto, cambia tutto, poi rimetti tutto com’era. Le password restano fuori, a meno che tu non chieda di includerle.'
		},
		apps: {
			above: 'Audio del computer',
			title: 'Abbassa il gioco, non gli amici.',
			text: `Su Linux, ${NAME} manda ogni applicazione sul fader che scegli: la musica su uno, il gioco su un altro, la chat su un terzo.`
		},
		download: { above: '', title: 'Ora tocca a te.', text: '' }
	},
	channels: ['Voce', 'Ospite', 'Web', 'Chat', 'Gioco', 'Musica']
};

export const DOWNLOAD: DownloadCopy = {
	button: { plain: 'Scarica', soon: 'In arrivo', file: 'Scarica per {name}' },
	title: 'Un file, ed è fatta.',
	text: 'Niente account, nessuna iscrizione. Tutto resta sul tuo computer.',
	soonPrivate: 'I primi pacchetti sono in preparazione. Il codice sorgente sarà pubblicato con la prima versione.',
	soonText: `I primi pacchetti sono in preparazione. Nel frattempo, ${NAME} si compila dal codice sorgente.`,
	unknownText: 'GitHub non ha risposto quando è stata creata questa pagina, quindi i file non possono essere elencati qui.',
	beta: 'Questa è una versione beta: poco è stato confermato su una console vera. Non usarla per la prima volta durante una diretta e salva prima le tue impostazioni.',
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
	needsFrom: 'Richiede una versione basata su {base} {from} o successiva.',
	install: { title: 'Installare il file', text: 'Esegui questo nella cartella in cui hai salvato il file. Installa il file e ciò che serve, e non si aggiorna da solo.' },
	nix: { title: 'Con Nix', text: 'Non c’è nessun file da scaricare: Nix compila il programma dal codice sorgente del progetto. La guida mostra il modulo NixOS, che installa anche la regola di accesso e la protezione dal blocco.' },
	more: 'Altri file per questo computer:',
	processors: { 'x86-64': 'Intel o AMD, 64 bit', arm64: 'ARM, 64 bit', armv7: 'ARM, 32 bit', riscv64: 'RISC-V', x86: 'Intel o AMD, 32 bit' },
	preparing: 'Il file per {name} è in preparazione.',
	repository: { title: 'Con il tuo gestore di pacchetti', text: `Il modo consigliato. Questi comandi aggiungono il repository firmato di ${NAME} e installano la versione già compilata. Le nuove versioni arrivano poi con gli aggiornamenti del sistema.` },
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
	next: 'Poi, due cose',
	steps: [
		{ title: 'Proteggi la console', text: 'I pacchetti rpm, deb e Arch installano un piccolo guardiano che impedisce alla console di bloccarsi quando un programma smette di ascoltarla: non c’è nulla da impostare. L’AppImage non può farlo, quindi leggi la guida all’installazione.' },
		{ title: 'Collegala', text: `Collega la porta USB 1 della console al computer e apri ${NAME}: la trova da solo.` }
	],
	guide: 'Guida all’installazione',
	every: 'Tutti i file',
	needsScript: 'Tutti i file sono nella pagina dei download.',
	compatible: {
		title: 'Con cosa funziona',
		rows: [
			['Console', `${COMPATIBLE}, studiato con il firmware 1.7.7. Il Duo non è stato provato.`],
			['Linux', 'Intel e AMD, 64 bit, provato con una console. ARM, 32 bit e RISC-V: mai provati.'],
			['Windows e macOS', 'Aperto su macchine di prova, mai con una console.'],
			['BSD', 'Provato in una macchina virtuale, senza console.'],
			['Applicazioni sui fader', 'Linux con PipeWire.'],
			['Aggiornamenti del firmware', 'Si fanno ancora dalla console o con l’applicazione ufficiale.']
		],
		state: `${NAME} è giovane e alcune impostazioni sono state provate solo su una console simulata. L’elenco delle funzioni dice quali, una per una.`,
		features: 'Elenco delle funzioni',
		tests: 'Risultati dei test'
	}
};
