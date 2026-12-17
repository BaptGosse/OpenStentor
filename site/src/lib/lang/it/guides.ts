import { COMPATIBLE, NAME } from '#lib/brand.ts';
import type { GuidesBundle, Library, Words } from '../types.ts';

const PARAMETER = 'usbhid.quirks=0x19f7:0x0094:0x00000400,0x19f7:0x0037:0x00000400,0x19f7:0x0092:0x00000400,0x19f7:0x0078:0x00000400';

export const WORDS: Words = {
	guides: 'Guide',
	guidesIntro: `Risposte brevi alle domande di chi collega un ${COMPATIBLE} a un computer, soprattutto su Linux. Servono anche se non usi ${NAME}.`,
	home: 'Home',
	onThisPage: 'In questa pagina',
	questions: 'Domande',
	related: 'Altre guide',
	checkedOn: 'Ultima verifica: {date}.',
	independence: `${NAME} è un progetto indipendente. Non è affiliato a RØDE Microphones, né approvato o sostenuto da questa società. RØDE e RØDECaster sono marchi del rispettivo titolare, citati qui solo per indicare con quale apparecchio funziona il software.`,
	more: 'Tutto il resto',
	moreText: 'Per installare OpenStentor, automatizzarlo o vedere cosa funziona già:',
	status: `${NAME} è in sviluppo. Le sue funzioni vengono verificate una dopo l’altra su un ${COMPATIBLE} vero, e ogni pagina dice cosa resta da provare.`,
	back: 'Tutte le guide'
};

