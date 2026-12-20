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
		modified: '2026-12-19',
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
							'«Ascolta su questo computer» riproduce la copia di una registrazione che si trova su questo computer. Se non c’è, «Copia e ascolta qui» la copia, poi la riproduce quando la copia è finita. Può anche esportare le tracce in FLAC o MP3 con ffmpeg.',
							'Quando è la console stessa a riprodurre una registrazione dalla sua scheda, l’audio va alle uscite della console, non a questo computer, e la pagina lo dice: un computer silenzioso non è un guasto.'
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
		modified: '2026-12-19',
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
					{ p: 'La pagina Computer ha, nella scheda Riproduzione, una banda per ogni canale della console, una sotto l’altra, del colore del suo fader. Ogni applicazione è una riga nella banda su cui suona, con il suo nome, «In riproduzione» e una spia finché fa suono, il suo volume e il suo tasto mute. Le applicazioni che suonano vengono prima. Trascina una riga su un’altra banda (una banda vuota dice «Trascina qui un’applicazione») oppure usa il suo menu. Con «Sempre qui», l’applicazione tornerà sullo stesso fader la volta dopo e la sua riga dice «Suona su …». Se un’applicazione insiste sul suo dispositivo, la sua riga lo dice e ti indica quale impostazione cambiare.' },
					{ p: 'Quando un’applicazione comunica al sistema che cosa riproduce, la sua riga mostra il brano o il video al posto di «In riproduzione». Così riconosci un’applicazione web, che porta il nome del suo browser. Se un’applicazione produce più suoni, come due schede di un browser, scegli «Una riga per ogni suono» nel suo menu: ogni suono ha allora il proprio canale, il proprio volume e il proprio tasto di silenziamento.' },
					{ note: 'OpenStentor non sposta nulla finché non glielo chiedi.' }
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

	virtual: {
		slug: 'pulire-i-microfoni-per-discord-o-obs',
		title: 'Pulire i microfoni per Discord o OBS',
		seoTitle: 'Pulire i microfoni per Discord o OBS',
		description: 'Crea un canale virtuale con OpenStentor 0.7.0: i microfoni della tua RODECaster Pro 2 senza il rumore della ventola, come un solo microfono per Discord, OBS o una chiamata.',
		summary: 'Un solo microfono fatto dei canali che scegli, con taglio basso, riduzione del rumore e altri effetti, che Discord, OBS o una chiamata possono scegliere.',
		lead: `Un canale virtuale è un solo microfono fatto di più canali della ${COMPATIBLE}. Scegli cosa entra, cosa gli succede e da dove esce: i tuoi due microfoni senza il rumore della ventola, con i pad aggiunti così come sono, per Discord. Niente viene scritto nella console e i canali stessi non cambiano. È una scheda della pagina Computer, tra Riproduzione e Microfoni, in ${NAME} 0.7.0.`,
		credit: `Scritto da Baptiste Gosselin per ${NAME} 0.7.0, a partire dalla documentazione e dal codice del progetto. Gli effetti sono stati provati su suoni costruiti. Una voce vera in una chiamata vera, Windows, macOS e i cavi virtuali non sono ancora stati provati.`,
		published: '2026-12-19',
		modified: '2026-12-19',
		sections: [
			{
				id: 'make',
				title: '1. Crearne uno',
				blocks: [
					{
						ol: [
							'Apri Computer, poi la scheda Canali virtuali, e premi «Crea un canale virtuale».',
							'Scegli una partenza: «I miei microfoni, puliti» (entrano i canali che portano un microfono, taglio basso e riduzione del rumore sono accesi), «Microfoni e pad», «Tutto» (ogni canale, senza alcun effetto) oppure «Vuoto».',
							'Cambia il suo «Nome» se vuoi. È il nome che gli altri programmi mostreranno.'
						]
					},
					{ p: 'Da Canali, il tasto «Pulisci questo microfono per le chiamate…» sotto Voce apre la stessa scheda per quel solo microfono.' }
				]
			},
			{
				id: 'in',
				title: '2. Cosa entra',
				blocks: [
					{ p: 'Sotto «Cosa entra», i tasti sono i canali della console, con il loro colore e numero: premi un tasto per togliere un canale o rimetterlo. Un fader senza sorgente non viene mostrato. Ogni canale che entra ha il suo «Livello di …», da spento a +10 dB, e un tasto:' },
					{
						ul: [
							'«Effetti»: il canale passa dagli effetti;',
							'«Così com’è»: viene aggiunto dopo di essi. È il posto abituale di pad, musica e chiamate, perché la riduzione del rumore scambia per rumore tutto ciò che non è una voce.'
						]
					},
					{ p: 'Ciò che passa accanto agli effetti aspetta quanto loro, così i due restano in sincronia.' }
				]
			},
			{
				id: 'effects',
				title: '3. Cosa gli succede',
				blocks: [
					{ p: 'Sotto «Cosa gli succede», otto effetti, ciascuno una volta, in un ordine che cambi con «Prima» e «Dopo». L’audio passa dai tasti accesi, dall’alto in basso, poi dal master del mix e dal suo limiter. «Impostazioni di …» apre le impostazioni di un effetto: alcune in modalità semplice, tutte in modalità avanzata.' },
					{
						table: {
							head: ['Effetto', 'Cosa fa'],
							rows: [
								['Taglio basso', 'Toglie il rimbombo.'],
								['Riduzione del rumore', 'Toglie ciò che non è una voce: la ventola, la tastiera, la stanza.'],
								['Noise gate', 'Chiude l’audio finché nessuno parla.'],
								['De-esser', 'Ammorbidisce le «s» e le «sc».'],
								['Equalizzatore', 'Più pieno, più chiaro o più brillante.'],
								['Compressore', 'Avvicina le parole deboli e forti.'],
								['Gain', 'Più forte o più piano.'],
								['Limiter', 'Mai oltre un livello.']
							]
						}
					},
					{ p: 'Accendere o spegnere un effetto, spostarlo o cambiare un’impostazione avviene con una dissolvenza, così nulla scatta. La lettura accanto a un tasto acceso dice cosa l’effetto toglie in quel momento.' },
					{ p: 'La riduzione del rumore è [RNNoise](https://gitlab.xiph.org/xiph/rnnoise), uguale su Linux, Windows e macOS, senza niente da installare. Trattiene l’audio di 20 ms e la pagina lo dice: gli altri effetti non aggiungono nulla. Al 90 %, la forza abituale, il rumore può scendere al massimo di 20 dB; al 100 % una voce può suonare vuota.' }
				]
			},
			{
				id: 'out',
				title: '4. Da dove esce',
				blocks: [
					{ p: 'Sotto «Microfono per altri programmi» accendi l’interruttore, e Discord, OBS o una chiamata possono scegliere questo canale come microfono. «Nell’altro programma, scegli questo microfono:» mostra il suo nome, con «Copia il nome».' },
					{
						ul: [
							'In Discord: Impostazioni utente, Voce e video, Dispositivo di input, poi il nome mostrato.',
							'In OBS: aggiungi una cattura ingresso audio e scegli lo stesso nome.',
							'Quando un programma usa già un microfono, compare sotto «Da dove esce», e «Usa qui» gli dà questo canale.'
						]
					},
					{ p: 'Per la radio o la rete, scegli il canale virtuale come «Mix» della radio o di un’uscita in Trasmissione: un canale virtuale è anche un mix della scheda Mix. «Ascolta qui» lo riproduce su questo computer (Linux): i microfoni sono dentro, quindi usa le cuffie.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows e macOS',
				blocks: [
					{
						ul: [
							'Su Linux il microfono è una sorgente chiamata «RØDECaster: nome del canale», creata finché OpenStentor gira.',
							'Windows e macOS lasciano aggiungere un microfono solo a un driver, e OpenStentor non ne installa nessuno. Installa un cavo virtuale, [VB-CABLE](https://vb-audio.com/Cable/) su Windows o [BlackHole](https://github.com/ExistentialAudio/BlackHole) su macOS: OpenStentor lo trova, compare un interruttore e la pagina dice quale microfono scegliere nell’altro programma. Un cavo porta un solo canale.',
							'Senza cavo, le uscite di Trasmissione inviano comunque il canale, e OBS può leggerle. La registrazione della console non cambia.'
						]
					}
				]
			},
			{
				id: 'others',
				title: 'Altri modi per fare un microfono',
				blocks: [
					{ p: 'In fondo alla scheda, «Altri modi per fare un microfono» ne tiene altri due. «Nuova sorgente combinata» è fatta da PipeWire stesso: funziona anche quando OpenStentor è chiuso e può usare DeepFilterNet, una riduzione del rumore più forte, ma non ha livelli né altri effetti e compare solo dopo un riavvio di PipeWire. «Offri ogni canale agli altri programmi» dà a ogni canale il suo microfono, così com’è.' }
				]
			},
			{
				id: 'checked',
				title: 'Cosa è stato verificato',
				blocks: [
					{
						ul: [
							'Su suoni costruiti: un fruscio scende di più di 12 dB mentre una voce sintetica mantiene il suo livello entro 3 dB, il ritardo è quello che dice la pagina, l’ordine degli effetti conta e accendere, spostare o regolare un effetto non lascia alcun gradino nell’audio.',
							'Non ancora provato: una voce vera in una chiamata vera, Windows, macOS e i cavi virtuali.'
						]
					}
				]
			}
		],
		questions: [
			['Cambia qualcosa nella console?', 'No. Niente viene scritto nella console e i canali stessi non cambiano. Il canale virtuale esiste solo sul computer, finché OpenStentor gira.'],
			['Funzionerà in Discord e OBS?', 'Su Linux il microfono compare in entrambi. Su Windows e macOS serve un cavo virtuale. Una vera chiamata con esso non è ancora stata provata.'],
			['Perché i pad e la musica sono «Così com’è»?', 'La riduzione del rumore scambia per rumore tutto ciò che non è una voce: musica e suoni verrebbero tagliati. I tasti su «Così com’è» vengono aggiunti dopo gli effetti.'],
			['La riduzione del rumore aggiunge un ritardo?', 'Sì, 20 ms. La pagina lo dice e ciò che passa accanto agli effetti aspetta quanto loro, così tutto resta in sincronia.']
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
		title: 'Gestire uno show con OBS dalla console',
		seoTitle: 'Gestire uno show con OBS dalla console',
		description: 'Cambia scena in OBS dai pad di una RODECaster Pro 2, manda l’anteprima in onda, accendi il pad della scena in onda e regola un volume di OBS con un fader.',
		summary: 'Le scene sui pad, la modalità studio con un pad Take, un tally e un fader che regola un volume di OBS. Poi, su Linux, ogni fader sulla sua traccia.',
		lead: `Con ${NAME} 0.7.0 la ${COMPATIBLE} funziona come un piccolo mixer video per OBS. I pad sono i tasti delle scene, un pad manda l’anteprima in onda, il pad della scena in onda si accende e un fader può regolare il volume di un ingresso di OBS. ${NAME} parla con il server WebSocket integrato in OBS dalla versione 28, quindi non c’è nulla da installare in OBS. L’app di RØDE non controlla OBS. L’ultima parte di questa pagina, per Linux, mostra come registrare ogni fader sulla sua traccia.`,
		credit: `Scritto da Baptiste Gosselin per ${NAME} 0.7.0. Le richieste inviate a OBS sono state verificate sul protocollo di OBS 32.1.1. Il controllo di OBS non è ancora stato provato con una console vera. La parte multitraccia è stata verificata il 16 dicembre 2026 su una ${COMPATIBLE} con firmware 1.7.7 e PipeWire 1.6.12.`,
		published: '2026-12-16',
		modified: '2026-12-19',
		sections: [
			{
				id: 'server',
				title: '1. Attivare il server WebSocket in OBS',
				blocks: [
					{ p: 'Serve OBS 28 o più recente. Il server fa già parte di OBS ed è disattivato per impostazione predefinita. I nomi dei menu qui sotto sono quelli di OBS in inglese.' },
					{
						ol: [
							'In OBS apri Tools, poi WebSocket Server Settings.',
							'Spunta Enable WebSocket server. La porta è 4455 se non la cambi.',
							'Se OBS gira sul computer dove usi OpenStentor, la password è facoltativa. Se OBS gira su un altro computer, mettine una.',
							'Il pulsante Show Connect Info mostra l’indirizzo e la password, da copiare.'
						]
					},
					{ p: 'Il protocollo è descritto nella [documentazione di obs-websocket](https://github.com/obsproject/obs-websocket/blob/master/docs/generated/protocol.md) (in inglese).' }
				]
			},
			{
				id: 'connect',
				title: '2. Dire a OpenStentor dov’è OBS',
				blocks: [
					{
						ol: [
							'Apri la pagina OBS. Nella scheda Scene e pad, la prima riga, «Comanda OBS», ha un interruttore, spento per impostazione predefinita, e un tasto «Connessione».',
							'Premi «Connessione». In «Indirizzo di OBS» scrivi l’indirizzo nella forma `host:port`, per esempio `192.168.1.20:4455`. Lasciato vuoto, vuol dire questo computer, porta 4455. Premi «Applica».',
							'In «Password di OBS» scrivi la password del server se ne ha una, e premi «Applica». Viene conservata in un file che solo tu puoi leggere, e mai in un registro. «Dimenticala» la rimuove.',
							'Attiva «Comanda OBS».'
						]
					},
					{ p: 'La pagina dice a parole a che punto è la connessione. Se OBS è chiuso, OpenStentor riprova da solo, dopo 1, 2, 4 e 8 secondi e poi ogni 15 secondi. Non aspetta mai OBS, quindi l’interfaccia non si blocca.' }
				]
			},
			{
				id: 'scenes',
				title: '3. Scegliere il banco e le scene',
				blocks: [
					{ p: 'Se i tuoi pad sono pad video, vai al [passo 7](#video): questo non ti serve. Per i pad normali, attiva «Scene sui pad normali», poi scegli un banco della console e una scena per ogni pad che vuoi. Nulla si assegna da solo; «Riempi nell’ordine di OBS» prende le prime scene, nell’ordine in cui OBS le elenca.' },
					{ p: 'Solo un pad trigger può farlo, perché solo un pad trigger invia un messaggio a cui OpenStentor può rispondere. La pagina dice quali dei pad con una scena sono vuoti e quali fanno altro.' },
					{
						ul: [
							'«Trasforma i pad vuoti in pad trigger» crea un pad trigger in ogni posto vuoto che ha una scena. Non cambia mai un pad che ha un suono o un effetto.',
							'Un pad riceve la sua scena appena la scegli, e i collegamenti MIDI delle Impostazioni si attivano. Un pad che fa già altro viene lasciato com’è, e nominato.',
							'Il tasto «Prova» accanto a un pad fa ciò che fa il pad.'
						]
					},
					{ note: '«Trasforma i pad vuoti in pad trigger» scrive nella console, come scegliere il tipo di un pad vuoto nella pagina Pad. Salva prima la tua configurazione, come per ogni modifica.' }
				]
			},
			{
				id: 'studio',
				title: '4. Modalità studio, pad Take e transizione',
				blocks: [
					{ p: 'In modalità studio OBS mostra un’anteprima accanto alla scena in onda. Quando la modalità studio è attiva, un pad di scena mette la sua scena in anteprima e il pad Take manda l’anteprima in onda. Quando è disattivata, un pad di scena manda subito la sua scena in onda.' },
					{
						ul: [
							'«Pad Take»: scegli il pad che manda l’anteprima in onda. Fuori dalla modalità studio OBS lo rifiuta, e OpenStentor lo dice a parole.',
							'«Transizione»: Come in OBS, Taglio o Dissolvenza. «Come in OBS» non tocca la transizione che hai scelto lì. Per una dissolvenza, imposta la sua durata in «Durata della dissolvenza», in millisecondi.',
							'OpenStentor trova la transizione dal suo tipo, quindi i nomi delle tue transizioni e la lingua di OBS non contano.'
						]
					}
				]
			},
			{
				id: 'tally',
				title: '5. Tally: vedere la scena in onda',
				blocks: [
					{ p: 'Nella pagina il pad della scena in onda ha una spia rossa, «In onda», e il pad in anteprima una verde, «Anteprima».' },
					{ p: '«Accendi i pad in base alla scena in onda» fa lo stesso sulla console: il pad in onda diventa rosso e il pad in anteprima verde. La console non può attenuare un pad, quindi gli altri mantengono il loro colore. È disattivato per impostazione predefinita. I colori che i pad avevano tornano quando lo spegni, quando OBS sparisce e quando chiudi OpenStentor, e al prossimo avvio se OpenStentor è stato terminato a forza.' }
				]
			},
			{
				id: 'fader',
				title: '6. Un fader che muove il volume di un ingresso di OBS',
				blocks: [
					{ p: '«Volumi di OBS sui fader virtuali» collega ogni fader virtuale della console a un ingresso di OBS. Quando muovi il fader, il volume di quell’ingresso segue, da -100 a +26 dB, l’intervallo di OBS.' },
					{ p: 'Un fader fisico non viene mai mosso così, e niente viene scritto nella console. Nei primi istanti dopo la connessione della console non viene inviato nulla, quindi leggere i fader non muove mai OBS.' }
				]
			},
			{
				id: 'video',
				title: '7. Pad video',
				blocks: [
					{ p: 'La console ha dei pad video (Camera, Scene, Media, Overlay, Control), fatti per una RØDECaster Video. Senza di essa, «I pad video controllano OBS» (disattivato per impostazione predefinita) dà loro un significato in OBS: i tasti Camera e Scene mandano in onda la scena che hai scelto, i tasti Media riavviano o fermano una sorgente multimediale, i tasti Overlay mostrano o nascondono una sorgente, e i tasti Control fanno una dissolvenza al nero, prendono l’anteprima o fanno un taglio. Nulla è assegnato finché non scegli. «Prendi le scene di OBS nel loro ordine» lo fa per te: Camera 1 prende la prima scena, Camera 2 la seconda.' },
					{
						ul: [
							'«Rendi la banca 8 la banca video» trasforma i pad vuoti della banca 8 in pad video. Un pad di altro tipo viene lasciato com’è.',
							'«Mostra i nomi di OBS sulla console» rinomina i pad video secondo la loro scena o sorgente, tranne quelli che hai nominato tu.',
							'«Illumina i pad video come la scena in onda» li colora come il tally. Non è provato, perché i pad video non hanno un colore di tavolozza proprio.'
						]
					}
				]
			},
			{
				id: 'actions',
				title: '8. Altri pad per OBS',
				blocks: [
					{ p: 'Nell’editor di un pad, sotto «Comanda OBS», c’è più della scena:' },
					{
						table: {
							head: ['Azione del pad', 'Cosa fa'],
							rows: [
								['Cambia la scena di OBS', 'Manda una scena in onda.'],
								['Avvia o ferma la registrazione in OBS', 'Lo stesso pad avvia, poi ferma.'],
								['Avvia o ferma la diretta in OBS', 'Lo stesso pad avvia, poi ferma.'],
								['Mostra o nascondi una sorgente in OBS', 'In una scena che nomini. Mostra, nascondi o inverti.'],
								['Silenzia o riattiva una sorgente in OBS', 'Un ingresso audio di OBS. Acceso, spento o invertito.'],
								['Salva il replay buffer di OBS', 'Il replay buffer deve prima essere avviato in OBS.'],
								['Cattura uno screenshot in OBS', 'Un PNG della scena in onda, nella tua cartella Immagini. OBS scrive il file, quindi deve girare su questo computer.'],
								['Avvia o ferma la camera virtuale di OBS', 'Lo stesso pad avvia, poi ferma.']
							]
						}
					},
					{ p: 'Per lanciarne più d’una con una sola pressione, fai una composizione: la scheda Composizioni della pagina OBS esegue un elenco di passi (una scena di OBS, un mute, un mix, la registrazione) da un pad, una scorciatoia o la sua stessa riga.' }
				]
			},
			{
				id: 'dock',
				title: '9. Le scene e i pad dentro OBS',
				blocks: [
					{ p: 'Dalla 0.8.0 l’applicazione dà a OBS un dock: un pannello stretto che mostra le scene, i pad del banco con i loro colori, il registratore della console e un tasto mute per ogni canale. Conduci la trasmissione senza uscire da OBS.' },
					{
						ol: [
							'Nella pagina OBS dell’applicazione attiva «Dock in OBS» e premi «Copia».',
							'In OBS apri Dock, poi Dock browser personalizzati.',
							'Dai un nome al dock, incolla l’indirizzo e fai clic su Applica.'
						]
					},
					{ p: 'Il dock risponde solo su questo computer e il suo indirizzo contiene una chiave segreta: non mostrarlo in diretta. «Nuovo indirizzo» lo sostituisce e chiude i dock aperti. Su Linux con Wayland, OBS non ha dock del browser: incolla l’indirizzo in una finestra del browser. È stato provato in OBS 32.2 con la console simulata, non ancora con una vera.' }
				]
			},
			{
				id: 'trouble',
				title: 'Quando qualcosa non risponde',
				blocks: [
					{
						table: {
							head: ['Cosa vedi', 'Cosa controllare'],
							rows: [
								['La pagina dice che OBS non risponde', 'OBS è chiuso, o il suo server è disattivato (passo 1), o l’indirizzo o la porta sono sbagliati. Un altro computer può aver bisogno che il suo firewall lasci passare la porta.'],
								['Una password viene rifiutata', 'Scrivila di nuovo in «Password di OBS». Lasciarla vuota funziona solo se il server di OBS non ha password.'],
								['Una scena non esiste', 'Il nome deve essere quello che OBS mostra. Sceglilo dall’elenco che l’editor carica da OBS invece di scriverlo.'],
								['Il pad Take viene rifiutato', 'La modalità studio è disattivata in OBS.'],
								['Un pad non fa nulla', 'Non è un pad trigger, i collegamenti MIDI sono disattivati, «Comanda OBS» è disattivato, oppure OpenStentor non è in esecuzione. Funziona solo finché OpenStentor gira.'],
								['I pad non si accendono', '«Accendi i pad in base alla scena in onda» è disattivato, oppure sei in modalità semplice.']
							]
						}
					},
					{ p: 'Un problema viene detto una volta sola. Non viene ripetuto finché una richiesta non è riuscita o un’impostazione non è cambiata.' }
				]
			},
			{
				id: 'checked',
				title: 'Cosa è stato verificato',
				blocks: [
					{
						ul: [
							'Le richieste e le risposte seguono il protocollo di OBS 32.1.1.',
							'Nessuna console vera ha ancora comandato OBS. Non sono stati provati nemmeno OBS su un altro computer, OBS in Flatpak e OpenStentor su Windows e macOS.',
							'I pad di scena, il Take, la dissolvenza e il tally devono ancora essere visti in uno show vero.'
						]
					}
				]
			},
			{
				id: 'console',
				title: 'Multitraccia su Linux: mettere la console in modalità multitraccia',
				blocks: [
					{ p: 'Attiva il multitraccia e scegli l’ingresso USB 1 espanso nelle impostazioni USB della console (Outputs, Multitrack, USB, secondo la guida di RØDE). La console ricompare sul bus USB con un altro ID. Controlla:' },
					{ code: 'lsusb -d 19f7:' },
					{ p: 'Dovresti vedere `19f7:0094`, cioè multitraccia attivo, pre o post fader, con l’ingresso espanso. L’istantanea è stata fatta in questa modalità. Pre fader e post fader non sono stati confrontati. Nelle altre tre modalità (`0037`, `0092`, `0078`) i dispositivi potrebbero avere altri nomi.' },
					{ p: 'RØDE documenta un flusso multitraccia a 16 canali per i suoi driver su Windows e macOS: il mix, i quattro ingressi XLR o TRS, il Bluetooth, i pad, poi USB Main, USB Chat e USB Secondary. Dal firmware 1.7.3, le note di versione di RØDE dicono che il multitraccia segue la disposizione del mixer. Gli ingressi qui sotto sono stati osservati in PipeWire con il firmware 1.7.7, e la loro disposizione è diversa da quella a 16 canali.' }
				]
			},
			{
				id: 'inputs',
				title: 'Multitraccia su Linux: i dieci ingressi',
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
				id: 'tracks',
				title: 'Multitraccia su Linux: registrarli in OBS (non ancora provato)',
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
					{ p: 'Dalla 0.7.0 c’è un modo più semplice: attiva «Offri ogni canale agli altri programmi» (pagina Computer, scheda Canali virtuali, in fondo). Ogni canale compare allora in OBS come un microfono a sé, chiamato come nell’applicazione, per esempio `RØDECaster: Alice`, e nient’altro si sposta. È scritto, non ancora provato.' },
					{ p: 'RØDE ha anche una pagina su OBS e il multitraccia, scritta per il Duo e il suo driver su Windows e macOS: [How to use your RØDECaster Pro II Duo with OBS Multitrack](https://help.rode.com/hc/en-us/articles/6798161158671).' }
				]
			},
			{
				id: 'untried',
				title: 'Multitraccia: cosa non è stato provato',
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
			},
		],
		questions: [
			['Posso registrare ogni fader di un RODECaster Pro 2 su una traccia separata in OBS su Linux?', 'Dovrebbe funzionare, perché PipeWire mostra ogni fader come ingresso stereo a sé e OBS può prenderli uno per uno. Questi ingressi sono stati osservati su una console vera, ma OBS non è ancora stato provato.'],
			['Mi serve il driver dei dispositivi virtuali di RØDE su Linux?', 'No, quel driver è per Windows e macOS. Su Linux gli ingressi sono normali canali USB, che PipeWire trova da solo.'],
			['Perché non vedo dieci ingressi?', 'Controlla che `lsusb -d 19f7:` mostri `19f7:0094`, cioè multitraccia attivo con ingresso espanso, e che la scheda sia sul profilo `HiFi` ([i controlli](guide:detect)). Le altre modalità non sono state osservate.'],
			['Quale ingresso è il mix completo?', '«RODECaster Pro II Main», l’uscita Main della console, sui canali USB 1 e 2.'],
			['Devo installare qualcosa in OBS?', 'No. OBS 28 e successivi ha il server WebSocket integrato. Basta attivarlo, in Tools, WebSocket Server Settings.'],
			['OBS può girare su un altro computer?', 'L’indirizzo accetta `host:port`, quindi dovrebbe funzionare. Nessuno l’ha ancora provato. Metti allora una password e lascia passare la porta nel firewall.'],
			['Perché un pad non fa nulla?', 'Solo un pad trigger può comandare OBS, e OpenStentor deve essere in esecuzione con «Comanda OBS» attivo. [I controlli](#trouble) passano in rassegna le altre cause.'],
			['L’app di RØDE lo fa?', 'No. L’app di RØDE non controlla OBS e non esiste per Linux.']
		]
	},

	phone: {
		slug: 'controllare-la-console-dal-telefono',
		title: 'Controllare la console da telefono o tablet',
		seoTitle: 'Controllare la console da telefono o tablet',
		description: 'Muovi i fader, premi i pad e registra da un telefono o un tablet sulla stessa rete, con OpenStentor 0.7.0: attivazione, associazione, sicurezza.',
		summary: 'Una pagina per un telefono o un tablet sulla tua rete: fader, mute, pad e registratore, dopo l’associazione con un codice di 6 cifre.',
		lead: `Con ${NAME} 0.7.0, un telefono o un tablet sulla stessa rete può aprire una pagina che muove i fader, preme i pad e avvia la registrazione della ${COMPATIBLE}. Sul telefono non c’è nulla da installare, né su Android né su iOS. È disattivato finché non lo attivi. L’app di RØDE non ha una pagina così.`,
		credit: `Scritto da Baptiste Gosselin per ${NAME} 0.7.0, a partire dalla documentazione e dal codice del progetto. La pagina non è ancora stata provata con una console vera.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'on',
				title: '1. Attivarlo',
				blocks: [
					{ p: 'In Impostazioni, sotto «Controllo remoto», attiva «Controllo remoto da telefono o tablet». Le Impostazioni mostrano allora l’indirizzo della pagina, fatto così:' },
					{ code: 'http://192.168.1.20:9173/remote' },
					{ p: 'Il numero dopo i due punti è la porta, 9173 se non la cambi in «Porta del controllo remoto». Questa pagina viene servita su tutti gli indirizzi del computer, perché il telefono è un altro dispositivo. Tutto il resto di OpenStentor resta sul computer.' }
				]
			},
			{
				id: 'pair',
				title: '2. Associare il telefono',
				blocks: [
					{
						ol: [
							'Sul telefono, apri quell’indirizzo nel browser.',
							'La pagina chiede un codice. Scrivi quello di 6 cifre che le Impostazioni mostrano sotto «Codice di associazione».',
							'Il telefono è associato. Tiene una chiave nel suo browser, quindi non riscrivi il codice.'
						]
					},
					{ p: 'Un codice vale una volta sola, per 10 minuti. Dopo 5 tentativi sbagliati non funziona più e le Impostazioni ne mostrano uno nuovo. «Nuovo codice» ne crea uno in qualsiasi momento.' }
				]
			},
			{
				id: 'page',
				title: 'Cosa offre la pagina',
				blocks: [
					{
						ul: [
							'Il registratore: avvio, arresto, un marcatore e il tempo.',
							'I nove fader: tasti mute e ascolto per ognuno, un cursore sui virtuali e il livello dei fisici, che è mostrato e non si può muovere.',
							'I pad del banco, nei loro colori, con il banco precedente e il successivo. Un pad che suona solo finché lo si tiene suona finché il dito è sopra.'
						]
					},
					{ p: 'La pagina segue l’aspetto chiaro o scuro del telefono e parla la lingua dell’applicazione. Valgono le stesse regole dell’applicazione: un tasto del registratore funziona solo nello stato giusto.' }
				]
			},
			{
				id: 'safety',
				title: 'La sicurezza, a parole semplici',
				blocks: [
					{
						ul: [
							'Solo un dispositivo sulla stessa rete può raggiungere la pagina. Non è fatta per internet: non aprire la porta sul tuo router.',
							'Un dispositivo deve essere associato con il codice prima di poter fare qualsiasi cosa. Si possono associare fino a 16 dispositivi.',
							'Il traffico è HTTP semplice. Chiunque sulla stessa rete può leggerlo. Usa una rete di cui ti fidi, non un Wi-Fi pubblico.',
							'Il computer tiene solo un’impronta di ogni chiave, in un file che solo tu puoi leggere.',
							'Un telefono associato può fare solo ciò che mostra la pagina. Non raggiunge il resto dell’interfaccia di controllo di OpenStentor.'
						]
					},
					{ p: 'Per dimenticare i telefoni, premi «Dimentica i dispositivi associati» nelle Impostazioni. Li cancella e chiude le pagine aperte. Per fermare tutto, spegni l’interruttore: più nulla è in ascolto.' }
				]
			},
			{
				id: 'problems',
				title: 'Se la pagina non si apre',
				blocks: [
					{
						ul: [
							'OpenStentor deve essere in esecuzione, con l’interruttore attivo.',
							'Il telefono deve essere sulla stessa rete. Un Wi-Fi per gli ospiti spesso tiene separati i suoi dispositivi.',
							'Scrivi l’indirizzo esattamente come lo mostrano le Impostazioni, con `http://` e non `https://`.',
							'Un firewall del computer può bloccare la porta. Se le Impostazioni dicono «Attivo, non in ascolto», scegli un’altra porta in «Porta del controllo remoto».'
						]
					}
				]
			}
		],
		questions: [
			['Serve un’app sul telefono?', 'No. La pagina si apre nel browser, su Android e su iOS.'],
			['Funziona fuori casa?', 'No. È fatta per un telefono sulla stessa rete del computer e non va aperta a internet.'],
			['Qualcuno sul mio Wi-Fi può prendere il controllo della console?', 'Non senza il codice, e un codice vale una volta sola. Ma il traffico non è cifrato: qualcuno sulla stessa rete potrebbe leggere ciò che il telefono invia. Usa una rete di cui ti fidi.'],
			['L’app di RØDE lo fa?', 'No. L’app di RØDE non ha una pagina per telefono o tablet e non esiste per Linux.']
		]
	},

	radio: {
		slug: 'trasmettere-la-console-a-una-radio',
		title: 'Trasmettere la console a una radio online',
		seoTitle: 'Trasmettere la console a una radio online',
		description: 'Invia il mix di una RODECaster Pro 2 a Icecast, SHOUTcast o AzuraCast dal tuo computer con OpenStentor 0.7.0: un indirizzo, una prova, poi in onda.',
		summary: 'Il mix della console inviato a Icecast, SHOUTcast o AzuraCast dal computer: un indirizzo da incollare, una prova, poi in onda.',
		lead: `Con ${NAME} 0.7.0 il computer invia il mix della ${COMPATIBLE} a un server radio: Icecast, SHOUTcast o una stazione AzuraCast. L’audio viene letto dal cavo USB, codificato sul computer e inviato da lì. Niente passa dal cloud di RØDE, niente viene scritto nella console, e niente parte finché non premi «Vai in onda». Tutto sta nella pagina Trasmissione, scheda Radio.`,
		credit: `Scritto da Baptiste Gosselin per ${NAME} 0.7.0. Il 18 dicembre 2026 le richieste dell’applicazione sono state inviate a un vero server Icecast 2.4.4 e la lettura delle stazioni AzuraCast è stata confrontata con la demo pubblica. SHOUTcast non è ancora stato provato su un vero server, e nessuna trasmissione è ancora stata fatta da una vera console.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'need',
				title: 'Cosa serve',
				blocks: [
					{
						ul: [
							'La console collegata via USB, con l’audio USB attivo. La radio invia il mix principale della console, oppure un mix fatto sul computer, come scegli tu.',
							'`ffmpeg` con l’encoder del formato scelto: `libmp3lame` per l’MP3, `libopus` per l’Opus, `aac` per l’AAC. Su Fedora il pacchetto `ffmpeg-free` non ha un encoder MP3: usa il `ffmpeg` di RPM Fusion. Se manca, la pagina lo dice.',
							'Una password di sorgente: quella del server Icecast o SHOUTcast, oppure quella di un account DJ in AzuraCast.'
						]
					}
				]
			},
			{
				id: 'simple',
				title: '1. Indicare il server: incollare l’indirizzo',
				blocks: [
					{
						ol: [
							'Apri Trasmissione, poi la scheda Radio. Finché non è indicato un server, la pagina dice «Prima indica qui sotto il server della tua radio.»',
							'Nelle impostazioni del server, sotto «Dove trasmetti?», scegli AzuraCast, Icecast o SHOUTcast.',
							'Incolla l’indirizzo che ti ha dato la tua radio in «Incolla l’indirizzo che ti hanno dato» e premi «Compila». I campi si compilano da soli: il tipo, l’indirizzo, la porta, il mount point, l’utente e la password. Premi «Salva».'
						]
					},
					{ code: 'icecast://source:password@radio.esempio:8000/live\nshoutcast://radio.esempio:8000\nhttps://radio.esempio/public/la_mia_stazione' },
					{ p: 'La terza forma, l’indirizzo di una stazione AzuraCast, porta le impostazioni su AzuraCast. Il formato predefinito è MP3 a 128 kbit/s in stereo: ogni server lo accetta e ogni lettore lo legge. Una volta salvato, il server è una riga dell’elenco «Server», con il suo stato e i tasti «Modifica» e «Rimuovi».' }
				]
			},
			{
				id: 'air',
				title: '2. Provare, poi andare in onda',
				blocks: [
					{
						ol: [
							'Nelle impostazioni del server premi «Prova la connessione». L’applicazione si connette e si disconnette subito, senza trasmettere nulla, e dice a parole cosa ha risposto il server. Per SHOUTcast scopre anche se il server è in versione 1 o 2.',
							'In alto nella scheda premi «Vai in onda». La riga in cima alla pagina dice ora «In onda», con un tasto «Stop» che la termina.',
							'Per finire, premi «Stop». Anche chiudere OpenStentor ferma la trasmissione.'
						]
					},
					{ p: 'Lo stato è scritto a parole: connessione in corso, in diretta da 1:23 a 128 kbit/s, «Rifiutato: password errata», «Rifiutato: il mount point è già in uso» oppure «Il server non è raggiungibile. Nuovo tentativo tra 8 s». Con più server, «Vai in onda solo su …» ne mette in onda uno solo.' }
				]
			},
			{
				id: 'mix',
				title: '3. Scegliere cosa viene inviato',
				blocks: [
					{ p: 'Sotto «Mix», anche in modalità semplice, la radio invia il mix principale della console. Può inviare invece un mix fatto sul computer, per esempio senza il canale delle chiamate e con la musica un po’ più bassa: «Crea un mix per questo» ne crea uno con il nome della radio e glielo invia, e la [scheda Mix](guide:network#mixes) serve a regolarlo. Un livello cambiato in onda viene seguito subito, senza interruzioni. Tutti i server dell’elenco ricevono lo stesso mix.' },
					{ p: 'Anche un [canale virtuale](guide:virtual) può essere il mix della radio: i tuoi microfoni, puliti, senza i pad.' }
				]
			},
			{
				id: 'azuracast',
				title: '4. Con AzuraCast',
				blocks: [
					{
						ol: [
							'In AzuraCast, sotto il tuo account, crea una chiave API. Incollala in «Chiave API di AzuraCast», con l’«Indirizzo di AzuraCast» del pannello. Viene conservata in un file che solo tu puoi leggere.',
							'Premi «Trova le mie stazioni», scegli una stazione, poi il mount point di cui vuoi il «Formato». Il flusso prende il suo formato e il suo bitrate.',
							'Nella stazione apri Streamers/DJs e aggiungi un account. Scrivi il suo nome e la sua password in «Nome dell’account DJ» e «Password DJ»: AzuraCast non lascia rileggere a nessuno la password di un DJ. La connessione va alla porta DJ della stazione.'
						]
					}
				]
			},
			{
				id: 'advanced',
				title: '5. In modalità avanzata',
				blocks: [
					{
						ul: [
							'Il «Formato audio»: MP3, Opus o AAC, e il «Bitrate». L’Opus suona meglio a basso bitrate, ma solo Icecast lo accetta.',
							'«Aggiungi un altro server»: più radio insieme. Per ogni formato e ogni bitrate gira una sola codifica, condivisa da tutte le destinazioni che la usano.',
							'«Mostra il nome del suono in riproduzione» lascia che il nome del suono del soundboard prenda il posto del «Nome del programma» finché suona. Il «Nome del programma», visibile anche in modalità semplice, viene inviato come brano in corso ai server che lo accettano. Un flusso Opus non ha titolo.',
							'«Vai in onda quando la console avvia la registrazione», disattivato per impostazione predefinita: la trasmissione parte con il registratore della console e si ferma con lui.'
						]
					}
				]
			},
			{
				id: 'breaks',
				title: 'Quando la connessione cade',
				blocks: [
					{ p: 'Una destinazione che perde il suo server riprova dopo 2, 4, 8 e 16 secondi, poi ogni 30 secondi. Una password sbagliata o un formato rifiutato non vengono riprovati: la pagina li mostra e li correggi tu. Se la console sparisce o `ffmpeg` si ferma, tutto si ferma e la pagina dice perché.' }
				]
			},
			{
				id: 'safety',
				title: 'Password',
				blocks: [
					{
						ul: [
							'Le password e la chiave AzuraCast sono conservate in file che solo tu puoi leggere, mai in un registro né in un messaggio d’errore.',
							'La connessione al server radio non è cifrata da OpenStentor. Una password inviata a un server attraverso internet viaggia in chiaro, a meno che tu non lo raggiunga tramite un tunnel. La porta TLS di Icecast non è supportata.',
							'La chiave AzuraCast va all’indirizzo che hai indicato: preferisci un indirizzo `https://`.'
						]
					}
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows e macOS',
				blocks: [
					{ p: 'La radio funziona allo stesso modo sui tre sistemi: la console viene letta tramite PipeWire su Linux, e tramite i dispositivi audio della console su Windows e macOS, scritto e lì non ancora provato. Se la console gira a 44,1 kHz, l’encoder segue la sua frequenza. Su macOS la prima lettura aspetta il permesso di usare il microfono.' }
				]
			},
			{
				id: 'checked',
				title: 'Cosa è stato verificato',
				blocks: [
					{
						ul: [
							'Il 18 dicembre 2026, contro Icecast 2.4.4: una sorgente che si connette, un mount point già in uso rifiutato, una password errata rifiutata, il vecchio metodo dei server precedenti alla 2.4 e il titolo inviato.',
							'L’elenco delle stazioni AzuraCast, confrontato con quello della demo pubblica.',
							'Non ancora provato: SHOUTcast 1 e 2 su un vero server, una trasmissione intera da una vera console e la radio su Windows e macOS.'
						]
					}
				]
			}
		],
		questions: [
			['L’audio passa dal cloud di RØDE?', 'No. Viene letto dal cavo USB, codificato sul computer e inviato direttamente al tuo server radio.'],
			['Perché su Fedora manca l’MP3?', 'Il pacchetto `ffmpeg-free` di Fedora non ha un encoder MP3. Installa il `ffmpeg` di RPM Fusion, oppure scegli l’Opus se il tuo server è un Icecast.'],
			['Posso trasmettere a due radio insieme?', 'Sì, con «Aggiungi un altro server», in modalità avanzata. Due server con lo stesso formato e lo stesso bitrate costano una sola codifica.'],
			['Posso tenere le chiamate fuori dalla trasmissione?', 'Sì. Crea un [mix sul computer](guide:network#mixes) senza il canale delle chiamate, poi sceglilo sotto «Mix».']
		]
	},

	network: {
		slug: 'condividere-l-audio-sulla-rete-locale',
		title: 'Condividere l’audio della console sulla tua rete',
		seoTitle: 'Condividere l’audio della console sulla tua rete',
		description: 'Ascolta una RODECaster Pro 2 su un telefono, una TV o in VLC sulla stessa rete, oppure inviala a una regia via RTSP o NDI, con OpenStentor 0.7.0.',
		summary: 'Un link d’ascolto per ogni dispositivo di casa, un mix fatto per l’occasione e flussi a bassa latenza per una regia: RTP, RTSP, NDI.',
		lead: `Con ${NAME} 0.7.0 il computer condivide l’audio della ${COMPATIBLE} con gli altri dispositivi della rete: un telefono, una televisione, un altro computer, una regia. Tutto è disattivato per impostazione predefinita, niente esce verso internet e niente viene scritto nella console. Sta nella pagina Trasmissione, scheda Rete locale: una riga per ogni modo di ascoltare, con il suo interruttore, cosa fa attivarlo e per chi, il suo stato a parole, il suo indirizzo e «Copia l’indirizzo».`,
		credit: `Scritto da Baptiste Gosselin per ${NAME} 0.7.0, a partire dalla documentazione e dal codice del progetto. Niente su questa pagina è ancora stato provato con una vera console, e l’uscita NDI non è stata provata da nessuna parte.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'listen',
				title: '1. Ascoltare su un telefono o in VLC',
				blocks: [
					{
						ol: [
							'Apri Trasmissione, poi la scheda Rete locale, e attiva la riga «Ascolta in un browser o in VLC».',
							'Su quella riga premi «Impostazioni» e scegli la «Qualità»: Normale (MP3 a 128 kbit/s), Alta (MP3 a 320 kbit/s) o Senza perdita (FLAC).',
							'Premi «Copia l’indirizzo» e aprilo sull’altro dispositivo.'
						]
					},
					{ code: 'http://192.168.1.20:9174/listen' },
					{ p: 'Un browser, VLC, mpv, Kodi o una televisione lo riproduce, con circa un secondo di ritardo. Senza `/listen`, l’indirizzo apre una pagina con un lettore e i passaggi per VLC e OBS. In OBS: aggiungi una sorgente multimediale, togli la spunta a File locale e incolla l’indirizzo. La riga dice quanti ascoltano: «Attivo, 3 in ascolto».' },
					{ p: 'MP3, Opus, AAC e FLAC richiedono `ffmpeg`; se manca, la pagina dice come installarlo. La prima volta Windows chiede se lasciar passare l’applicazione: consenti solo le reti private.' }
				]
			},
			{
				id: 'who',
				title: '2. Scegliere chi può ascoltare',
				blocks: [
					{
						ul: [
							'Per impostazione predefinita, chiunque sulla rete: «Chiunque sulla tua rete». Un indirizzo di internet non riceve mai risposta.',
							'«Link privato» aggiunge una chiave casuale all’indirizzo: senza di essa non si sente nulla. «Crea un nuovo link privato» ne fa un altro e il vecchio indirizzo smette di funzionare.',
							'In modalità avanzata: «Nome utente e password» e «Solo questi indirizzi», un elenco di indirizzi o intervalli.'
						]
					},
					{ p: 'Un rifiuto non dice mai quale controllo è fallito. La pagina del telecomando da telefono offre «Ascolta il mix» solo quando l’ascolto non ha chiave, password né elenco.' }
				]
			},
			{
				id: 'mixes',
				title: '3. Inviare un mix fatto sul computer',
				blocks: [
					{ p: 'Ciò che esce non deve per forza essere il mix della console. La scheda Mix della pagina Trasmissione crea mix separati dai canali multitraccia, per inviare esattamente ciò che serve e lasciare fuori dei canali. Non è la pagina Mix della console: lì non viene scritto nulla.' },
					{
						ol: [
							'Nella scheda Mix premi «Aggiungi un mix» e dagli un «Nome», per esempio «Radio».',
							'Il banco ha una striscia per ogni canale della console, chiamata come nell’applicazione. Il tasto di una striscia è acceso finché il canale è nel mix; premerlo toglie il canale o lo rimette. Muovi il suo fader per il livello; un indicatore segue ogni canale e il mix.',
							'Nelle impostazioni di un’uscita scegli il mix sotto «Mix». «Crea un mix per questo» fa le due cose insieme: crea un mix con il nome dell’uscita e glielo invia.'
						]
					},
					{ p: 'In modalità avanzata ogni striscia ha anche un panning, e il mix ha gli effetti di un canale (guadagno, bassi, medi e alti, filtro passa-alto, compressore), un «Ritardo (ms)», un’«Uscita» mono o stereo e un «Limiter» a -1 dBFS, da lasciare acceso. «Ascolta qui» riproduce il mix su questo computer (Linux): i microfoni sono dentro, quindi usa le cuffie. Un livello che si muove viene seguito in circa dieci millisecondi, senza interrompere l’uscita. Solo il passaggio tra mono e stereo, o l’eliminazione del mix, riavvia ciò che lo invia.' }
				]
			},
			{
				id: 'channels',
				title: '4. In modalità avanzata: inviare più canali',
				blocks: [
					{ p: '«Cosa viene inviato» offre anche «Mix principale e fader da 1 a 8» o «Un altro elenco di canali», scritto con virgole: `main,fader-1,fader-2`. Quanti canali passano dipende dall’uscita:' },
					{
						table: {
							head: ['Uscita', 'Canali'],
							rows: [
								['Ascolto in MP3 o AAC', 'al massimo 2'],
								['Ascolto in Opus o FLAC', 'al massimo 8'],
								['Ascolto in WAV', 'quanti l’elenco'],
								['Flusso a bassa latenza', 'al massimo 64, 8 consigliati per i ricevitori AES67'],
								['RTSP e NDI', 'quanti l’elenco']
							]
						}
					},
					{ p: 'I nomi dei canali sono scritti nella descrizione del flusso, ma la maggior parte dei lettori li ignora.' }
				]
			},
			{
				id: 'rtp',
				title: '5. Un flusso a bassa latenza per VLC e PipeWire',
				blocks: [
					{ p: 'La riga «Bassa latenza per VLC e Linux» invia l’audio non compresso a un gruppo multicast, circa 100 ms dopo la console, e lo annuncia ogni 5 secondi. PipeWire lo trova su un altro computer che ascolta questi annunci.' },
					{ p: 'VLC non può aprire questo flusso da un indirizzo `rtp://`. Tre modi, mostrati sulla riga finché gira:' },
					{
						ul: [
							'In VLC: Playlist, Rete locale, Flussi di rete (SAP).',
							'«Salva un file per VLC» scrive `OpenStentor.sdp` nella tua cartella Download. In VLC: Media, Apri file, sceglilo.',
							'Quando anche «Ascolta in un browser o in VLC» è attivo, «Apri in VLC» è un indirizzo da incollare in Apri flusso di rete. Ha la stessa protezione degli altri indirizzi HTTP.'
						]
					},
					{ note: 'Un flusso multicast non può essere protetto: tutta la rete può riceverlo. Nelle impostazioni della riga, «Un solo computer (privato)» lo invia a un solo indirizzo e non lo annuncia.' }
				]
			},
			{
				id: 'rtsp',
				title: '6. Un flusso RTSP per una regia',
				blocks: [
					{ p: 'La riga «Per VLC e OBS» dà un indirizzo che VLC, ffplay e la sorgente multimediale di OBS (File locale senza spunta) sanno aprire. L’audio non è compresso, arriva circa 100 ms dopo la console, e 8 lettori possono ascoltare insieme, 64 al massimo. In modalità avanzata si possono cambiare la porta e il percorso.' },
					{ code: 'rtsp://192.168.1.20:8554/mix' },
					{ p: 'Quando la rete blocca l’UDP, chiedi il TCP al lettore, per esempio `vlc --rtsp-tcp rtsp://192.168.1.20:8554/mix`. «Solo questi indirizzi» e «Nome utente e password» proteggono anche l’RTSP, ma lì la password viaggia in chiaro e non esiste un link privato.' }
				]
			},
			{
				id: 'ndi',
				title: '7. Audio NDI® per una regia (non ancora provato)',
				blocks: [
					{ p: 'La riga «Per i programmi video» fa comparire la console nei programmi NDI della rete: OBS con il suo plugin NDI, vMix, NDI Studio Monitor. La sorgente porta il nome del computer seguito dal «Nome della sorgente NDI» che scegli in modalità avanzata, per esempio «STUDIO (OpenStentor)».' },
					{
						ul: [
							'Servono GStreamer, il suo plugin NDI (`gst-plugin-ndi` in alcune distribuzioni) e il runtime NDI, installato da ndi.video. OpenStentor non include mai la libreria di NDI.',
							'Quando manca un pezzo, la pagina dice quale e l’interruttore resta spento.',
							'NDI non può essere protetto da una password.'
						]
					},
					{ note: 'Questa uscita è stata scritta a partire dalla documentazione del plugin GStreamer, senza un plugin NDI con cui provarla. NDI® è un marchio registrato di Vizrt NDI AB.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows e macOS',
				blocks: [
					{ p: 'Su Linux, e su BSD con PipeWire, tutto funziona. Su Windows e macOS la console viene letta tramite i suoi dispositivi audio, un solo flusso condiviso da tutte le uscite: scritto e lì non ancora provato. Le uscite di rete, i mix fatti sul computer e l’interfono richiedono la console a 48 kHz e lo dicono quando gira a 44,1 kHz. Su macOS la prima lettura aspetta il permesso di usare il microfono. «Ascolta qui» per ora esiste solo su Linux.' }
				]
			},
			{
				id: 'checked',
				title: 'Cosa è stato verificato',
				blocks: [
					{
						ul: [
							'Niente su questa pagina ha ancora girato con una vera console.',
							'Resta da vedere con veri lettori: i campi RTSP in VLC, ffplay e OBS, l’annuncio letto da VLC e il file per VLC, le impostazioni `ffmpeg` di ogni formato e l’uscita NDI con un vero plugin.'
						]
					}
				]
			}
		],
		questions: [
			['Serve un’app sul telefono?', 'No. L’indirizzo si apre nel browser, su Android e su iOS.'],
			['L’audio esce verso internet?', 'No. Tutto resta sulla rete locale. Non aprire queste porte sul tuo router.'],
			['Quanto ritardo devo aspettarmi?', 'Circa un secondo per l’ascolto in un browser, circa 100 ms per il flusso a bassa latenza, l’RTSP e l’NDI, e una ventina di millisecondi per [l’interfono](guide:intercom).'],
			['Posso lasciare un canale fuori da ciò che viene inviato?', 'Sì. Crea un [mix sul computer](#mixes) senza quel canale, poi sceglilo sotto «Mix».']
		]
	},

	intercom: {
		slug: 'interfono-con-una-regia',
		title: 'Parlare con la regia tramite un interfono',
		seoTitle: 'Parlare con la regia tramite un interfono',
		description: 'Parla con una regia o con un altro computer da una RODECaster Pro 2, nei due sensi, via VBAN con OpenStentor 0.7.0: Voicemeeter o un’app per telefono.',
		summary: 'L’audio della console verso una regia e la voce della regia su un canale della console, a una ventina di millisecondi, via VBAN.',
		lead: `Con ${NAME} 0.7.0 la ${COMPATIBLE} e una regia parlano nei due sensi sulla rete locale, a una ventina di millisecondi. L’interfono usa VBAN, il protocollo di Voicemeeter e delle sue app per telefono, e funziona anche tra due computer che hanno ${NAME}. Sta nella pagina Trasmissione, scheda Rete locale, con due righe: «Parla con qualcuno in un’altra stanza» e «Ascolta qualcuno in un’altra stanza».`,
		credit: `Scritto da Baptiste Gosselin per ${NAME} 0.7.0. L’intestazione VBAN è stata confrontata il 18 dicembre 2026 con la specifica di VB-Audio, revisione 13. Parlare con Voicemeeter e con le app VBAN non è ancora stato provato, né l’interfono con una vera console.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'send',
				title: '1. Inviare l’audio alla regia',
				blocks: [
					{
						ol: [
							'Apri Trasmissione, poi la scheda Rete locale, e trova la riga «Parla con qualcuno in un’altra stanza».',
							'Su quella riga premi «Impostazioni» e scrivi l’«Indirizzo dell’altro computer». Senza indirizzo non viene inviato nulla, e un indirizzo di internet viene rifiutato.',
							'Attiva la riga. Il suo stato dice dove invia: «Attivo, invia a …».'
						]
					},
					{ p: 'In modalità avanzata dai un «Nome del flusso» da 1 a 16 caratteri: l’altro lato deve aspettarsi lo stesso nome. «Cosa viene inviato» è per impostazione predefinita il mix stereo. Può essere un elenco di canali o un [mix fatto sul computer](guide:network#mixes), per esempio un ritorno per la regia senza la musica.' }
				]
			},
			{
				id: 'receive',
				title: '2. Ascoltare la regia nella console',
				blocks: [
					{
						ol: [
							'Sulla riga «Ascolta qualcuno in un’altra stanza» premi «Impostazioni» e scegli il «Canale della console»: Chat per impostazione predefinita. La voce della regia ha allora un suo fader sulla console.',
							'«Accetta da questi indirizzi»: se è vuoto, viene accettato solo l’indirizzo scritto sull’altra riga.',
							'Attiva la riga. Mostra il livello di ciò che arriva: «Attivo, livello … dB» oppure «Attivo, in attesa di audio».'
						]
					},
					{ p: 'In modalità avanzata «Nome del flusso da riprodurre» è quello che la regia invia, e se l’audio gracchia puoi alzare il «Buffer (ms)»: 20 per impostazione predefinita, da 5 a 500. Viene riprodotto solo il 48 kHz, e la riproduzione si chiude da sola dopo un secondo senza nulla in arrivo. Su Linux non cambia mai l’uscita predefinita né un altro flusso.' }
				]
			},
			{
				id: 'other',
				title: '3. Dall’altra parte',
				blocks: [
					{
						ul: [
							'Con Voicemeeter, su Windows: nella sua finestra VBAN, un flusso in ingresso con l’indirizzo di questo computer e il nome che invii, e un flusso in uscita verso questo computer, con il nome che riproduci, a 48 kHz.',
							'Con un’app VBAN per telefono: gli stessi due nomi e gli stessi due indirizzi.',
							'Con un altro computer che ha OpenStentor: le stesse impostazioni, con i nomi incrociati.'
						]
					}
				]
			},
			{
				id: 'protect',
				title: 'Cosa protegge l’interfono',
				blocks: [
					{ p: 'VBAN non ha password e non è cifrato. L’elenco degli indirizzi accettati e il nome del flusso sono l’unica protezione, e l’indirizzo di un mittente può essere falsificato su una rete locale: tieni l’interfono su una rete di cui ti fidi.' }
				]
			},
			{
				id: 'systems',
				title: 'Linux, Windows e macOS',
				blocks: [
					{ p: 'Su Linux la voce viene riprodotta nella console da `pw-cat`. Su Windows e macOS viene riprodotta nell’uscita audio della console il cui nome porta il nome del canale (Chat, System, Game, Music, Virtual A, Virtual B); se nessuna corrisponde, la pagina elenca le uscite che vede. Entrambi sono scritti, lì non provati, e richiedono la console a 48 kHz.' }
				]
			},
			{
				id: 'checked',
				title: 'Cosa è stato verificato',
				blocks: [
					{
						ul: [
							'L’intestazione dei pacchetti, confrontata con la revisione 13 della specifica VBAN: 28 byte, le frequenze di campionamento nell’ordine della specifica, al massimo 256 campioni e 1436 byte per pacchetto, porta 6980.',
							'Non ancora provato: Voicemeeter, le app per telefono e l’interfono con una vera console.'
						]
					}
				]
			}
		],
		questions: [
			['Quanto ritardo devo aspettarmi?', 'Una ventina di millisecondi su una rete locale, più il buffer che scegli.'],
			['Serve Voicemeeter?', 'No. Va bene qualsiasi software VBAN, un’app per telefono o un altro computer che ha OpenStentor.'],
			['Posso usarlo attraverso internet?', 'No. Un indirizzo di internet viene rifiutato, e VBAN non ha né password né cifratura.'],
			['Perché la voce della regia gracchia?', 'La rete non regge. In modalità avanzata alza il «Buffer (ms)», per esempio a 40.']
		]
	},

	guest: {
		slug: 'ricevere-un-ospite-a-distanza',
		title: 'Ricevere un ospite a distanza',
		seoTitle: 'Ricevere un ospite a distanza',
		description: 'Porta un ospite a distanza su una RODECaster Pro 2 con un link VDO.Ninja, oppure con Discord o Zoom, senza account, con OpenStentor 0.7.0. Passo dopo passo.',
		summary: 'Un link per l’ospite, la sua voce sul canale Chat e un ritorno in cui sente tutti tranne sé stesso. Con VDO.Ninja o con la tua app di chiamata.',
		lead: `Con ${NAME} 0.7.0 un ospite ti raggiunge dal suo browser con un semplice link, senza account e senza installare nulla, e la sua voce arriva sul canale Chat della console. La scheda Ospiti della pagina Trasmissione crea il link con VDO.Ninja, un servizio libero e open source, oppure ti lascia usare l’app di chiamata che preferisci. CallMe e il cloud di RØDE non vengono usati.`,
		credit: `Scritto da Baptiste Gosselin per ${NAME} 0.7.0, a partire dalla documentazione e dal codice del progetto. I link seguono la documentazione di VDO.Ninja. La scheda non è ancora stata provata con una vera console.`,
		published: '2026-12-18',
		modified: '2026-12-19',
		sections: [
			{
				id: 'invite',
				title: '1. Mandargli un link',
				blocks: [
					{
						ol: [
							'Apri Trasmissione, poi la scheda Ospiti, e premi «Invita un ospite». Viene creata una stanza con un nome casuale di 20 caratteri.',
							'Copia il «Link per il tuo ospite» con «Copia» e invialo in un messaggio. «Link copiato» lo conferma.',
							'Il tuo link si apre nel tuo browser. Consenti il suo microfono.'
						]
					},
					{ p: 'All’ospite serve solo il link: nessun account, niente da installare. Non c’è un codice QR.' }
				]
			},
			{
				id: 'console',
				title: '2. Inviare la chiamata alla console',
				blocks: [
					{
						ol: [
							'Appena il tuo browser riproduce audio, compare sotto «Invia la chiamata alla console». Se più browser lo fanno, scegli quello che ha il tuo link.',
							'Premi «Usa per la chiamata».',
							'Alla fine premi «Stop»: ciò che era stato sostituito torna com’era.'
						]
					},
					{ p: 'Il browser suona allora sul canale Chat, e l’ospite si sente sulla console come ogni altra voce. Ascolta il ritorno USB 1 chat, che contiene tutto tranne l’ospite: sente tutti tranne sé stesso. Nessun’altra applicazione viene spostata.' },
					{ note: 'La console deve essere in modalità multitraccia dinamica, come per il resto dell’instradamento audio. La scheda Verifiche della pagina Computer dice come.' }
				]
			},
			{
				id: 'own',
				title: 'Con la tua app di chiamata',
				blocks: [
					{ p: '«Chiamalo con la tua applicazione» elenca le applicazioni che hanno audio: Discord, Zoom, Jitsi o un telefono collegato in Bluetooth. Scegli la tua e premi «Usa per la chiamata». OpenStentor si occupa solo dell’instradamento qui sopra; la chiamata resta nell’applicazione.' }
				]
			},
			{
				id: 'terminal',
				title: 'Da un terminale',
				blocks: [
					{ code: 'openstentor guest invite\nopenstentor guest invite --no-open' },
					{ p: 'Il primo comando stampa il link dell’ospite, poi il tuo, e apre il tuo. Il secondo li stampa soltanto.' }
				]
			},
			{
				id: 'privacy',
				title: 'Cosa resta privato',
				blocks: [
					{
						ul: [
							'Le voci vanno da browser a browser. I server di VDO.Ninja aiutano i due browser a trovarsi e rilanciano l’audio quando non c’è un percorso diretto.',
							'Il nome della stanza è l’unico segreto: chiunque abbia il link può entrare. Dallo solo al tuo ospite e premi «Nuova stanza» per cambiarlo.',
							'Non vengono usati né CallMe, né il cloud di RØDE, né alcuna registrazione.'
						]
					}
				]
			},
			{
				id: 'checked',
				title: 'Cosa è stato verificato',
				blocks: [
					{
						ul: [
							'I parametri dei link (`room`, `director`, `showdirector`, `audioonly`, `novideo`) sono quelli che VDO.Ninja documenta.',
							'Non ancora provato: la scheda con una vera console, l’instradamento verso Chat e USB 1 chat e una chiamata intera.'
						]
					}
				]
			}
		],
		questions: [
			['L’ospite deve installare qualcosa?', 'No. Bastano un browser recente e il link.'],
			['Serve un account VDO.Ninja?', 'No. VDO.Ninja non chiede alcun account, né a te né all’ospite.'],
			['Perché l’ospite sente un’eco?', 'Il suo browser non ascolta USB 1 chat. «Usa per la chiamata» lo imposta per l’applicazione scelta; controlla che sia il browser che ha il tuo link.'],
			['Posso usare Discord al suo posto?', 'Sì. Scegli Discord sotto «Chiamalo con la tua applicazione»: la voce arriva su Chat allo stesso modo.']
		]
	},
};

export const GUIDES: GuidesBundle = { words: WORDS, library: LIBRARY, indexTitle: 'Guide per il RØDECaster Pro II su Linux' };
