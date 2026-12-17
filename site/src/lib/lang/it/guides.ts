import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guide',
	guidesIntro: `Pagine brevi, ognuna con la risposta a una domanda sul ${COMPATIBLE} collegato a un computer. Sono utili anche se non installi ${NAME}.`,
	home: 'Home',
	onThisPage: 'In questa pagina',
	questions: 'Domande',
	related: 'Continua a leggere',
	checkedOn: 'Ultima verifica: {date}.',
	independence: `${NAME} è un progetto indipendente. Non è affiliato a RØDE Microphones, né approvato o sostenuto da questa società. RØDE e RØDECaster sono marchi del rispettivo titolare, citati qui solo per indicare con quale apparecchio funziona il software.`,
	more: 'Tutto il resto',
	moreText: 'Installazione e automazione sono nelle pagine di aiuto. Ogni funzione e il suo stato sono nell’elenco delle funzioni.',
	status: `${NAME} è in sviluppo. Le sue funzioni sono in verifica su un ${COMPATIBLE} vero: ogni pagina dice a che punto siamo.`,
	back: 'Tutte le guide'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-linux',
		title: `Usare il ${COMPATIBLE} su Linux`,
		seoTitle: `Usare il ${COMPATIBLE} su Linux`,
		description: `Il RODECaster Pro 2 funziona su Linux? Cosa va senza driver, quali canali dà ogni modalità USB in PipeWire e come evitare che la console si blocchi.`,
		summary: 'Cosa funziona senza alcun software, le modalità USB, il multitraccia in PipeWire, la console che si blocca e come rimediare.',
		lead: `Risposta breve: audio e scheda funzionano, l’app di RØDE per Linux non esiste. La console si presenta come una normale scheda audio USB e la sua scheda microSD è un normale disco exFAT. L’app RØDECaster è fatta per Windows e macOS, e RØDE dice di non supportare ufficialmente Linux. Questa pagina spiega cosa puoi fare oggi e a cosa fare attenzione. È stata scritta a partire da una console con firmware 1.7.7 e PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'at-a-glance',
				title: 'In breve',
				blocks: [
					{
						table: {
							head: ['Cosa vuoi fare', 'Su Linux'],
							rows: [
								['Mandare l’audio alla console e registrare dalla console via USB', 'Funziona senza driver'],
								['Registrare ogni fader su una traccia separata (multitraccia)', 'Funziona: [guarda i canali](#multitrack), poi [registrali in OBS](guide:obs)'],
								['Fader, mix, effetti, pad e registrazione sulla scheda', 'Funzionano sulla console stessa, con o senza computer'],
								['Copiare le registrazioni sul computer', 'Funziona: [tre modi](guide:recordings)'],
								['Mettere i suoni sui pad', 'L’app di RØDE lo fa su Windows e macOS. Su Linux: [come](guide:pads)'],
								['Mandare ogni applicazione sul suo fader', `Funziona con PipeWire: [come](guide:faders)`],
								['Cambiare le impostazioni dal computer', `Non c’è un’app RØDE per Linux. ${NAME} ne copre una parte: [l’elenco](features)`],
								['Evitare che la console si blocchi', 'Serve un’impostazione del kernel: [vedi sotto](#freeze)']
							]
						}
					}
				]
			},
			{
				id: 'works',
				title: 'Cosa funziona senza alcun software',
				blocks: [
					{
						ul: [
							'**L’audio via USB.** Riproduci e registra con PipeWire, PulseAudio o ALSA come con qualsiasi interfaccia USB. Il centro assistenza di RØDE dice che, con ogni probabilità, su Linux i suoi prodotti USB vengono riconosciuti come dispositivi audio USB generici, senza il software di RØDE ([RØDE: supporto Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers)).',
							'**Tutto ciò che sta nella console.** Fader, mute, mix, effetti, SMART pad e registrazione sulla scheda non dipendono da un computer.',
							'**La scheda.** Estrai la scheda microSD e leggila con un lettore, oppure chiedi alla console di condividerla via USB: vedi [come copiare le registrazioni](guide:recordings).'
						]
					}
				]
			},
			{
				id: 'missing',
				title: 'Cosa manca',
				blocks: [
					{
						ul: [
							'**L’app RØDECaster.** Regola la console dal computer (impostazioni, pad, show, firmware) ed esiste solo per Windows e macOS. Anche RØDE Central, l’app che l’ha preceduta, è per Windows e macOS.',
							'**I dispositivi virtuali.** Su Windows e macOS il driver di RØDE aggiunge Game, Music, A e B come uscite separate. Su Linux non serve alcun driver: le uscite in più sono semplici canali USB, [ecco come usarle](guide:faders).',
							`**Gli aggiornamenti del firmware.** Passano dall’app di RØDE. ${NAME} non aggiorna il firmware.`
						]
					},
					{ p: `${NAME} è un’applicazione libera e open source che colma una parte di questo vuoto, prima di tutto su Linux. L’[elenco delle funzioni](features) dice, riga per riga, cosa fa, cosa fa solo nei test e cosa lascia alla console.` }
				]
			},
			{
				id: 'usb-modes',
				title: 'Le modalità USB',
				blocks: [
					{ p: 'La console cambia identità USB quando cambi le sue impostazioni USB. L’ID del produttore è sempre `19f7`. Collega al computer la porta USB 1 della console, poi leggi l’ID:' },
					{ code: 'lsusb -d 19f7:' },
					{
						table: {
							head: ['Impostazione della console', 'ID USB', 'Su Linux'],
							rows: [
								['Multitraccia disattivato, ingresso USB 1 standard', '`19f7:0037`', 'Mix stereo. Non l’abbiamo ancora osservato.'],
								['Multitraccia attivo (pre o post fader), ingresso USB 1 standard', '`19f7:0092`', 'Registrazione multitraccia. Non l’abbiamo ancora osservata.'],
								['Multitraccia disattivato, ingresso USB 1 espanso', '`19f7:0078`', 'Non l’abbiamo ancora osservato.'],
								['Multitraccia attivo, ingresso USB 1 espanso', '`19f7:0094`', 'Osservato su una console vera: [i canali](#multitrack).'],
								['Porta USB 2', '`19f7:0026`', 'Una seconda scheda audio. Non accetta comandi.'],
								['Aggiornamento del firmware', '`19f7:0030`', 'La console si sta aggiornando: non toccarla.']
							]
						}
					},
					{ p: 'Il multitraccia si attiva nelle impostazioni della console, in Outputs, Multitrack, USB (Uscite, Multitraccia, USB), secondo la guida di RØDE. Quando cambi modalità, la console sparisce dal bus USB e ricompare con un altro ID: aspetta qualche secondo.' }
				]
			},
			{
				id: 'multitrack',
				title: 'Il multitraccia in PipeWire',
				blocks: [
					{ p: 'Con il multitraccia attivo e l’ingresso USB 1 espanso (`19f7:0094`), PipeWire elenca questi dispositivi per la console, come osservato su un Pro II con firmware 1.7.7:' },
					{
						table: {
							head: ['Direzione', 'Nomi', 'Numero'],
							rows: [
								['Riproduzione (verso la console)', 'System, Chat, Game, Music, Virtual A, Virtual B', '6 uscite stereo'],
								['Registrazione (dalla console)', 'Main, Fader da 1 a 6, Virtual Fader da 1 a 3', '10 ingressi stereo'],
								['Chiamate', '«Chat» in riproduzione, «Microphone» in ascolto', 'Una coppia stereo a parte']
							]
						}
					},
					{ p: 'Dal firmware 1.7.3 le tracce numerate seguono l’ordine dei fader sulla console, e il mix principale resta sulla prima coppia. Apri `wpctl status`, `pavucontrol` o `qpwgraph` per vederle, poi scegli ognuna come ingresso in OBS, Ardour, Reaper o Audacity.' },
					{ p: 'Se vedi solo un dispositivo stereo «Analog» o «Digital», il tuo sistema potrebbe non conoscere ancora la console: per prima cosa aggiornalo. Poi apri l’elenco dei profili della scheda audio (la sezione Configurazione di `pavucontrol`) e prova il profilo Pro Audio, che mostra ogni canale come una porta a sé. Un utente segnala che con questa console funziona.' }
				]
			},
			{
				id: 'freeze',
				title: 'La console si blocca: perché, e come evitarlo',
				blocks: [
					{ p: `Nei nostri test, riprodurre audio e leggere la scheda non provocano mai il blocco. La causa sono i programmi che parlano con l’interfaccia di controllo della console, come fanno ${NAME} e qualsiasi strumento che regola la console dal computer. Quando un programma del genere ha aperto una sessione, la console segnala ogni cambiamento (un fader mosso, un mute premuto) e aspetta che il computer lo legga. Se non legge più nessuno, perché il programma è stato chiuso o è andato in crash, la console aspetta all’infinito: fader e pulsanti smettono di rispondere finché non la riavvii.` },
					{ p: 'Il rimedio è fare in modo che qualcosa continui a leggere quell’interfaccia. Linux può farlo da solo con un parametro del kernel, `HID_QUIRK_ALWAYS_POLL`. Per un Pro II, con le quattro modalità USB della tabella qui sopra:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora e altre distribuzioni con grubby: `sudo grubby --update-kernel=ALL --args="…"` con il parametro qui sopra.',
							'GRUB sulle altre distribuzioni: aggiungilo a `GRUB_CMDLINE_LINUX` in `/etc/default/grub`, poi esegui `update-grub` o `grub2-mkconfig`.',
							'systemd-boot: aggiungilo a `/etc/kernel/cmdline`, poi reinstalla le voci di avvio del kernel.'
						]
					},
					{ p: 'Riavvia il computer: il kernel legge il parametro solo all’avvio. Il kernel conserva in tutto quattro voci di questo tipo, per tutti i dispositivi insieme, e un secondo `usbhid.quirks` sostituisce il primo: se ne hai già uno, uniscili. Non copiare un elenco più lungo.' },
					{ note: `Un secondo rimedio è in prova: un piccolo servizio in background, avviato da udev quando colleghi la console, che legge ciò che la console invia e lo scarta. Non richiederà né riavvio né parametro del kernel. Finché non sarà pubblicato, usa il parametro. ${NAME} si rifiuta inoltre di aprire la console quando nessuna delle due protezioni è attiva, e il suo strumento \`openstentor-protect\` mostra che cosa farà prima di cambiare qualsiasi cosa.` },
					{ p: 'Se la console si è bloccata, riavviala. I dettagli sono nella [pagina di aiuto sulla protezione dai blocchi](docs:install#freeze-protection).' }
				]
			},
			{
				id: 'where',
				title: `Dove entra in gioco ${NAME}`,
				blocks: [
					{ p: `${NAME} legge la console in tempo reale e la regola dal computer: voci, fader, mix, pad, registrazioni e show. Funziona prima di tutto su Linux; le versioni per Windows e macOS non sono ancora state provate con una console. È software MPL-2.0 e non costa nulla. [Scaricalo](downloads) o leggi [cosa fa](features).` }
				]
			}
		],
		questions: [
			[`Esiste un’app ufficiale di RØDE per il ${COMPATIBLE} su Linux?`, 'No. L’app RØDECaster è disponibile per Windows e macOS, e RØDE dice che il suo software non è supportato ufficialmente su Linux. La console in sé viene vista come un dispositivo audio USB.'],
			['Il RODECaster Pro 2 funziona con PipeWire?', 'Sì, per l’audio. Su una console con firmware 1.7.7 in modalità multitraccia con ingresso espanso, PipeWire elenca sei uscite stereo e dieci ingressi stereo. Le altre modalità non le abbiamo ancora osservate.'],
			['Il mio RODECaster Pro 2 non compare su Linux. Cosa devo controllare?', 'Usa un cavo dati sulla porta USB 1, esegui `lsusb -d 19f7:` per sapere se il sistema lo vede, poi guarda `wpctl status`. Aggiorna PipeWire e i profili audio del sistema, e prova il profilo Pro Audio della scheda. La porta USB 2 è una seconda scheda audio, separata. Trovi i controlli, uno per uno, in [la console non riconosciuta o senza audio](guide:detect).'],
			['Perché i fader della mia console si bloccano?', 'Un programma che parlava con l’interfaccia di controllo della console ha smesso di leggerla, e la console aspetta all’infinito. Serve che qualcosa continui a leggerla: ci pensa il parametro del kernel di questa pagina. Per sbloccare la console, riavviala.'],
			['Posso registrare ogni fader su una traccia separata su Linux?', 'Sì. Con il multitraccia attivo, ogni fader è un dispositivo di ingresso a sé in PipeWire, quindi OBS, Ardour, Reaper o Audacity possono registrarli separatamente. Gli ingressi sono elencati nella [guida a OBS](guide:obs), che dice cosa non abbiamo provato.'],
			['Ho appena collegato la console. Da dove comincio?', 'Collegala alla porta USB 1 e apri OpenStentor. Al primissimo avvio, quando una console risponde, la guida iniziale si apre da sola, in sei passi che puoi saltare uno per uno: lingua e tema, la console e il suo firmware, i microfoni, le cuffie, la disposizione dei fader e ciò che è stato impostato. Si riapre da Impostazioni e da Informazioni. Sulla console non viene creato, cancellato né azzerato nulla. È scritto e non ancora provato su una console reale.']
		]
	},

	pads: {
		slug: 'rodecaster-suoni-sui-pad-dal-computer',
		title: `Caricare i suoni sui pad del ${COMPATIBLE}`,
		seoTitle: `Caricare i suoni sui pad del ${COMPATIBLE}`,
		description: `Caricare file WAV o MP3 sui pad di un RODECaster Pro 2 dal computer: cosa accetta la console e come fare su Linux, dove l’app di RØDE non gira.`,
		summary: 'Cosa accettano i pad, i modi per caricarli e come farlo da Linux.',
		lead: `I pad del ${COMPATIBLE} riproducono file WAV o MP3. Su Windows e macOS l’app di RØDE li carica trascinandoli. Su Linux serve un’altra strada, e c’è. La console può anche registrare direttamente su un pad, senza alcun computer.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Cosa accetta la console',
				blocks: [
					{
						ul: [
							'Solo file WAV o MP3. Lo dice la guida di RØDE, e la console elimina un file che non riesce a leggere.',
							'Otto pad per banco e otto banchi: 64 suoni, in 4 GB di memoria interna.',
							'Caricare un suono su un pad sostituisce quello che c’era.'
						]
					},
					{ p: `La console riproduce WAV stereo a 48 kHz e 24 bit. ${NAME} converte per te qualsiasi altro file in questo formato. Per farlo a mano con ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'I modi per caricare un pad',
				blocks: [
					{
						ul: [
							'**Sulla console.** Registra una sorgente qualsiasi su un pad dal mixer. Non serve alcun computer. Vedi la [guida di RØDE agli SMART pad](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**Con l’app di RØDE,** su Windows o macOS: collega la porta USB 1 della console e trascina un file sul pad.',
							`**Con ${NAME},** su Linux: la stessa cosa, dalla pagina Pad.`
						]
					},
					{ p: 'In teoria qualsiasi gestore di file può copiare sulla console, perché in modalità trasferimento la console mette a disposizione la memoria dei pad come disco USB. In pratica RØDE non pubblica com’è organizzata quella memoria, quindi sconsigliamo di copiare a mano.' }
				]
			},
			{
				id: 'linux',
				title: `Su Linux con ${NAME}`,
				blocks: [
					{
						ol: [
							'Collega al computer la porta USB 1 della console e apri l’applicazione.',
							'Apri la pagina Pad e scegli un pad, anche vuoto.',
							'Premi «Aggiungi un suono» e scegli il tuo file.'
						]
					},
					{ p: 'Al resto pensa l’applicazione. Mette la console in modalità trasferimento, aspetta che la sua memoria compaia come unità USB (la monta con `udisksctl` se il tuo desktop non l’ha fatto), copia il file nella cartella del pad, smonta l’unità e fa uscire la console dalla modalità trasferimento.' },
					{ p: 'Per la conversione serve `ffmpeg`, per montare l’unità `udisks2`, e per la finestra di scelta del file `zenity` o `kdialog`. I pacchetti RPM e deb li installano. Se manca il programma per quella finestra, la pagina mostra un campo in cui scrivere il percorso.' },
					{ note: 'Finché la console è in modalità trasferimento, il suo audio e i suoi comandi sono in pausa: fallo quando non sei in onda. Alla fine la console esce sempre dalla modalità trasferimento, anche dopo un errore, un annullamento o la chiusura dell’applicazione. Se dovesse restarci, scollega il cavo USB e ricollegalo.' },
					{ p: `A che punto siamo: la funzione è scritta, e la verifica su un ${COMPATIBLE} vero è in corso. Vedi l’[elenco delle funzioni](features) e i [risultati dei test](tests).` }
				]
			}
		],
		questions: [
			['Quali file posso mettere sui pad?', 'WAV e MP3. Gli altri formati vanno prima convertiti; l’applicazione lo fa con ffmpeg.'],
			['Quanti suoni può contenere il RODECaster Pro 2?', 'Sessantaquattro, uno per pad: otto pad in ciascuno di otto banchi. La memoria interna è di 4 GB.'],
			['Posso caricare i pad senza l’app di RØDE?', 'Sì. Registra sul pad dalla console, oppure usa un’applicazione che gestisce la modalità trasferimento della console, come fa OpenStentor su Linux.'],
			['Perché l’audio si ferma mentre carico un pad?', 'La console mette in pausa audio e comandi in modalità trasferimento, perché è così che mette la sua memoria a disposizione del computer. Tutto riprende appena finisce il trasferimento.'],
			['Un pad può riprodurre un suono che sta sul computer?', 'Sì, con OpenStentor: l’editor di un pad trigger ha “Su questo computer”, che alla pressione del pad riproduce un suono, preme una scorciatoia o esegue un comando. OpenStentor deve essere in esecuzione. È scritto e non ancora provato su una console reale.'],
			['Come riproduco un suono che non è sulla console?', 'In OpenStentor la pagina Pad ha un secondo lato, “Su questo computer”: riquadri che riproducono ciascuno un suono della tua libreria, quanti ne vuoi. Un riquadro suona da un clic, da un pad trigger MIDI della console, da una scorciatoia da tastiera o dalla riga di comando, sull’uscita abituale o su un canale della console, così il suono arriva nello stream. Sulla console non si scrive nulla. È scritto e non ancora provato su una console reale.']
		]
	},

	recordings: {
		slug: 'rodecaster-registrazioni-sul-computer',
		title: `Copiare le registrazioni dal ${COMPATIBLE}`,
		seoTitle: `Copiare le registrazioni dal ${COMPATIBLE}`,
		description: 'Copiare le registrazioni di un RODECaster Pro 2 su un computer Linux: la scheda in un lettore, la modalità trasferimento USB della console, oppure OpenStentor con una copia verificata.',
		summary: 'La scheda in un lettore, la modalità trasferimento via USB e una copia verificata file per file.',
		lead: `Le registrazioni del ${COMPATIBLE} stanno sulla sua scheda microSD (o su un’unità USB), come file WAV a 24 bit e 48 kHz. Puoi leggere la scheda con un lettore, chiedere alla console di condividerla via USB, oppure usare ${NAME}, che controlla anche che ogni copia sia integra.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'reader',
				title: 'La scheda in un lettore',
				blocks: [
					{
						ol: [
							'Ferma la registrazione e spegni la console, oppure espelli la scheda dal menu della console.',
							'Estrai la scheda microSD e inseriscila in un lettore di schede.',
							'Aprila nel tuo gestore di file e copia i file. I kernel Linux dalla versione 5.7 leggono nativamente il formato exFAT della scheda; quelli più vecchi richiedono il pacchetto `exfatprogs` o `exfat-fuse`.',
							'Espelli la scheda dal gestore di file prima di toglierla.'
						]
					},
					{ p: 'I file sono in una cartella chiamata `RODECaster`, con una sottocartella per ogni registrazione, il cui nome contiene un numero e la data. È ciò che RØDE descrive nel suo centro assistenza ([trasferire un podcast sul computer](https://help.rode.com/hc/en-us/articles/10983661939471)). Con la registrazione multitraccia attiva, ogni registrazione contiene anche le tracce dei suoi canali.' }
				]
			},
			{
				id: 'transfer',
				title: 'La modalità trasferimento, via USB',
				blocks: [
					{ p: 'Collega al computer la porta USB 1 della console. Bisogna chiedere alla console di condividere la sua scheda: è la «modalità trasferimento», che l’app di RØDE attiva su Windows e macOS. La scheda compare allora sul computer come un disco USB a parte, con l’etichetta `RodeCaster`, con lo stesso formato exFAT e le stesse cartelle descritte sopra.' },
					{ p: 'Finché la scheda è condivisa, la console si comporta come se la scheda non ci fosse e mette in pausa il suo audio: non farlo durante una trasmissione. Se scolleghi il cavo a metà, ricollegalo e ricomincia.' }
				]
			},
			{
				id: 'app',
				title: `Con ${NAME}`,
				blocks: [
					{
						ol: [
							'Apri la pagina Registrazioni.',
							'Spunta le registrazioni che vuoi.',
							'Premi «Copia su questo computer» e scegli la cartella.'
						]
					},
					{
						ul: [
							'Chiede alla console la modalità trasferimento, individua la scheda della console e nessun altro disco, e quando ha finito la restituisce.',
							'Non scrive mai sulla scheda e non ne cancella mai nulla.',
							'Dopo la copia, di ogni file vengono controllati la dimensione e lo SHA-256.',
							'Una copia interrotta riprende da dove si era fermata, e una registrazione già copiata viene segnalata.',
							'Può anche riprodurre una registrazione copiata ed esportare le tracce in FLAC o MP3 con ffmpeg.'
						]
					},
					{ note: `A che punto siamo: la funzione è scritta, e la verifica su un ${COMPATIBLE} vero è in corso. Se la console resta in modalità trasferimento, scollega il cavo USB e ricollegalo.` }
				]
			}
		],
		questions: [
			['Dove salva le registrazioni il RODECaster Pro 2?', 'Sulla scheda microSD, o su un’unità USB-C, come file WAV a 24 bit e 48 kHz. La console può registrare su entrambe contemporaneamente.'],
			['Mi serve l’app di RØDE per copiare le registrazioni?', 'No. Per estrarre la scheda e leggerla con un lettore non serve nulla. Per copiare con il cavo USB, un’applicazione deve chiedere alla console la modalità trasferimento.'],
			['Linux riesce a leggere la scheda della console?', 'Sì. La scheda è exFAT, che i kernel Linux leggono dalla versione 5.7 senza altri pacchetti.'],
			['È sicuro togliere la scheda con la console accesa?', 'Prima espellila dal menu della console o spegni la console, come consiglia RØDE. Non toglierla mai durante una registrazione.']
		]
	},

	faders: {
		slug: 'rodecaster-un-fader-per-app',
		title: 'Dai a ogni app il suo fader sul RØDECaster',
		seoTitle: 'Dai a ogni app il suo fader sul RØDECaster',
		description: 'Manda gioco, musica e chat di un computer Linux su fader separati di un RODECaster Pro 2 con PipeWire, e abbassane uno senza toccare gli altri.',
		summary: 'Gioco, musica e chat su fader separati, con PipeWire e senza alcun driver.',
		lead: `Per abbassare il gioco senza abbassare gli amici, ogni applicazione deve avere il suo canale. Su Windows e macOS ci pensa il driver di RØDE. Su Linux il ${COMPATIBLE} offre già i canali come semplici uscite USB, e PipeWire può mandare ogni applicazione su una di esse.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: 'Prepara la console',
				blocks: [
					{ p: `Attiva il multitraccia e scegli l’ingresso USB 1 espanso nelle impostazioni USB della console. La console ricompare allora sul bus USB come \`19f7:0094\`. È l’unica modalità che abbiamo osservato; le altre sono [elencate qui](guide:linux#usb-modes). Controlla:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'In riproduzione dovrebbero comparire sei uscite: RODECaster Pro II System, Chat, Game, Music, Virtual A e Virtual B. Sulla console ognuna arriva nel mixer come canale a sé: lì assegna un fader a ciascuna.' }
				]
			},
			{
				id: 'by-hand',
				title: 'Sposta un’applicazione a mano',
				blocks: [
					{ p: 'Avvia l’applicazione e fai partire un suono. Poi scegli una di queste due strade:' },
					{
						ul: [
							'apri `pavucontrol`, vai alla sezione Riproduzione e scegli l’uscita di ogni applicazione nel suo elenco a discesa, oppure',
							'nel terminale, trova il flusso e l’uscita, poi sposta l’uno sull’altra:'
						]
					},
					{ code: 'pactl list short sink-inputs\npactl list short sinks\npactl move-sink-input STREAM OUTPUT' },
					{ p: 'Funziona su PipeWire tramite il suo livello PulseAudio. Lo spostamento dura finché l’applicazione non viene riavviata.' },
					{
						ul: [
							'**Chiamate.** Usa la coppia Chat nei due sensi: RODECaster Pro II Chat come uscita e RODECaster Pro II Microphone come ingresso dell’applicazione di chiamata. La console toglie a chi chiama il ritorno della sua voce. Non abbiamo ancora provato una chiamata vera su Linux.',
							'**Un’applicazione che ha scelto da sé il suo dispositivo** (lo fanno alcune app per le chiamate e alcuni giochi) non si può spostare da fuori: cambia il dispositivo nelle sue impostazioni.',
							'**Loop.** Non rimandare ciò che la console registra nelle uscite della console stessa: risentiresti la tua voce.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Con ${NAME}`,
				blocks: [
					{ p: 'La pagina Computer mostra una colonna per ogni uscita della console, nei colori dei suoi fader, e ogni applicazione in esecuzione come un riquadro con nome, volume e mute. Trascina un riquadro su un’altra colonna, oppure usa il suo menu. «Sempre qui» ricorda la scelta, così l’applicazione torna sullo stesso fader dopo un riavvio. Se un’applicazione impone il proprio dispositivo, il suo riquadro lo spiega e indica l’impostazione da cambiare.' },
					{ note: `A che punto siamo: la pagina è scritta. Resta da verificare lo spostamento di un flusso vero su un ${COMPATIBLE} vero, e niente si sposta finché non lo chiedi tu.` }
				]
			}
		],
		questions: [
			['Posso mettere Discord, un gioco e Spotify su fader separati su Linux?', 'Sì, con la console in modalità multitraccia e con l’ingresso espanso: le sue uscite Chat, Game e Music sono normali uscite PipeWire, e ogni applicazione può essere mandata su una di esse.'],
			['Mi serve il driver dei dispositivi virtuali di RØDE su Linux?', 'No. Il driver è per Windows e macOS. Su Linux i canali compaiono da soli.'],
			['Perché un’applicazione torna all’uscita principale dopo un riavvio?', 'Uno spostamento fatto in pavucontrol o con pactl non viene conservato. «Sempre qui» di OpenStentor lo ricorda.'],
			['Quale uscita uso per le chiamate?', 'La coppia Chat, come uscita e come ingresso dell’applicazione di chiamata. La console toglie la voce di chi chiama dal suo ritorno.'],
			['Posso dare a un canale un nome mio?', 'Sulla console un canale porta il nome della sua sorgente. In OpenStentor scrivi un nome nella pagina Canali: compare ovunque il canale viene nominato, resta sul computer e non viene mai scritto sulla console.'],
			['Come metto un microfono su un altro fader?', 'In OpenStentor premi “Disponi i canali” in alto nella pagina Canali, poi trascina la sorgente sul fader che vuoi, oppure premine una e poi premi dove va. Mentre disponi non si scrive nulla. Prima di applicare qualsiasi cosa la pagina chiede conferma quando una sorgente si sentirebbe subito, e lo dice per un microfono che potrebbe innescare un fischio. È scritto e non ancora provato su una console reale.']
		]
	},

	detect: {
		slug: 'rodecaster-non-rilevata-linux',
		title: `Linux non riconosce il RØDECaster o non si sente nulla`,
		seoTitle: `Linux non riconosce il RØDECaster o non si sente nulla`,
		description: 'RODECaster Pro 2 non riconosciuto, o senza audio, su Linux: cosa controllare con lsusb e wpctl, quale profilo e quale uscita scegliere, e cosa non abbiamo provato.',
		summary: 'Cinque controlli, dalla porta USB ai canali del mixer, e cosa non abbiamo ancora provato.',
		lead: `Questa pagina riguarda due problemi: il computer non vede affatto la console, oppure la vede ma l’audio non entra e non esce. I controlli vanno dal cavo al mixer. Si basano su una sola console, un ${COMPATIBLE} con firmware 1.7.7, e su un’istantanea del suo grafo PipeWire. Ogni controllo dice cosa abbiamo visto e cosa non abbiamo provato.`,
		credit: `Pagina scritta da Baptiste Gosselin, verificata il 16 dicembre 2026 su un ${COMPATIBLE} con firmware 1.7.7. Il grafo PipeWire usato qui è stato salvato con PipeWire 1.6.12. La distribuzione e il kernel di quel computer non sono stati annotati, perciò questa pagina non li indica.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'checks',
				title: 'I controlli, in ordine',
				blocks: [
					{
						table: {
							head: ['Controllo', 'Come', 'Se non è così'],
							rows: [
								['Il computer vede la console sul bus USB', '`lsusb -d 19f7:`', '[Il bus USB](#usb)'],
								['Il sistema audio vede la scheda', '`wpctl status`', '[La scheda](#card)'],
								['La scheda è su un profilo che mostra i canali', 'Impostazioni audio, oppure `pavucontrol`', '[Il profilo](#profile)'],
								['L’applicazione manda l’audio alla console', '`wpctl status`, `pavucontrol`', '[L’uscita](#output)'],
								['La console lascia passare l’audio', 'Lo schermo della console', '[La console](#console)']
							]
						}
					}
				]
			},
			{
				id: 'usb',
				title: '1. Il computer vede la console?',
				blocks: [
					{ p: 'Collega al computer la porta USB 1 della console, aspetta qualche secondo, poi esegui:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'L’ID del produttore è sempre `19f7`. L’ID del prodotto dipende dalle impostazioni USB della console. Questi sono gli ID che puoi trovare:' },
					{
						table: {
							head: ['ID', 'Cos’è'],
							rows: [
								['`19f7:0037`', 'Multitraccia disattivato, ingresso USB 1 standard'],
								['`19f7:0092`', 'Multitraccia attivo (pre o post fader), ingresso USB 1 standard'],
								['`19f7:0078`', 'Multitraccia disattivato, ingresso USB 1 espanso'],
								['`19f7:0094`', 'Multitraccia attivo (pre o post fader), ingresso USB 1 espanso'],
								['`19f7:0026`', 'La porta USB 2: una seconda scheda audio che non accetta comandi'],
								['`19f7:0030`', 'La console sta aggiornando il firmware: non toccarla']
							]
						}
					},
					{ p: 'Quando cambi le impostazioni USB, la console sparisce dal bus e ricompare con un altro ID, quindi aspetta prima di leggerlo. Uno qualsiasi dei primi quattro ID significa che il computer vede la console: il cavo e la porta non sono il problema. `19f7:0026` significa che il cavo è nella porta USB 2. Secondo RØDE, solo USB 1 offre il multitraccia e il trasferimento dei dati della scheda, e USB 2 è una seconda scheda audio con due ingressi e due uscite ([RØDE: connessioni USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Se `lsusb` non elenca nulla, il computer non vede la console, qualunque cosa faccia il sistema audio: guarda il cavo, la porta e il computer. Non abbiamo provato né cavi difettosi né hub, quindi non diciamo altro.' }
				]
			},
			{
				id: 'card',
				title: '2. Il sistema audio vede la scheda?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'Sulla console che abbiamo osservato, la scheda audio si chiama «RODECaster Pro II», usa il driver `snd_usb_audio` e riporta l’ID della modalità USB tra i suoi componenti (`USB19f7:0094`).' },
					{ p: 'Se `lsusb` elenca la console e `wpctl status` non elenca la scheda, non abbiamo dati che lo spieghino e non tiriamo a indovinare. Abbiamo provato una sola configurazione: PipeWire 1.6.12. Non abbiamo provato PulseAudio da solo, una versione più vecchia di PipeWire o un’altra distribuzione. Quando chiedi aiuto, allega l’output di `lsusb -d 19f7:` e di `wpctl status`.' }
				]
			},
			{
				id: 'profile',
				title: '3. La scheda è su un profilo che mostra i canali?',
				blocks: [
					{ p: 'La scheda audio che abbiamo osservato offre tre profili:' },
					{
						ul: [
							'`off`: la scheda esiste e non riproduce né registra nulla.',
							'`HiFi`, chiamato «RODECaster Pro II»: PipeWire elenca 6 uscite e 11 ingressi per la console, con i nomi dei suoi canali. I nomi vengono dal file dei casi d’uso della scheda nella configurazione ALSA del sistema.',
							'`pro-audio`, chiamato «Pro Audio»: 2 uscite e 2 ingressi. Non ne abbiamo annotato le porte.'
						]
					},
					{ p: 'Scegli il profilo nelle impostazioni audio del tuo desktop, o nella sezione Configurazione di `pavucontrol`. Da terminale, `pactl set-card-profile` fa lo stesso: il nome della scheda assomiglia a `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, dove SERIAL è il numero di serie della tua console. Non l’abbiamo provato su una scheda lasciata su `off`.' },
					{ p: 'Se vedi solo un dispositivo stereo «Analog» o «Digital», il tuo sistema potrebbe non conoscere ancora il profilo della console: per prima cosa aggiorna il sistema. Questo caso non l’abbiamo visto di persona.' }
				]
			},
			{
				id: 'output',
				title: '4. L’applicazione manda l’audio alla console?',
				blocks: [
					{ p: 'Nel profilo `HiFi` e nella modalità multitraccia con ingresso espanso (`19f7:0094`), in PipeWire esistono queste uscite:' },
					{
						table: {
							head: ['Uscita', 'Come la chiama RØDE'],
							rows: [
								['`RODECaster Pro II System`', 'Il canale USB 1 ([RØDE: dispositivi virtuali](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices): «System»)'],
								['`RODECaster Pro II Chat`', 'Il canale USB 1 Chat'],
								['`RODECaster Pro II Game, Music, Virtual A, Virtual B`', 'I dispositivi virtuali Game, Music, A e B, che un canale può usare come ingresso']
							]
						}
					},
					{ p: 'Se l’uscita predefinita del sistema è la scheda audio del computer o una cuffia, alla console non arriva nulla. Scegli «RODECaster Pro II System» come uscita, nelle impostazioni audio o nella sezione Uscite di `pavucontrol`, oppure da terminale:' },
					{ code: 'wpctl status\nwpctl set-default ID' },
					{ p: 'dove ID è il numero che `wpctl status` mostra davanti all’uscita. Non abbiamo mandato audio su ciascuna delle sei uscite: i nomi qui sopra li abbiamo visti, il loro effetto no.' }
				]
			},
			{
				id: 'console',
				title: '5. La console lascia passare l’audio?',
				blocks: [
					{ p: 'L’audio che esce dal computer arriva su un canale del mixer della console. Secondo RØDE, un Pro II assegna per impostazione predefinita il canale 7 a USB 1, il canale 8 a USB 1 Chat e il canale 9 a USB 2. Controlla sullo schermo della console che il canale esista con l’ingresso USB, che non sia in mute e che l’uscita che ascolti (cuffie, monitor) lo riceva.' },
					{ p: 'Un’uscita può portare il Main Mix, un Mix-Minus o un mix Custom. Il mix-minus è attivo per impostazione predefinita per USB Chat, USB 2 e CallMe: la sorgente interessata viene esclusa da ciò che le viene rimandato. È proprio ciò che serve in una chiamata, ed è anche un motivo per cui un canale può sembrare muto.' },
					{ p: 'Questa parte dipende più dalla console che da Linux. È uguale con qualsiasi computer, ed è ciò che spiegano le guide di RØDE ([canali e uscite](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Un altro problema: la console ha smesso di rispondere',
				blocks: [
					{ p: 'Se la console funzionava e poi fader e pulsanti hanno smesso di rispondere dopo che un programma aveva comunicato con lei, è il blocco. Ha una causa e un rimedio propri: [perché la console si blocca, e come evitarlo](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Le fonti di questa pagina',
				blocks: [
					{
						ul: [
							'Gli ID USB: le note del progetto sul protocollo (`docs/protocol/values.md`, «Models and USB ids»).',
							'I nomi, i profili e i canali: un’istantanea anonimizzata del grafo PipeWire di un Pro II (`pw-dump`), conservata come file di test del progetto (`crates/computer/tests/fixtures/dynamic.json`).',
							'Le impostazioni predefinite della console: le guide utente di RØDE, lette dal progetto a dicembre 2026 ([canali e uscite](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [connessioni USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [dispositivi virtuali](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: l’[articolo del centro assistenza di RØDE su Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), secondo cui il riconoscimento e il funzionamento non sono garantiti.'
						]
					}
				]
			}
		],
		questions: [
			['Il mio RODECaster Pro 2 non compare su Linux. Da dove comincio?', 'Esegui `lsusb -d 19f7:`. Se la console compare, il computer la vede e il problema è nel sistema audio o sulla console. Se non compare nulla, controlla prima il cavo, la porta e il computer.'],
			['`lsusb` mostra 19f7:0026. Perché niente funziona come previsto?', 'È la porta USB 2, una seconda scheda audio, più semplice. Usa la porta USB 1 per il multitraccia e per i dati della console.'],
			['La console compare ma non sento niente. E ora?', 'Scegli «RODECaster Pro II System» come uscita del sistema, poi controlla sulla console che il canale USB 1 sia assegnato, non sia in mute e arrivi all’uscita che ascolti.'],
			['Quali configurazioni avete provato?', 'Una sola: PipeWire 1.6.12 e una console con firmware 1.7.7. Non abbiamo provato PulseAudio da solo, una versione più vecchia di PipeWire, un’altra distribuzione né le altre tre modalità USB.'],
			['È lo stesso problema della console che si blocca?', 'No. In quel caso la console smette di rispondere dopo che un programma ha comunicato con lei. Qui il computer non vede la console, oppure non passa audio.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitraccia-pipewire',
		title: 'Registra ogni fader su una traccia separata in OBS',
		seoTitle: 'Registra ogni fader su una traccia separata in OBS',
		description: 'Come registrare ogni fader di un RODECaster Pro 2 su una traccia separata in OBS su Linux con PipeWire: i dieci ingressi che mostra la console e cosa non abbiamo provato.',
		summary: 'I dieci ingressi stereo della console in PipeWire, a quale coppia di canali corrisponde ognuno e la parte su OBS, che non abbiamo ancora provato.',
		lead: `Su Windows e macOS il driver di RØDE dà a OBS ogni fader del ${COMPATIBLE} come ingresso a sé. Su Linux non serve alcun driver: PipeWire elenca già ogni fader come ingresso stereo. Questa pagina dice quali, come si chiamano e quale coppia di canali USB usa ciascuno, come abbiamo visto su una console. Non abbiamo ancora provato OBS con questi ingressi, e la parte su OBS lo dice.`,
		credit: `Pagina scritta da Baptiste Gosselin, verificata il 16 dicembre 2026 su un ${COMPATIBLE} con firmware 1.7.7. Il grafo PipeWire usato qui è stato salvato con PipeWire 1.6.12. La distribuzione e il kernel di quel computer non sono stati annotati, perciò questa pagina non li indica.`,
		published: '2026-12-16',
		modified: '2026-12-16',
		sections: [
			{
				id: 'console',
				title: '1. Metti la console in modalità multitraccia',
				blocks: [
					{ p: 'Attiva il multitraccia e scegli l’ingresso USB 1 espanso nelle impostazioni USB della console (Outputs, Multitrack, USB, secondo la guida di RØDE). La console ricompare sul bus USB con un altro ID. Controlla:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Devi vedere `19f7:0094`: multitraccia attivo, pre o post fader, con l’ingresso espanso. È la modalità che abbiamo osservato. Non abbiamo confrontato cosa registrano pre fader e post fader. Le altre tre modalità (`0037`, `0092`, `0078`) non le abbiamo ancora osservate: i loro dispositivi potrebbero avere nomi diversi.' },
					{ p: 'RØDE documenta un flusso multitraccia a 16 canali per i suoi driver su Windows e macOS: il mix, i quattro ingressi XLR o TRS, il Bluetooth, i pad, poi USB Main, USB Chat e USB Secondary. Dal firmware 1.7.3, le note di versione di RØDE dicono che il multitraccia segue la disposizione del mixer. Ciò che PipeWire mostra qui sotto è quello che abbiamo visto con il firmware 1.7.7. Non è la disposizione a 16 canali.' }
				]
			},
			{
				id: 'inputs',
				title: '2. I dieci ingressi',
				blocks: [
					{ p: 'Nel profilo `HiFi` della scheda audio, PipeWire elenca questi ingressi stereo per la console. I canali USB sono contati da 1; ALSA li chiama da AUX0 a AUX19.' },
					{
						table: {
							head: ['Ingresso', 'Canali USB', 'Fine del nome del nodo'],
							rows: [
								['`RODECaster Pro II Main`', '1 e 2', '`HiFi__Line15__source`'],
								['`RODECaster Pro II Fader 1`', '3 e 4', '`HiFi__Line12__source`'],
								['`RODECaster Pro II Fader 2`', '5 e 6', '`HiFi__Line10__source`'],
								['`RODECaster Pro II Fader 3`', '7 e 8', '`HiFi__Line8__source`'],
								['`RODECaster Pro II Fader 4`', '9 e 10', '`HiFi__Line6__source`'],
								['`RODECaster Pro II Fader 5`', '11 e 12', '`HiFi__Line5__source`'],
								['`RODECaster Pro II Fader 6`', '13 e 14', '`HiFi__Line4__source`'],
								['`RODECaster Pro II Virtual Fader 1`', '15 e 16', '`HiFi__Line3__source`'],
								['`RODECaster Pro II Virtual Fader 2`', '17 e 18', '`HiFi__Line2__source`'],
								['`RODECaster Pro II Virtual Fader 3`', '19 e 20', '`HiFi__Line1__source`']
							]
						}
					},
					{ p: 'Un altro ingresso, «RODECaster Pro II Microphone» (`HiFi__Mic__source`), appartiene alla seconda interfaccia audio di USB 1 e porta le chiamate, con l’uscita «RODECaster Pro II Chat». Il nome completo di un nodo comincia con `alsa_input.usb-R__DE_RODECaster_Pro_II_` e il numero di serie della tua console, e il nome che mostrano le applicazioni è quello della prima colonna. Per elencarli:' },
					{ code: 'wpctl status' },
					{ p: 'I nomi e le coppie li abbiamo visti su una console. Non abbiamo verificato, con un segnale su un fader dopo l’altro, che ogni coppia porti il canale del fader con lo stesso nome. I nomi vengono dalla configurazione della scheda audio.' }
				]
			},
			{
				id: 'obs',
				title: '3. In OBS: una procedura ancora da provare',
				blocks: [
					{ note: 'Non abbiamo provato OBS con questa console su Linux, né nella versione nativa né con Flatpak. Tutto ciò che precede l’abbiamo visto su una console; la procedura qui sotto non è stata provata.' },
					{
						ol: [
							'In OBS, aggiungi una sorgente di cattura audio per ogni fader che ti serve, prendi l’ingresso da PipeWire e sceglilo per nome: «RODECaster Pro II Fader 1», e così via.',
							'Nelle impostazioni audio di OBS, assegna a ogni sorgente la sua traccia e registra tutte quelle tracce. La documentazione di OBS spiega come.',
							'Imposta OBS a 48 kHz, la frequenza che la scheda tecnica di RØDE indica per la console (24 bit).',
							'Registra qualche secondo con un segnale su un solo fader alla volta e controlla che ogni traccia contenga solo quel fader.'
						]
					},
					{ p: 'La pagina di RØDE su OBS e il multitraccia è scritta per il Duo con il suo driver su Windows e macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Cosa non abbiamo provato',
				blocks: [
					{
						ul: [
							'OBS stesso, nativo o in Flatpak, e qualsiasi altro programma di registrazione (Ardour, Audacity, Reaper).',
							'Le altre tre modalità USB, e la differenza tra pre fader e post fader.',
							'Un segnale su ogni coppia di canali, un fader dopo l’altro.',
							'Una versione di PipeWire diversa dalla 1.6.12, PulseAudio da solo, e qualsiasi altra distribuzione.'
						]
					},
					{ p: 'Nei nostri test, registrare audio non blocca la console. La bloccano i programmi che parlano con la sua interfaccia di controllo: [vedi come evitarlo](guide:linux#freeze). Se gli ingressi qui sopra non compaiono, comincia dalla guida su [la console non riconosciuta o senza audio](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Le fonti di questa pagina',
				blocks: [
					{
						ul: [
							'I nomi, il profilo e le coppie di canali: un’istantanea anonimizzata del grafo PipeWire di un Pro II (`pw-dump`), conservata come file di test del progetto (`crates/computer/tests/fixtures/dynamic.json`). È stata salvata nella modalità `19f7:0094` con PipeWire 1.6.12.',
							'Gli ID USB e le modalità multitraccia: le note del progetto sul protocollo (`docs/protocol/values.md`).',
							'RØDE: la [guida utente alle connessioni USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), le [note di versione del firmware](https://update.rode.com/notes/rcp2/) e la scheda tecnica della console.'
						]
					}
				]
			}
		],
		questions: [
			['Posso registrare ogni fader di un RODECaster Pro 2 su una traccia separata in OBS su Linux?', 'PipeWire elenca ogni fader come ingresso stereo a sé, quindi OBS ha ciò che serve per prenderli uno a uno. Quegli ingressi li abbiamo visti su una console. Non li abbiamo ancora provati con OBS.'],
			['Mi serve il driver dei dispositivi virtuali di RØDE su Linux?', 'No. Il driver è per Windows e macOS. Su Linux gli ingressi sono normali canali USB che PipeWire elenca da solo.'],
			['Perché non vedo dieci ingressi?', 'Controlla che `lsusb -d 19f7:` mostri `19f7:0094`, cioè multitraccia attivo con ingresso espanso, e che la scheda audio sia sul profilo `HiFi`: [i controlli](guide:detect). Le altre modalità non le abbiamo ancora osservate.'],
			['Quale ingresso è il mix completo?', '«RODECaster Pro II Main», l’uscita Main della console, sui canali USB 1 e 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guide: il RØDECaster Pro II e il tuo computer' };