export const LIBRARY: Library = {
	linux: {
		slug: 'rodecaster-pro-2-linux',
		title: `Usare il ${COMPATIBLE} su Linux`,
		seoTitle: `Usare il ${COMPATIBLE} su Linux`,
		description: `Il RODECaster Pro 2 funziona su Linux come scheda audio USB, senza driver. Le modalità USB, il multitraccia in PipeWire e come evitare i blocchi.`,
		summary: 'Cosa funziona senza installare nulla, le modalità USB, il multitraccia in PipeWire e come evitare che la console si blocchi.',
		lead: `Audio e scheda microSD funzionano senza installare nulla: il computer vede una normale scheda audio USB e un normale disco exFAT. L’app RØDECaster, però, esiste solo per Windows e macOS, e RØDE dice di non supportare ufficialmente Linux. Quello che segue è stato osservato su una console con firmware 1.7.7, usando PipeWire.`,
		published: '2026-12-16',
		modified: '2026-12-17',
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
								['Fader, mix, effetti, pad e registrazione sulla scheda', 'Funzionano sulla console, con o senza computer'],
								['Copiare le registrazioni sul computer', 'Funziona: [tre modi](guide:recordings)'],
								['Mettere i suoni sui pad', 'L’app di RØDE lo fa su Windows e macOS. Su Linux: [come](guide:pads)'],
								['Mandare ogni applicazione sul suo fader', `Funziona con PipeWire: [come](guide:faders)`],
								['Cambiare le impostazioni dal computer', `Non c’è un’app RØDE per Linux. ${NAME} ne copre una parte: [l’elenco](features)`],
								['Evitare che la console si blocchi', 'Con il guardiano dei pacchetti OpenStentor o con un’impostazione del kernel: [vedi sotto](#freeze)']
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
							'**Tutto ciò che fai sulla console.** Fader, mute, mix, effetti, SMART pad e registrazione sulla scheda non hanno bisogno di un computer.',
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
							'**I dispositivi virtuali.** Su Windows e macOS il driver di RØDE aggiunge Game, Music, A e B come uscite separate. Su Linux il driver non serve, perché queste uscite sono semplici canali USB: [ecco come usarle](guide:faders).',
							`**Gli aggiornamenti del firmware.** Passano dall’app di RØDE. ${NAME} non aggiorna il firmware.`
						]
					},
					{ p: `${NAME} è un’applicazione libera e open source che permette di fare una parte di tutto questo su Linux. L’[elenco delle funzioni](features) mostra cosa funziona, cosa è stato provato solo con una console simulata e cosa si fa ancora sulla console.` }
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
								['Multitraccia disattivato, ingresso USB 1 standard', '`19f7:0037`', 'Mix stereo. Non ancora osservato.'],
								['Multitraccia attivo (pre o post fader), ingresso USB 1 standard', '`19f7:0092`', 'Registrazione multitraccia. Non ancora osservata.'],
								['Multitraccia disattivato, ingresso USB 1 espanso', '`19f7:0078`', 'Non ancora osservato.'],
								['Multitraccia attivo, ingresso USB 1 espanso', '`19f7:0094`', 'Osservato su una console vera: [i canali](#multitrack).'],
								['Porta USB 2', '`19f7:0026`', 'Una seconda scheda audio. Non accetta comandi.'],
								['Aggiornamento del firmware', '`19f7:0030`', 'La console si sta aggiornando: non toccarla.']
							]
						}
					},
					{ p: 'Il multitraccia si attiva nelle impostazioni della console, in Outputs, Multitrack, USB (Uscite, Multitraccia, USB), secondo la guida di RØDE. Quando cambi modalità, la console sparisce dal bus USB per qualche secondo e poi ricompare con un altro ID.' }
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
				title: 'Evitare che la console si blocchi',
				blocks: [
					{ p: `Durante i test, riprodurre audio e leggere la scheda non hanno mai bloccato la console. Il problema viene dai programmi che la controllano dal computer, ${NAME} compreso. Quando uno di questi programmi apre una sessione, la console gli segnala ogni cambiamento, per esempio un fader mosso, e aspetta che il computer lo legga. Se il programma si chiude o va in crash, non legge più nessuno e la console aspetta all’infinito. Fader e pulsanti smettono di rispondere e bisogna riavviarla.` },
					{ p: 'Per evitarlo, qualcosa deve continuare a leggere. Il kernel Linux può farlo con un parametro, `HID_QUIRK_ALWAYS_POLL`. Questa è la riga per un Pro II, con le quattro modalità USB della tabella qui sopra:' },
					{ code: PARAMETER },
					{
						ul: [
							'Fedora e altre distribuzioni con grubby: `sudo grubby --update-kernel=ALL --args="…"` con il parametro qui sopra.',
							'GRUB sulle altre distribuzioni: aggiungilo a `GRUB_CMDLINE_LINUX` in `/etc/default/grub`, poi esegui `update-grub` o `grub2-mkconfig`.',
							'systemd-boot: aggiungilo a `/etc/kernel/cmdline`, poi reinstalla le voci di avvio del kernel.'
						]
					},
					{ p: 'Poi riavvia il computer, perché il kernel legge questo parametro solo all’avvio. Accetta in tutto quattro voci, per tutti i dispositivi insieme, quindi non copiare un elenco più lungo. Se hai già un `usbhid.quirks`, uniscili, altrimenti il secondo sostituisce il primo.' },
					{ note: `I pacchetti rpm, deb e Arch di ${NAME} installano un piccolo servizio, il guardiano, che fa questo lavoro senza parametro del kernel e senza riavvio. Parte quando colleghi la console, legge ciò che la console invia e lo scarta. È ancora in prova. Se né il guardiano né il parametro sono attivi, ${NAME} rifiuta di aprire la console, e il suo strumento \`openstentor-protect\` può impostare il parametro dopo averti mostrato cosa cambierà.` },
					{ p: 'Se la console è già bloccata, riavviala. La [pagina di aiuto sulla protezione dai blocchi](docs:install#freeze-protection) ha più dettagli.' }
				]
			},
			{
				id: 'where',
				title: `Cosa fa ${NAME}`,
				blocks: [
					{ p: `${NAME} mostra la console in tempo reale e ti permette di controllarla dal computer: elaborazione della voce, fader, mix, pad, registrazioni e show. È libero, con licenza MPL 2.0, e pensato prima di tutto per Linux. Le versioni per Windows e macOS non sono ancora state provate con una console. Puoi [scaricarlo](downloads) o leggere l’[elenco delle sue funzioni](features).` }
				]
			}
		],
		questions: [
			[`Esiste un’app ufficiale di RØDE per il ${COMPATIBLE} su Linux?`, 'No. L’app RØDECaster è disponibile per Windows e macOS, e RØDE dice che il suo software non è supportato ufficialmente su Linux. La console in sé viene vista come un dispositivo audio USB.'],
			['Il RODECaster Pro 2 funziona con PipeWire?', 'Sì, per l’audio. Su una console con firmware 1.7.7 in modalità multitraccia con ingresso espanso, PipeWire elenca sei uscite stereo e dieci ingressi stereo. Le altre modalità non sono ancora state osservate.'],
			['Il mio RODECaster Pro 2 non compare su Linux. Cosa devo controllare?', 'Collega un cavo dati alla porta USB 1, poi esegui `lsusb -d 19f7:` per sapere se il sistema la vede. Dopo guarda `wpctl status`, aggiorna PipeWire e i profili audio e prova il profilo Pro Audio della scheda. La porta USB 2 è una seconda scheda audio, separata. La guida su [la console non riconosciuta o senza audio](guide:detect) ripercorre ogni passaggio.'],
			['Perché i fader della mia console si bloccano?', 'Un programma controllava la console, poi ha smesso di leggere ciò che la console invia, e la console aspetta ancora di essere letta. Riavviala per farla ripartire. Il guardiano dei pacchetti OpenStentor o il parametro del kernel di questa pagina evitano che succeda di nuovo.'],
			['Posso registrare ogni fader su una traccia separata su Linux?', 'Sì. Con il multitraccia attivo, ogni fader è un ingresso a sé in PipeWire, e OBS, Ardour, Reaper o Audacity dovrebbero poterli registrare separatamente. [La guida a OBS](guide:obs) elenca gli ingressi e dice cosa non è ancora stato provato.'],
			['Ho appena collegato la console. Da dove comincio?', 'Collegala alla porta USB 1 e apri OpenStentor. Al primo avvio, quando una console risponde, la guida iniziale si apre da sola. Ha sei passi e puoi saltarne uno qualsiasi: lingua e tema, la console e il suo firmware, i microfoni, le cuffie, la disposizione dei fader e ciò che è stato impostato. Puoi riaprirla da Impostazioni e da Informazioni. Sulla console non viene creato, cancellato né azzerato nulla. Non è ancora stato provato su una console vera.']
		]
	},

	pads: {
		slug: 'rodecaster-suoni-sui-pad-dal-computer',
		title: `Caricare i suoni sui pad del ${COMPATIBLE}`,
		seoTitle: `Caricare i suoni sui pad del ${COMPATIBLE}`,
		description: `Carica file WAV o MP3 sui pad di un RODECaster Pro 2 dal computer: cosa accetta la console e come fare su Linux, senza l’app di RØDE.`,
		summary: 'I file che i pad accettano e i modi per caricarli, anche da Linux.',
		lead: `I pad del ${COMPATIBLE} riproducono file WAV o MP3. Su Windows e macOS li carichi trascinandoli nell’app di RØDE. Su Linux può farlo ${NAME}. Puoi anche registrare un suono su un pad direttamente sulla console, senza computer.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'accepts',
				title: 'Cosa accetta la console',
				blocks: [
					{
						ul: [
							'File WAV o MP3, secondo la guida di RØDE. La console elimina i file che non riesce a leggere.',
							'Otto pad per banco e otto banchi: 64 suoni, in 4 GB di memoria interna.',
							'Caricare un suono su un pad sostituisce quello che c’era.'
						]
					},
					{ p: `La console riproduce WAV stereo a 48 kHz e 24 bit. ${NAME} converte da solo gli altri file. Per farlo tu con ffmpeg:` },
					{ code: 'ffmpeg -i my-sound.ogg -ar 48000 -ac 2 -c:a pcm_s24le my-sound.wav' }
				]
			},
			{
				id: 'ways',
				title: 'I modi per caricare un pad',
				blocks: [
					{
						ul: [
							'**Sulla console.** Registra una sorgente del mixer su un pad, senza computer. Vedi la [guida di RØDE agli SMART pad](https://rode.com/en/user-guides/rodecaster-pro-ii/using-the-smart-pads).',
							'**Con l’app di RØDE,** su Windows o macOS: collega la porta USB 1 della console e trascina un file sul pad.',
							`**Con ${NAME},** su Linux: scegli il file nella pagina Pad.`
						]
					},
					{ p: 'In modalità trasferimento la console mette a disposizione la memoria dei pad come disco USB, quindi un gestore di file potrebbe copiarci dei suoni. Meglio evitarlo, perché RØDE non pubblica come è organizzata quella memoria.' }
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
					{ note: 'Durante il trasferimento la console non ha audio e i suoi comandi non rispondono, quindi non farlo in onda. Alla fine esce dalla modalità trasferimento, anche dopo un errore, se annulli o se chiudi l’applicazione. Se dovesse restarci, scollega il cavo USB e ricollegalo.' },
					{ p: `Inviare un suono a un pad è stato provato su un ${COMPATIBLE} vero e funziona. Le altre impostazioni dei pad finora sono state provate solo con la console simulata: vedi l’[elenco delle funzioni](features) e i [risultati dei test](tests).` }
				]
			}
		],
		questions: [
			['Quali file posso mettere sui pad?', 'WAV e MP3. Gli altri formati vanno prima convertiti, cosa che l’applicazione fa con ffmpeg.'],
			['Quanti suoni può contenere il RODECaster Pro 2?', 'Sessantaquattro, uno per pad: otto pad in ciascuno di otto banchi. La memoria interna è di 4 GB.'],
			['Posso caricare i pad senza l’app di RØDE?', 'Sì. Puoi registrare sul pad dalla console, oppure usare un’applicazione che gestisce la sua modalità trasferimento, come OpenStentor su Linux.'],
			['Perché l’audio si ferma mentre carico un pad?', 'Per mettere la sua memoria a disposizione del computer, la console entra in modalità trasferimento e taglia audio e comandi. Tutto torna alla fine del trasferimento.'],
			['Un pad può riprodurre un suono che sta sul computer?', 'Sì, con OpenStentor. Nell’editor di un pad trigger, «Su questo computer» può riprodurre un suono, inviare una scorciatoia da tastiera o eseguire un comando. OpenStentor deve essere aperto. Non è ancora stato provato su una console vera.'],
			['Come riproduco un suono che non è sulla console?', 'Nella pagina Pad di OpenStentor c’è un secondo lato, «Su questo computer». Ha dei riquadri, e ognuno riproduce un suono della tua libreria. Puoi averne quanti vuoi. Un riquadro suona con un clic, con un pad trigger MIDI della console, con una scorciatoia da tastiera o dalla riga di comando. Il suono esce dall’uscita abituale o da un canale della console, così arriva nello stream. Sulla console non si scrive nulla. Non è ancora stato provato su una console vera.']
		]
	},

	recordings: {
		slug: 'rodecaster-registrazioni-sul-computer',
		title: `Copiare le registrazioni dal ${COMPATIBLE}`,
		seoTitle: `Copiare le registrazioni dal ${COMPATIBLE}`,
		description: 'Tre modi per copiare le registrazioni di un RODECaster Pro 2 su un computer Linux: con un lettore di schede, con il cavo USB o con OpenStentor.',
		summary: 'Con un lettore di schede, con il cavo USB o con OpenStentor, che controlla ogni file copiato.',
		lead: `Le registrazioni del ${COMPATIBLE} sono sulla sua scheda microSD (o su un’unità USB), come file WAV a 24 bit e 48 kHz. Per copiarle puoi mettere la scheda in un lettore, chiedere alla console di condividerla via USB oppure usare ${NAME}, che controlla anche che le copie siano complete.`,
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
							'Aprila nel tuo gestore di file e copia i file. La scheda è exFAT, che Linux legge senza aggiungere nulla dal kernel 5.7. Con un kernel più vecchio, installa `exfatprogs` o `exfat-fuse`.',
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
					{ p: 'Collega al computer la porta USB 1 della console. La console condivide la sua scheda solo quando un’applicazione glielo chiede. È la «modalità trasferimento», che l’app di RØDE avvia su Windows e macOS. La scheda compare allora sul computer come un disco USB a parte, con l’etichetta `RodeCaster`, con lo stesso formato exFAT e le stesse cartelle descritte sopra.' },
					{ p: 'In quel periodo la console si comporta come se la scheda non ci fosse e taglia il suo audio, quindi non farlo durante una diretta. Se il cavo si scollega a metà, ricollegalo e ricomincia.' }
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
							'L’applicazione chiede alla console la modalità trasferimento, apre solo la sua scheda e la restituisce alla fine.',
							'Non scrive nulla sulla scheda e non cancella nulla.',
							'Dopo la copia confronta la dimensione e lo SHA-256 di ogni file.',
							'Se la copia si interrompe, riprende da dove si era fermata. Le registrazioni già copiate sono segnate nell’elenco.',
							'Può anche riprodurre una registrazione copiata ed esportare le tracce in FLAC o MP3 con ffmpeg.'
						]
					},
					{ note: `La copia con ${NAME} finora è stata provata solo con la console simulata e deve ancora essere confermata su un ${COMPATIBLE} vero. Se la console resta in modalità trasferimento, scollega il cavo USB e ricollegalo.` }
				]
			}
		],
		questions: [
			['Dove salva le registrazioni il RODECaster Pro 2?', 'Sulla scheda microSD, o su un’unità USB-C, come file WAV a 24 bit e 48 kHz. La console può registrare su entrambe contemporaneamente.'],
			['Mi serve l’app di RØDE per copiare le registrazioni?', 'No, puoi semplicemente estrarre la scheda e metterla in un lettore. Con il cavo USB, invece, serve un’applicazione che chieda alla console la modalità trasferimento.'],
			['Linux riesce a leggere la scheda della console?', 'Sì. La scheda è exFAT, che i kernel Linux leggono dalla versione 5.7 senza altri pacchetti.'],
			['È sicuro togliere la scheda con la console accesa?', 'Prima espellila dal menu della console o spegni la console, come consiglia RØDE. Non toglierla mai durante una registrazione.']
		]
	},

	faders: {
		slug: 'rodecaster-un-fader-per-app',
		title: 'Dai a ogni app il suo fader sul RØDECaster',
		seoTitle: 'Dai a ogni app il suo fader sul RØDECaster',
		description: 'Su Linux con PipeWire, manda gioco, musica e chat su fader separati del RODECaster Pro 2 e regola il volume di ciascuno.',
		summary: 'Gioco, musica e chat su fader separati, con PipeWire e senza driver.',
		lead: `Per abbassare il gioco senza abbassare gli amici, ogni applicazione deve arrivare su un canale suo. Su Windows e macOS ci pensa il driver di RØDE. Su Linux non serve: i canali del ${COMPATIBLE} ci sono già come uscite USB, e PipeWire può mandare un’applicazione su quella che vuoi.`,
		published: '2026-12-16',
		modified: '2026-12-17',
		sections: [
			{
				id: 'setup',
				title: 'Prepara la console',
				blocks: [
					{ p: `Attiva il multitraccia e scegli l’ingresso USB 1 espanso nelle impostazioni USB della console. La console ricompare allora sul bus USB come \`19f7:0094\`. È l’unica modalità osservata finora, le altre sono [elencate qui](guide:linux#usb-modes). Per controllare:` },
					{ code: 'lsusb -d 19f7:\nwpctl status' },
					{ p: 'In riproduzione dovrebbero comparire sei uscite: RODECaster Pro II System, Chat, Game, Music, Virtual A e Virtual B. Sulla console ognuna è un canale del mixer, e devi assegnarle un fader.' }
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
					{ p: 'Entrambi passano dal livello PulseAudio di PipeWire. Lo spostamento dura finché non chiudi l’applicazione.' },
					{
						ul: [
							'**Chiamate.** Usa la coppia Chat nei due sensi: RODECaster Pro II Chat come uscita e RODECaster Pro II Microphone come ingresso dell’applicazione di chiamata. La console toglie chi chiama da ciò che sente. Su Linux non è ancora stata provata nessuna chiamata vera.',
							'**Un’applicazione che ha scelto da sola il suo dispositivo** (lo fanno alcune app per le chiamate e alcuni giochi) non si può spostare da fuori. Devi cambiare il dispositivo nelle sue impostazioni.',
							'**Loop.** Non rimandare ciò che la console registra nelle sue stesse uscite, altrimenti ti senti.'
						]
					}
				]
			},
			{
				id: 'app',
				title: `Con ${NAME}`,
				blocks: [
					{ p: 'La pagina Computer ha una colonna per ogni uscita della console, nel colore del suo fader. Ogni applicazione aperta ha lì un riquadro, con il suo volume e il suo mute. Trascina il riquadro su un’altra colonna oppure usa il suo menu. Con «Sempre qui», la volta dopo l’applicazione torna sullo stesso fader. Se un’applicazione impone il proprio dispositivo, il suo riquadro lo dice e indica quale impostazione cambiare.' },
					{ note: `Lo spostamento di un’applicazione non è ancora stato verificato con un ${COMPATIBLE} vero. OpenStentor non sposta nulla finché non glielo chiedi.` }
				]
			}
		],
		questions: [
			['Posso mettere Discord, un gioco e Spotify su fader separati su Linux?', 'Sì, con la console in modalità multitraccia con ingresso espanso. Chat, Game e Music sono allora uscite PipeWire come le altre, e mandi ogni applicazione su quella che vuoi.'],
			['Mi serve il driver dei dispositivi virtuali di RØDE su Linux?', 'No. Quel driver è per Windows e macOS. Su Linux i canali compaiono appena la console è collegata nella modalità giusta.'],
			['Perché un’applicazione torna all’uscita principale dopo un riavvio?', 'Perché uno spostamento fatto con pavucontrol o pactl non viene conservato. In OpenStentor lo ricorda «Sempre qui».'],
			['Quale uscita uso per le chiamate?', 'La coppia Chat, come uscita e come ingresso dell’applicazione di chiamata. La console toglie chi chiama da ciò che sente.'],
			['Posso dare a un canale un nome mio?', 'Sulla console un canale porta il nome della sua sorgente. In OpenStentor puoi scrivere un altro nome nella pagina Canali. Compare ovunque nell’applicazione, ma resta sul computer e la console non lo conosce.'],
			['Come metto un microfono su un altro fader?', 'In OpenStentor premi «Disponi i canali» in alto nella pagina Canali e trascina la sorgente sul fader che vuoi. Puoi anche premere una sorgente e poi il punto dove va. Mentre disponi non si scrive nulla. Prima di applicare qualsiasi cosa la pagina chiede conferma se una sorgente si sentirebbe subito, e lo dice quando è un microfono che potrebbe innescare un fischio. Non è ancora stato provato su una console vera.']
		]
	},

	detect: {
		slug: 'rodecaster-non-rilevata-linux',
		title: `Linux non riconosce il RØDECaster o non si sente nulla`,
		seoTitle: `Linux non riconosce il RØDECaster o non si sente nulla`,
		description: 'RODECaster Pro 2 non riconosciuto o senza audio su Linux: cosa controllare con lsusb e wpctl, poi quale profilo e quale uscita audio scegliere.',
		summary: 'Cinque controlli da fare in ordine, dalla porta USB al mixer.',
		lead: `O il computer non vede la console, o la vede ma l’audio non entra e non esce. Parti dal cavo e arriva al mixer. Tutto quello che segue viene da una sola console, un ${COMPATIBLE} con firmware 1.7.7, e da un’istantanea del suo grafo PipeWire. Quello che non è stato provato è indicato come tale.`,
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
					{ p: 'L’ID del produttore è sempre `19f7`. L’ID del prodotto dipende dalle impostazioni USB della console. Gli ID possibili sono:' },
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
					{ p: 'Se hai appena cambiato le impostazioni USB, aspetta un momento: la console esce dal bus e ricompare con un altro ID. Con uno qualsiasi dei primi quattro ID il computer vede la console, quindi il cavo e la porta vanno bene. `19f7:0026` significa che il cavo è nella porta USB 2. Secondo RØDE, solo USB 1 offre il multitraccia e il trasferimento dei dati della scheda, e USB 2 è una seconda scheda audio con due ingressi e due uscite ([RØDE: connessioni USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii)).' },
					{ p: 'Se `lsusb` non elenca nulla, il computer non vede la console e il sistema audio non può farci niente. Prova un altro cavo, un’altra porta o un altro computer. Cavi difettosi e hub USB non sono stati provati.' }
				]
			},
			{
				id: 'card',
				title: '2. Il sistema audio vede la scheda?',
				blocks: [
					{ code: 'wpctl status' },
					{ p: 'Sulla console usata qui, la scheda si chiama «RODECaster Pro II», usa il driver `snd_usb_audio` e porta l’ID della sua modalità USB tra i componenti (`USB19f7:0094`).' },
					{ p: 'Se `lsusb` elenca la console ma `wpctl status` non elenca la scheda, per ora non se ne conosce la causa. È stato provato solo PipeWire 1.6.12, su un solo computer, e non PulseAudio da solo, un PipeWire più vecchio o un’altra distribuzione. Se chiedi aiuto, allega ciò che stampano `lsusb -d 19f7:` e `wpctl status`.' }
				]
			},
			{
				id: 'profile',
				title: '3. La scheda è su un profilo che mostra i canali?',
				blocks: [
					{ p: 'La scheda ha tre profili:' },
					{
						ul: [
							'`off`: la scheda esiste e non riproduce né registra nulla.',
							'`HiFi`, chiamato «RODECaster Pro II»: PipeWire elenca 6 uscite e 11 ingressi per la console, con i nomi dei suoi canali. I nomi vengono dal file dei casi d’uso della scheda nella configurazione ALSA del sistema.',
							'`pro-audio`, chiamato «Pro Audio»: 2 uscite e 2 ingressi. Le loro porte non sono state osservate.'
						]
					},
					{ p: 'Scegli il profilo nelle impostazioni audio del tuo desktop o nella scheda Configurazione di `pavucontrol`. Da terminale lo fa anche `pactl set-card-profile`: il nome della scheda assomiglia a `alsa_card.usb-R__DE_RODECaster_Pro_II_SERIAL-00`, dove SERIAL è il numero di serie della tua console. Questo comando non è stato provato su una scheda lasciata su `off`.' },
					{ p: 'Se vedi solo un dispositivo stereo «Analog» o «Digital», forse il tuo sistema non conosce ancora il profilo della console. Aggiornalo per prima cosa. Durante i test non è successo.' }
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
					{ p: 'dove ID è il numero che `wpctl status` mostra davanti all’uscita. I nomi della tabella vengono dall’istantanea, ma nessuno ha ancora mandato audio su ciascuna delle sei uscite.' }
				]
			},
			{
				id: 'console',
				title: '5. La console lascia passare l’audio?',
				blocks: [
					{ p: 'L’audio che esce dal computer arriva su un canale del mixer della console. Secondo RØDE, un Pro II assegna per impostazione predefinita il canale 7 a USB 1, il canale 8 a USB 1 Chat e il canale 9 a USB 2. Controlla sullo schermo della console che il canale esista con l’ingresso USB, che non sia in mute e che l’uscita che ascolti (cuffie, monitor) lo riceva.' },
					{ p: 'Un’uscita può portare il Main Mix, un Mix-Minus o un mix Custom. Il mix-minus è attivo per impostazione predefinita per USB Chat, USB 2 e CallMe: la sorgente viene esclusa da ciò che le viene rimandato, così chi chiami non sente sé stesso. Per questo un canale può sembrare muto senza che ci sia un guasto.' },
					{ p: 'Questo passaggio è lo stesso su qualsiasi computer, e le guide di RØDE lo spiegano ([canali e uscite](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels)).' }
				]
			},
			{
				id: 'other',
				title: 'Se la console ha smesso di rispondere',
				blocks: [
					{ p: 'Se fader e pulsanti hanno smesso di rispondere dopo che un programma aveva controllato la console, è un altro problema: si è bloccata. Vedi [come evitare che la console si blocchi](guide:linux#freeze).' }
				]
			},
			{
				id: 'sources',
				title: 'Fonti',
				blocks: [
					{
						ul: [
							'Gli ID USB: le note del progetto sul protocollo (`docs/protocol/values.md`, «Models and USB ids»).',
							'I nomi, i profili e i canali: un’istantanea anonimizzata del grafo PipeWire di un Pro II (`pw-dump`), conservata con i file di test del progetto (`crates/computer/tests/fixtures/dynamic.json`).',
							'Le impostazioni predefinite della console: le guide utente di RØDE, lette dal progetto a dicembre 2026 ([canali e uscite](https://rode.com/en-au/user-guides/rodecaster-pro-ii/setting-up-the-mixer-and-assigning-channels), [connessioni USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), [dispositivi virtuali](https://rode.com/en-hr/user-guides/rodecaster-pro-ii/virtual-devices)).',
							'Linux: l’[articolo del centro assistenza di RØDE su Linux](https://help.rode.com/hc/en-us/articles/9028082796175-Are-R%C3%98DE-USB-Products-Supported-on-Linux-Computers), secondo cui il riconoscimento e il funzionamento non sono garantiti.'
						]
					}
				]
			}
		],
		questions: [
			['Il mio RODECaster Pro 2 non compare su Linux. Da dove comincio?', 'Esegui `lsusb -d 19f7:`. Se la console compare, il computer la vede e il problema è nel sistema audio o sulla console. Se non compare nulla, controlla prima il cavo, la porta e il computer.'],
			['`lsusb` mostra 19f7:0026. Perché niente funziona come previsto?', 'Il cavo è nella porta USB 2, che è solo una seconda scheda audio. Spostalo sulla porta USB 1 per avere il multitraccia e i dati della console.'],
			['La console compare ma non sento niente. E ora?', 'Scegli «RODECaster Pro II System» come uscita del sistema, poi controlla sulla console che il canale USB 1 sia assegnato, non sia in mute e arrivi all’uscita che ascolti.'],
			['Quali configurazioni sono state provate?', 'Una sola: PipeWire 1.6.12 con una console con firmware 1.7.7. PulseAudio da solo, un PipeWire più vecchio, altre distribuzioni e le altre tre modalità USB sono ancora da provare.'],
			['È la stessa cosa di una console bloccata?', 'No. Una console bloccata non risponde più ai suoi pulsanti, dopo che un programma l’ha controllata. Qui i pulsanti funzionano, ma il computer non vede la console oppure non passa audio.']
		]
	},

	obs: {
		slug: 'rodecaster-obs-multitraccia-pipewire',
		title: 'Registra ogni fader su una traccia separata in OBS',
		seoTitle: 'Registra ogni fader su una traccia separata in OBS',
		description: 'Registra ogni fader di un RODECaster Pro 2 su una traccia separata in OBS, su Linux con PipeWire: la modalità USB da scegliere e i dieci ingressi.',
		summary: 'I dieci ingressi stereo della console in PipeWire e come portarli in OBS. La parte su OBS non è ancora stata provata.',
		lead: `Su Windows e macOS il driver di RØDE dà a OBS ogni fader del ${COMPATIBLE} come ingresso a sé. Su Linux ci pensa PipeWire, senza driver: ogni fader è un ingresso stereo. I nomi e i canali USB indicati qui sono stati osservati su una console vera, ma OBS non è ancora stato provato con questi ingressi.`,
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
					{ p: 'Dovresti vedere `19f7:0094`, cioè multitraccia attivo, pre o post fader, con l’ingresso espanso. L’istantanea è stata fatta in questa modalità. Pre fader e post fader non sono stati confrontati. Nelle altre tre modalità (`0037`, `0092`, `0078`) i dispositivi potrebbero avere altri nomi.' },
					{ p: 'RØDE documenta un flusso multitraccia a 16 canali per i suoi driver su Windows e macOS: il mix, i quattro ingressi XLR o TRS, il Bluetooth, i pad, poi USB Main, USB Chat e USB Secondary. Dal firmware 1.7.3, le note di versione di RØDE dicono che il multitraccia segue la disposizione del mixer. Gli ingressi qui sotto sono stati osservati in PipeWire con il firmware 1.7.7, e la loro disposizione è diversa da quella a 16 canali.' }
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
					{ p: 'I nomi vengono dalla configurazione della scheda audio. Resta da verificare, mandando un segnale su un fader dopo l’altro, che ogni coppia porti davvero il fader con lo stesso nome.' }
				]
			},
			{
				id: 'obs',
				title: '3. In OBS (non ancora provato)',
				blocks: [
					{ note: 'OBS non è ancora stato usato con questa console su Linux, né nella versione nativa né con Flatpak. I passaggi qui sotto dovrebbero funzionare, ma nessuno li ha provati.' },
					{
						ol: [
							'In OBS, aggiungi una sorgente di cattura audio per ogni fader che ti serve, prendi l’ingresso da PipeWire e sceglilo per nome: «RODECaster Pro II Fader 1», e così via.',
							'Nelle impostazioni audio di OBS, dai una traccia a ogni sorgente, poi scegli di registrare tutte quelle tracce. La documentazione di OBS spiega come.',
							'Imposta OBS a 48 kHz, la frequenza che la scheda tecnica di RØDE indica per la console (24 bit).',
							'Registra qualche secondo con un segnale su un solo fader alla volta e controlla che ogni traccia contenga solo quel fader.'
						]
					},
					{ p: 'RØDE ha anche una pagina su OBS e il multitraccia, scritta per il Duo e il suo driver su Windows e macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Cosa non è stato provato',
				blocks: [
					{
						ul: [
							'OBS stesso, nativo o in Flatpak, e qualsiasi altro programma di registrazione (Ardour, Audacity, Reaper).',
							'Le altre tre modalità USB, e la differenza tra pre fader e post fader.',
							'Un segnale su ogni coppia di canali, un fader dopo l’altro.',
							'Una versione di PipeWire diversa dalla 1.6.12, PulseAudio da solo, e qualsiasi altra distribuzione.'
						]
					},
					{ p: 'Durante i test, registrare audio non ha mai bloccato la console. Possono bloccarla i programmi che la controllano: vedi [come evitarlo](guide:linux#freeze). Se gli ingressi qui sopra non compaiono, leggi [la console non riconosciuta o senza audio](guide:detect).' }
				]
			},
			{
				id: 'sources',
				title: 'Fonti',
				blocks: [
					{
						ul: [
							'I nomi, il profilo e le coppie di canali: un’istantanea anonimizzata del grafo PipeWire di un Pro II (`pw-dump`), conservata con i file di test del progetto (`crates/computer/tests/fixtures/dynamic.json`). È stata fatta nella modalità `19f7:0094` con PipeWire 1.6.12.',
							'Gli ID USB e le modalità multitraccia: le note del progetto sul protocollo (`docs/protocol/values.md`).',
							'RØDE: la [guida utente alle connessioni USB](https://rode.com/en-au/user-guides/rodecaster-pro-ii/a-guide-to-setting-up-usb-connections-on-the-rodecaster-pro-ii), le [note di versione del firmware](https://update.rode.com/notes/rcp2/) e la scheda tecnica della console.'
						]
					}
				]
			}
		],
		questions: [
			['Posso registrare ogni fader di un RODECaster Pro 2 su una traccia separata in OBS su Linux?', 'Dovrebbe funzionare, perché PipeWire mostra ogni fader come ingresso stereo a sé e OBS può prenderli uno per uno. Questi ingressi sono stati osservati su una console vera, ma OBS non è ancora stato provato.'],
			['Mi serve il driver dei dispositivi virtuali di RØDE su Linux?', 'No, quel driver è per Windows e macOS. Su Linux gli ingressi sono normali canali USB, che PipeWire trova da solo.'],
			['Perché non vedo dieci ingressi?', 'Controlla che `lsusb -d 19f7:` mostri `19f7:0094`, cioè multitraccia attivo con ingresso espanso, e che la scheda sia sul profilo `HiFi` ([i controlli](guide:detect)). Le altre modalità non sono state osservate.'],
			['Quale ingresso è il mix completo?', '«RODECaster Pro II Main», l’uscita Main della console, sui canali USB 1 e 2.']
		]
	}
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guide per il RØDECaster Pro II su Linux' };
