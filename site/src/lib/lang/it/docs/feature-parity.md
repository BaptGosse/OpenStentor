# Parità di funzioni con gli strumenti ufficiali del RØDECaster

Questa pagina elenca ciò che il RØDECaster Pro II (e il suo fratello minore, il RØDECaster Duo) sa fare, con il proprio
touchscreen e con il software per computer di RØDE, e quanto di tutto questo OpenStentor copre oggi. È scritta a partire dalle
guide utente pubbliche di RØDE, dagli articoli del centro assistenza e dalle note di versione del firmware (fonti e dettagli numerici in
[reference-values.md](reference-values.md)). Non riproduce i testi di RØDE.

Come leggere le colonne:

- **Dove, ufficialmente**: `console` (solo touchscreen e pulsanti), `app` (solo l’applicazione ufficiale per computer), `both`.
- **Da FW**: il primo firmware che offre la funzione, quando RØDE lo documenta; `1.0.0` significa «dal lancio»;
  un trattino significa che le fonti non lo dicono.
- **OpenStentor oggi**: `yes`, `yes (sim)`, `partial`, `no`, `out of scope` o `n/a`, giudicato dal codice e dal registro dei test.
  `yes` significa visto funzionare su una console reale. `yes (sim)` significa scritto
  e utilizzabile con la console simulata integrata, ma non ancora confermato su una reale. I test sono scritti ma non sono ancora stati
  eseguiti, quindi `(sim)` non significa testato. `partial` indica nelle Note che cosa manca. Considera questa colonna un’istantanea: il codice cambia in fretta.
- Le voci che per natura può fare solo lo strumento ufficiale sono segnate **fuori ambito**, con un rimando allo strumento ufficiale.

Nomi: RØDE ora chiama la sua applicazione per computer «RØDECaster App» (introdotta con l’app 2.0.94, maggio 2025). Le guide più vecchie
e alcune pagine dicono ancora «RØDE Central», che oggi è il nome dell’app multiprodotto separata di RØDE.

## 1. Ingressi e microfoni

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Quattro ingressi combo XLR/TRS (microfono, linea, strumento) | both | 1.0.0 | yes (sim) | L’elenco degli ingressi e lo stato di ciascuno vengono letti; le righe seguenti dicono cosa si può scrivere. |
| Gain del microfono in dB (passi + e -) | both | 1.0.0 | yes (sim) | L’intervallo del preamplificatore va da 0 a 76 dB. |
| Alimentazione phantom (48 V) attiva/disattiva | both | 1.0.0 | yes (sim) | |
| Tipo di microfono («mic locker»: livello e timbro per ogni microfono) | both | 1.0.0 | yes (sim) | I undici tipi offerti dalla console si possono scegliere. |
| Modalità di ingresso dinamico/condensatore universale, Line-in, strumento | both | 1.0.0 | yes (sim) | Gain ed elaborazione vengono ricordati per ogni tipo di ingresso dal 1.2.0. |
| Inversione di fase (polarità) | console | - | yes (sim) | Non documentato nella guida pubblica. |
| Collegamento stereo di ingressi adiacenti (1-2, 2-3, 3-4) | both | 1.0.0 | yes (sim) | La coppia collegata è panpottata tutta a sinistra e tutta a destra, due indicatori per fader. |
| Colore del canale | both | 1.0.0 | yes (sim) | |
| Nomi personalizzati dei canali | console | - | partial | Puoi dare un nome a un canale dal titolo della pagina Canali; il nome resta su questo computer, per ogni console e per ogni canale, e non viene mai scritto sulla console. Viene mostrato finché il canale riproduce la sorgente per cui è stato dato; svuotandolo torna il nome della sorgente. |
| Canale Bluetooth (un dispositivo alla volta) | both | 1.0.0 | yes (sim) | Gain/trim attivi dal 1.1.2. |
| Canali USB 1 Main, USB 1 Chat, USB 2 | both | 1.0.0 | yes (sim) | La sorgente si può scegliere e se ne può impostare il livello. |
| Canali wireless: ricevitori RØDE Series IV integrati (due sul Pro II, uno sul Duo) | both | 1.2.0 | partial | Un canale wireless può essere assegnato a un fader. Impostazioni, Microfoni wireless, e la pagina Canali mostrano il trasmettitore di ogni ricevitore: connesso o no, batteria, muto e registrazione, per quanto la console li invia. Finora non è stato letto nulla da un trasmettitore reale, quindi il significato di questi valori è la migliore lettura dei loro nomi (vedi [values.md](protocol/values.md), sezione 2.4). Il nome di un trasmettitore non viene inviato: solo il suo modello, che è una lettura probabile. |
| Associare / dissociare un trasmettitore wireless, stato (connessione, registrazione, mute, batteria) | both | 1.2.0 | partial | Lo stato viene letto, mai scritto. L’abbinamento e la separazione si fanno sulla console. I numeri di serie restano nascosti finché non li chiedi e non finiscono mai in un registro né in un’esportazione. I valori del segnale sono mostrati come vengono inviati in modalità avanzata: la loro scala non è nota. |
| Controllo dalla console del trasmettitore Wireless PRO | console | 1.3.2 | no | |
| Ricevitore Wireless GO II / GO (Gen 3) / ME / PRO su USB 2 come canale stereo aggiuntivo | both | 1.5.0 | no | |
| Ricevitore Wireless MICRO CAMERA su USB 2 | both | 1.6.5 | no | |
| Microfoni USB RØDE collegati a USB 2 (PodMic USB, NT-USB+, NT-USB Mini, VideoMic NTG, VideoMic GO II, XCM-50, XDM-100) | both | 1.3.2 | no | L’elaborazione della console non si applica a loro; l’elaborazione propria del microfono si controlla dalla schermata del canale. I microfoni USB di altri produttori non sono supportati da RØDE. |
| Canali CallMe (ospiti remoti) come ingressi del mixer | both | 1.6.3 | partial | I canali di chiamata si possono assegnare a un fader e se ne può impostare il livello. Vedi la sezione 9. |
| Ingressi dei dispositivi virtuali (Game, Music, A, B) | both | 1.3.4 / 1.4.4 | yes (sim) | Su Linux la pagina Computer sposta le applicazioni su di essi. |
| Ingresso cuffia TRRS da 3,5 mm (solo Duo) | console | Duo launch | yes (sim) | Condivide il mix di Headphones 1. |

## 2. Elaborazione dei canali

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Elaborazione attiva/disattiva per canale (qualsiasi canale tranne i SMART pad) | both | 1.0.0 | yes (sim) | Corretto nel 1.3.3: l’elaborazione restava attiva dopo il riavvio anche se era stata disattivata. |
| Editor semplice (Depth, Sparkle, Punch) | both | 1.0.0 | yes (sim) | La scala visualizzata è presunta, da confermare su hardware. |
| Editor avanzato, una pagina per ogni processore APHEX, visualizzatore in tempo reale | both | 1.0.0 | yes (sim) | Le curve sono tracciate per l’equalizzatore, il filtro, il gate, il de-esser e il compressore. La riduzione del guadagno non è mostrata: la console non invia alcun valore per essa (vedi la riga sulla misura Broadcast). |
| Filtro passa-alto | both | 1.0.0 | yes (sim) | Alcuni flag di estensione dell’intervallo hanno un significato sconosciuto. |
| Noise gate (soglia, attacco, hold, rilascio, range, isteresi) | both | 1.0.0 | yes (sim) | Le unità visualizzate sono ancora in fase di calibrazione. Etichette corrette nel 1.0.6. |
| De-esser (attenua le sibilanti) | both | 1.0.0 | yes (sim) | |
| Compressore | both | 1.0.0 | yes (sim) | Gestione del rapporto corretta nel 1.6.3 e nel 1.7.0. Curva di visualizzazione del rapporto non confermata. |
| EQ parametrico a tre bande (shelf basso, campana media, campana alta, gain, Q) | both | 1.0.0 | yes (sim) | |
| Aural Exciter | both | 1.0.0 | yes (sim) | Problema di rumore corretto nel 1.5.2. |
| Big Bottom | both | 1.0.0 | yes (sim) | |
| Pan | both | 1.0.0 | yes (sim) | I canali collegati in stereo sono panpottati tutti a lato. |
| Preset di elaborazione: Neutral, Podcast Studio, Broadcast | both | 1.0.0 | yes (sim) | La scelta del preset viene scritta; prima del 1.0.8 i preset non venivano azzerati con un nuovo show. |
| Salvare ed eliminare i preset di elaborazione dell’utente | console | 1.0.0 | partial | I tuoi preset sono salvati sul computer, non sulla console. |
| Effetti di canale sempre attivi: riverbero ed eco | console | 1.0.0 | yes (sim) | Riverbero ed eco si trovano nel passaggio Effects della pagina Channels. |
| Indicatore della riduzione del guadagno mostrato nella modalità di misurazione Broadcast | console | 1.0.0 | no | Niente da tracciare: lo stato della console contiene solo indicatori di livello e di picco, e nessun documento del protocollo nomina un valore per ciò che compressore, gate o de-esser tolgono. Non mostrata piuttosto che inventata. Il registro dei test (E05-40) la chiede a una console. |
| Controlli di dettaglio degli effetti vocali | console | 1.0.9 | yes (sim) | Il passaggio Effects della pagina Channels li offre. |

## 3. Fader e mix

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Sei fader fisici e tre fader virtuali (Pro II); quattro più tre (Duo) | both | 1.0.0 | yes | Posizioni, colori e mute dal vivo vengono mostrati. |
| Assegnare qualsiasi ingresso a qualsiasi fader; disposizione con trascinamento | both | 1.0.0 | partial | La sorgente di un canale si sceglie nella pagina Canali. «Disponi i canali» (il pulsante in alto in quella pagina) mostra i fader in ordine con le sorgenti che non sono su nessuno: trascina una sorgente o un fader su un fader per metterla lì o scambiare i posti, rilascia un fader sull’elenco per liberarlo, oppure scegline uno e poi scegli dove va, anche con la tastiera. Durante la disposizione non si scrive nulla: le modifiche sono elencate («Fader 3: Music al posto di Game»), una sorgente che si sentirebbe appena arriva viene annunciata prima di applicare (un fader alzato, uno di cui la console non dice la posizione, un canale in ascolto, una sorgente con un livello proprio in un mix), poi i passi sono scritti uno alla volta, in un ordine che non chiede mai una sorgente su due fader, fermandosi se nel frattempo una sorgente cambia sulla console, e il risultato viene confrontato con l’intero stato della console prima di essere dato per fatto. Si sposta solo la sorgente: la pagina dice che gate, EQ, compressore, de-esser, preset, pan e muto restano con il fader. Un solo Annulla, con la stessa domanda, riporta la disposizione precedente, e dopo un arresto a metà si può rimettere nella bozza. Le disposizioni si possono conservare con un nome per ogni console, e «come su una console nuova» è offerto per la Pro II e la Duo (guide). Scritto; non ancora provato sul simulatore né su una console vera. |
| Controllo del livello dei fader dal computer | app | - | yes | Visto sui fader virtuali. Il livello di un fader fisico si può scrivere solo dopo averlo attivato nelle impostazioni. |
| Mute per canale | both | 1.0.0 | yes | Dalla pagina Console, dalla pagina Mixes e dalla riga di comando. |
| Listen (solo) per canale, in modalità post-fader o pre-fader | both | 1.0.0 | yes | Il solo si sente unicamente su Headphones 1. |
| Back-channel premendo insieme Listen e Mute | console | 1.0.0 | no | |
| Indicatori di livello: Default o Broadcast (dBFS più riduzione del guadagno) | console | 1.0.0 | partial | Lo stile si può scegliere in Impostazioni; la riduzione del guadagno non è mostrata, la console non ne invia alcun valore. |
| Marcatori di guadagno unitario, indicazione «fader a zero» | console | 1.0.5 | yes (sim) | Sui fader disegnati in Mix e Computer e sulla pagina Console: il segno lungo sta a 0 dB e un secondo gli sta di fronte; entrambi si ispessiscono quando il cursore è su 0 dB, e il segno più basso diventa lungo e rosso quando il fader è in fondo. Non viene scritto nulla. |
| Encoder: premendo si passa tra le uscite di monitor e i canali virtuali, tenendo premuto si mette in mute il canale virtuale selezionato | console | 1.0.5 / 1.0.6 | no | Azione solo hardware. |
| Sub-mix personalizzato per uscita: livello per canale, collegamento al mix principale con scarto, mute | both | 1.0.8 | yes (sim) | Livello, collegamento al mix principale e mute si impostano nella matrice della pagina Mixes. |
| Mix-minus per uscita (attivo in modo predefinito per USB Chat, USB 2 e CallMe) | both | 1.0.0 | yes (sim) | Ogni uscita può escludere la propria sorgente. |
| Opzione Main Mix per uscita (predefinita per le cuffie dal 1.1.2) | both | 1.1.2 | yes (sim) | |
| Routing personalizzato per USB 1 Main, USB 1 Chat, USB 2 e Bluetooth | both | 1.0.5 | yes (sim) | |
| Ducking (controllo della profondità, vale anche per i canali dei suoni) | console | 1.3.2 / 1.3.3 | yes (sim) | La profondità del ducker si può impostare nella pagina Mixes. |
| Mute di emergenza | console | - | partial | Solo lettura. |

## 4. Uscite e monitoraggio

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Quattro uscite cuffie (Pro II), due (Duo), manopole hardware del livello indipendenti | console | 1.0.0 | partial | Livelli letti. |
| Tipo di cuffie: sensibilità alta o bassa | both | 1.0.0 | yes (sim) | Ottimizza la gestione dei livelli. |
| Modalità del mix cuffie (Main Mix predefinito; personalizzato) | both | 1.1.2 | yes (sim) | |
| Uscita monitor (casse) stereo bilanciata con livello sull’encoder | console | 1.0.0 | partial | Il livello segue l’encoder della console; mute, mute automatico e livello fisso si possono impostare. |
| Mute automatico del monitor quando un fader di microfono è alzato | both | 1.0.0 | yes (sim) | Dal 1.0.4 il mute automatico scatta solo con i fader dei microfoni. |
| Mute automatico dell’uscita Bluetooth | both | 1.0.4 | yes (sim) | |
| Livello fisso (livello di linea) dell’uscita monitor | both | 1.0.0 | yes (sim) | |
| Controllo del livello di uscita di monitor e Bluetooth nella schermata di riproduzione delle registrazioni | console | 1.0.5 | no | |
| Master Compellor (compressore sulle uscite del Main Mix) | both | 1.0.0 | yes (sim) | Applicato ai file di registrazione del mix principale dalla 1.3.2. |
| Ritardo dell’uscita, da 0 a 2 s, a passi di 1 ms (pulsanti da 100 ms) | both | 1.0.0 | partial | Il ritardo del mix principale va al millisecondo o a tasti da 100 ms, da 0 a 2 s. La console tiene un solo ritardo (`masterDelayOn`, `masterDelaySeconds`) e di nessun’altra uscita è nota una proprietà, quindi non c’è un ritardo per uscita da offrire. |
| Commutazione di USB 1 Main tra stereo e multitraccia | both | 1.0.5 | yes (sim) | La console si disconnette per un momento quando cambia; OpenStentor chiede prima. |
| Modalità di ingresso USB 1 espansa (dispositivo virtuale) | both | 1.3.4 | partial | Funzione del driver per Windows e macOS. Su Linux l’interruttore «Offri ogni canale agli altri programmi» (pagina Computer, in fondo a Canali virtuali) crea un microfono virtuale per il mix principale e per ogni fader che porta una sorgente, chiamato come nell’applicazione, con un tasto che copia il nome. Scritto, non ancora provato; vedi [platforms.md](platforms.md#channels-offered-to-other-software). |
| Modalità Listen (pre/post-fader) | both | 1.0.0 | yes (sim) | |

## 5. SMART pad (tutti i tipi)

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| 8 pad per banco, 8 banchi (64 azioni) sul Pro II; 6 pad, 48 azioni sul Duo | both | 1.0.0 | yes | Cambio di banco ed elenco dei pad. |
| Nomi e colori dei pad | both | 1.0.0 | yes (sim) | |
| Svuotare un pad, cambiare il tipo di pad | both | 1.0.0 | yes (sim) | |
| Le opzioni del pad vengono azzerate quando si cambia banco (comportamento) | console | 1.0.5 | n/a | |
| Pad di suono: assegnare un file WAV o MP3 | both | 1.0.0 | yes | Tramite la modalità trasferimento; converte in WAV stereo a 48 kHz e 24 bit con ffmpeg. |
| Pad di suono: esportare l’audio sul computer | app | 1.0.0 | yes (sim) | Salvato intero o tagliato ai suoi limiti. |
| Riproduzione del pad di suono: Toggle / One Shot / Hold | both | 1.0.0 | yes (sim) | |
| Pad di suono: Loop (non in One Shot) | both | 1.0.0 | yes (sim) | |
| Pad di suono: Replay o Continue (in Toggle) | both | 1.0.2 | yes (sim) | |
| Pad di suono: taglio di inizio e fine, dissolvenze in entrata e in uscita, cursore di scorrimento | both | 1.0.0 | yes (sim) | Pagina a parte. |
| Pad di suono: trim (gain) per pad | both | 1.3.2 | yes (sim) | Il trim viene conservato dopo il riavvio dal 1.4.4. |
| Pad di suono: registrare direttamente su un pad dal mixer | console | 1.0.0 | yes | Il computer registra, dal mix principale, un canale o il suono del computer stesso, poi lo mette sul pad. Prima Linux. |
| Pad di suono: routing del back-channel, CallMe compreso | both | 1.6.4 | no | |
| Pad di effetti: scegliere un canale microfono (uno per pad dal 1.1.1) | both | 1.1.1 | yes (sim) | Si possono scegliere quattro microfoni e due canali wireless. |
| Pad di effetti: con blocco (latching) o momentaneo | both | 1.0.0 | yes (sim) | |
| Pad di effetti: riverbero (taglio dei bassi, taglio degli acuti, dimensione/tipo) | both | 1.0.0 | partial | Quantità, low cut e high cut si possono impostare. La dimensione si sceglie tra le cinque della console, chiamate da 1 a 5 perché i nomi non sono noti; sta dietro In fase di prova. |
| Pad di effetti: eco (livello, taglio dei bassi, taglio degli acuti, ritardo fino a 1 s, decadimento) | both | 1.0.0 | yes (sim) | |
| Pad di effetti: megafono (intensità) | both | 1.0.0 | yes (sim) | |
| Pad di effetti: robot (tre tipi di voce, livello), camuffamento della voce, cambio di intonazione (grossolano e fine, più o meno 12 semitoni) | both | 1.0.0 (more control 1.0.9) | partial | Robot, camuffamento della voce e pitch shift si possono impostare. I tre tipi di robot si scelgono dietro In fase di prova, chiamati da 1 a 3 perché i nomi non sono noti. Il livello del robot è mostrato e l’editor del pad non lo cambia mai, perché il suo significato è solo ipotizzato; copiare, spostare o scambiare un pad, un nuovo pad di effetti, un’importazione di board e un ripristino ne portano con sé il valore, e un’importazione di board rifiuta un valore fuori dall’intervallo della sua proprietà. |
| Pad del mixer: Censor (beep predefinito o suono registrato personalizzato, con blocco o momentaneo, trim del livello dal 1.6.9) | both | 1.0.0 | partial | Livello e modalità del beep si possono impostare; il suono personale si sceglie sulla console. |
| Pad del mixer: Trash Talk (interrompe il segnale verso i canali mix-minus USB e Bluetooth) | both | 1.0.0 | yes (sim) | |
| Pad del mixer: Fade In/Out (tempi di dissolvenza, opzione Exclude Host) | both | 1.0.0 | yes (sim) | |
| Pad del mixer: Back Channel (scelta delle sorgenti partecipanti) | both | 1.0.0 | yes (sim) | Le sorgenti che ti sentono mentre il pad è tenuto premuto si possono spuntare. |
| Pad del mixer: Ducking | both | 1.0.0 | yes (sim) | |
| Pad trigger: messaggio MIDI (CC o Note, numero, canale, valore, on / off / entrambi) | both | 1.0.0 | yes (sim) | La mappatura MIDI parte dal canale 1 dal 1.0.8. |
| Pad trigger: riprodurre un suono sul computer | none | - | partial | L’editor di un pad trigger ha “Su questo computer”: un suono della libreria, l’uscita (quella abituale o un canale della console, Linux), il volume (Linux e macOS), toggle, one shot o hold, e fermare tutto. Non è una funzione ufficiale. Mai ascoltato su una console reale. |
| Pad trigger: scorciatoia da tastiera | none | - | partial | La scorciatoia si registra premendola. Viene premuta tramite il portale RemoteDesktop del desktop (GNOME, KDE), che chiede una volta sola, oppure dal sistema stesso su Windows, macOS (permesso di accessibilità) e desktop X11 senza portale; Wayland senza portale non può premerla, e la pagina lo dice. Scritto, non ancora provato su Windows e macOS. Non è una funzione ufficiale. |
| Pad trigger: eseguire un comando o un’azione di OpenStentor | none | - | yes (sim) | Impostato dal pad; l’associazione è quella di Impostazioni, Associazioni MIDI. Funziona solo finché OpenStentor è in esecuzione. |
| Pad Quick Dial (CallMe, con indicazione dello stato della chiamata dal 1.7.0) | both | 1.6.5 | partial | La voce della rubrica e lo slot di chiamata si possono impostare. |
| Pad Video (Input 1-4, Scene A-E, Media A-E, Overlay A-E, Auto, Cut, FTB) in modalità Sync | console | 1.7.3 | yes (sim) | L’azione e il suo ingresso o la sua lettera si possono scegliere. |
| Avanzamento della riproduzione del pad mostrato sullo schermo | console | - | yes (sim) | Una barra corre ai piedi del pad mentre il suo suono è in riproduzione, sulla pagina Pad e sulla pagina Console, da `padProgress`. Non viene scritto nulla. Non si sa se una console reale invii questo valore durante la riproduzione di un suono: il registro dei test (E07-116) lo verifica. |
| Copiare, spostare, importare ed esportare un intero banco | none | - | yes (sim) | L’importazione resta disattivata finché non la attivi in Settings. |

## 6. Registrazione e memoria

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Registrare su microSD (SDHC/SDXC) e su un’unità USB-C, contemporaneamente | console | 1.0.0 | partial | Volumi, spazio libero e destinazione vengono letti. |
| Stato della scheda ed espulsione sicura della scheda SD | app | - | partial | Una riga di stato (spazio libero, file system, errori che il computer può leggere senza scrivere) e «Espelli la scheda» quando la console la presta. Scritto, non provato su una vera console. |
| Formattare / cancellare una scheda o un’unità | console, app | 1.0.0 | no | Escluso di proposito finché ogni scrittura non è compresa. |
| Avviare, fermare, mettere in pausa con il pulsante REC; due modalità del pulsante (pausa con pressione breve, oppure stop con pressione breve) | console | 1.0.0 | yes (sim) | Avvio, pausa, ripresa e arresto dalle pagine Console e Recordings. |
| Durata minima della registrazione 3 s | console | - | n/a | |
| Inserire un marcatore durante la registrazione (tocco sul timer; anche la pausa ne inserisce uno dal 1.0.2, nelle registrazioni fatte in pausa dal 1.6.3) | console | 1.0.2 | yes (sim) | Si possono inserire dei marcatori durante la registrazione. |
| Multitraccia su microSD / USB: disattivato, pre-fader o post-fader | both | 1.0.0 | yes (sim) | |
| Escludere l’elaborazione nei file multitraccia | console | 1.0.0 | yes (sim) | Il file del mix principale resta elaborato. |
| Il contenuto multitraccia segue la disposizione dei canali del mixer (CallMe e wireless compresi) | console | 1.7.3 | no | I canali CallMe non sono nel multitraccia USB. |
| Elenco delle registrazioni e riproduzione sul dispositivo, salti di 15 s e 30 s, salti tra marcatori | console | 1.0.0 | partial | Sulla console: l’elenco, la riproduzione e lo stop. Sulle copie: riproduzione da qualsiasi punto, salti di 15 e 30 secondi, da 1x a 2x, marker. |
| Taglio e dissolvenze non distruttivi sul dispositivo | console | 1.0.0 | partial | Si fa sulle copie sul computer, che non vengono mai modificate: i tagli sono applicati all’esportazione. |
| Eliminare registrazioni (sulla console o dall’app) | both | 1.0.0 | yes | Una copia sul computer va nel cestino. L’eliminazione sulla console chiede prima conferma, nominando le registrazioni e dicendo che non si può annullare (confermato su una console, 18 dic. 2026). |
| Scaricare le registrazioni dalla scheda SD | app | 1.0.0 | yes (sim) | Ogni file viene controllato dopo la copia. |
| Esportazione con preset per piattaforma o formato, frequenza di campionamento, bitrate e loudness personalizzati; taglio; esportazione in blocco | app | - | partial | WAV, FLAC, MP3, AAC o Opus, al volume richiesto da podcast o siti di video, con tagli, copertina e capitoli; in modalità avanzata la frequenza di campionamento può essere 44,1 o 48 kHz (come registrato per impostazione predefinita; Opus è sempre a 48 kHz e MP3 mai oltre 48 kHz). |
| Multitraccia USB verso una DAW: 16 canali | both | 1.0.0 | partial | Su Linux PipeWire mostra il dispositivo come un solo ingresso di 20 canali (16 nella disposizione più vecchia) con porte chiamate `AUX0` e così via; in una DAW si legge allora «Line 3». OpenStentor può offrire ogni canale come un microfono a sé, con il suo nome (vedi la modalità estesa più sopra). Scritto, non ancora provato. |
| Il pulsante REC invia MIDI CC 17 (canale 1) per avviare una DAW | console | 1.0.0 | no | |
| Caricare le registrazioni su RØDECaster Studio | both | 1.8.0 beta | out of scope | Servizio cloud di RØDE; fuori ambito. |

## 7. Show (istantanee della configurazione)

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Esportare l’intera configurazione come show su microSD o unità USB | console | 1.0.0 | yes | OpenStentor invece salva sul computer, rimuovendo le credenziali. |
| Importare uno show | console | 1.0.0 | partial | OpenStentor ripristina gli show che ha salvato lui stesso; il ripristino resta disattivato finché non lo attivi. |
| Nuovo show con la procedura guidata; mantiene mute e solo (1.0.2) | console | 1.0.0 | n/a | Si fa sulla console: OpenStentor non crea, non cancella e non azzera mai uno show lì. La guida iniziale lo dice e offre di salvare la console com’è ora. |
| Procedura guidata di configurazione (lingua, ora, firmware, cuffie, disposizione del mixer) | console | 1.0.0 | partial | Una guida iniziale di OpenStentor, in sei passi che si possono saltare: lingua e tema dell’applicazione, la console con modello e firmware, i microfoni con i 48 V e l’assistente del guadagno, i modelli di cuffie, la disposizione dei fader, poi ciò che è stato impostato e la proposta di salvare uno show. Si apre da sola una volta, al primo avvio con una console che questo computer non ha mai visto, e da Impostazioni e da Informazioni. Scrive solo attraverso i controlli delle altre pagine, con le loro domande e il loro Annulla. La lingua e l’ora della console non le imposta. Non ancora vista su una console vera. |
| Compatibilità con gli show esportati da firmware più vecchi | console | 1.0.7, 1.6.4 | n/a | Va gestita quando si ripristinano vecchi show. |
| Confrontare, rinominare, duplicare gli show | none | - | yes (sim) | Si fa sugli show salvati su questo computer. |

## 8. Soundboard e trasferimento di file

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Modalità trasferimento (la console espone la memoria; audio in pausa) | app | 1.0.1 | yes | La console esce sempre dalla modalità trasferimento dopo l’uso. |
| Trascinare i file di suono sui pad | app | 1.0.0 | yes (sim) | Finestra di scelta del file (zenity o kdialog) o campo del percorso. |
| Si accettano solo WAV e MP3; i file danneggiati vengono rimossi | both | 1.0.1 | yes (sim) | OpenStentor converte nel formato WAV nativo della console. |
| 4 GB di memoria interna per i suoni dei pad | both | 1.0.0 | partial | Lo spazio viene controllato prima dell’invio; i file inutilizzati si possono elencare ed eliminare. |
| Soundboard sul PC attivata dai pad | none | - | yes (sim) | La pagina Pad ha un secondo lato, «Su questo computer»: riquadri in pagine a cui dai un nome, ciascuno con un nome, un colore, un suono della libreria, un volume e Alterna, Una volta o Tieni. Un riquadro suona da un clic, da un pad trigger MIDI della console, da una scorciatoia da tastiera globale, dalla riga di comando (`openstentor sound play NAME`) o dall’API locale. I suoni suonano sul computer, attraverso l’uscita abituale o un canale della console, e sulla console non si scrive nulla. Un riquadro può essere copiato su un pad, e un pad il cui suono è nella libreria può diventare un riquadro. |

## 9. Bluetooth, rete e chiamate

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Associazione Bluetooth (Settings, System, Bluetooth) con voce a banda larga; un dispositivo alla volta | console | 1.0.0 | partial | Stato letto: connesso o no, quanti dispositivi sono abbinati, visibile o no, con ciò che si deve fare quando nulla è connesso. L’indirizzo del telefono non viene mai mostrato e l’abbinamento si fa sulla console. |
| Supporto del dispositivo di uscita cuffia Bluetooth, mute automatico, gestione del rumore ambientale | console | 1.0.2 / 1.0.4 / 1.0.6 | no | |
| Wi-Fi (2,4 e 5 GHz) ed Ethernet, con connessioni simultanee | console | 1.6.3 | partial | Impostazioni, Rete e Bluetooth, dice che cosa è connesso (Ethernet, Wi-Fi), con ciò che si deve fare quando nulla lo è, e una password Wi-Fi rifiutata viene nominata. Nomi e indirizzi restano nascosti finché non li chiedi; le password non vengono mai lette, mostrate né scritte in un registro. L’intensità del segnale non è inviata dalla console. WEP supportato dal 1.0.4; reti WPA3 non elencate (1.6.6). |
| Data e ora, sincronizzazione NTP, fuso orario, visualizzazione nella schermata iniziale | console | 1.0.7 | partial | Fuso orario, ora legale, formato dell’ora e orologio della schermata iniziale sono mostrati. La data, l’ora e l’impostazione NTP non sono nello stato della console, quindi l’applicazione lo dice invece di mostrare un valore. Il formato dell’ora e l’orologio della schermata iniziale si scrivono solo dietro Impostazioni, In fase di prova. Il fuso orario viene letto, mai scritto: è nominata una sola zona e una scrittura non sposta l’orologio. |
| Lingua (10 lingue dell’interfaccia) | both | 1.0.0 | yes (sim) | Imposta la lingua dello schermo della console. |
| RØDE CallMe: chiamate da RØDECaster a RØDECaster tramite codice | console | 1.6.3 (final 1.6.5) | partial | Non riprodotto: richiede la registrazione del dispositivo sul portale di RØDE. L’alternativa è la scheda Ospiti della pagina Trasmissione, che manda qualsiasi app di chiamata (Discord, Zoom, Jitsi, un telefono in Bluetooth) sul canale Chat e le fa ascoltare USB 1 chat, un mix-minus. Scritto, non ancora provato. Vedi [guests.md](guests.md). |
| Ospiti CallMe da browser web (URL e codice QR) | console | 1.6.3 | partial | L’alternativa è «Invita un ospite»: una stanza VDO.Ninja con un nome casuale, un link da copiare per l’ospite e il link dell’host aperto nel browser, poi il browser dell’host mandato su Chat e USB 1 chat. Anche `openstentor guest invite`. Niente codice QR. Scritto, non ancora provato. Vedi [guests.md](guests.md). |
| Interruttore per ospitare CallMe, accettare o rifiutare, coda fino a due chiamanti | console | 1.6.3 | partial | L’interruttore dell’hosting e lo stato di ogni slot di chiamata (libero, in connessione, in chiamata, chiamata in chiusura) sono mostrati in parole semplici, mai modificati. L’altro capo di una chiamata non viene mai letto. |
| Slot Quick Dial di CallMe, conferma dell’eliminazione (1.6.8) | console | 1.6.3 | no | |
| CallMe Pro: SIP (UDP, TCP, TLS, risposta automatica), codec (Opus, G.722, G.711, PCM), jitter buffer, fino a tre canali | console | 1.6.3 | partial | Si mostra se un account è compilato e se la console è registrata; il nome dell’account resta nascosto finché non lo chiedi e le password non vengono mai lette. Non modificato. I pagamenti sono fuori ambito. |
| CallMe: uscita in streaming Icecast («CALLME ICECAST») | console | 1.7.4 beta | partial | Scritto, non ancora provato. OpenStentor trasmette da sé il mix principale della console a server Icecast, SHOUTcast e AzuraCast, da questo computer, invece di passare dal cloud di RØDE: vedi [streaming.md](streaming.md). |
| Crittografia end-to-end dell’audio di CallMe | console | 1.6.3 | n/a | |
| Uso di Tailscale o di un’altra rete privata | none | - | n/a | Non è una funzione ufficiale. |

## 10. MIDI

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Dispositivo MIDI USB («RØDECaster Pro MIDI» su USB 1), attivazione nelle impostazioni di sistema | both | 1.0.0 | yes (sim) | |
| Messaggi predefiniti dei pad: CC sul canale 1, numerati per posizione | console | 1.0.0 | partial | I pad trigger sono modificabili. |
| Messaggi di controllo ricevuti dalla console: REC (CC 17), banco di pad (CC 0), pulsante del canale (CC 20), listen (CC 24), mute (CC 27), pad (CC 35), colore del pad (CC 37) | console | - | no | Dagli articoli del centro assistenza di RØDE; verificare prima di farci affidamento. |
| Correzioni per i messaggi duplicati e per Note On/Off | console | 1.0.6, 1.0.8 | n/a | |
| Modelli di mappatura MIDI per DAW e Stream Deck | none | - | no | RØDE pubblica solo articoli pratici. |

## 11. RØDECaster Sync e Video

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Modalità Sync: un solo cavo USB-C verso un RØDECaster Video CORE; mixer a nove canali condiviso | console | 1.7.3 | partial | Lo stato di Sync e i canali video vengono mostrati; Sync si attiva sulla console. |
| Compatibilità estesa con RØDECaster Video e Video S (richiede il loro firmware 1.4) | console | 1.7.6 | no | |
| Correzione del mute automatico con wireless e Sync | console | 1.7.7 | n/a | |
| Pad Video (vedi la sezione 5), REC avvia la registrazione video | console | 1.7.3 | partial | I pad video si possono impostare, vedi la sezione 5. |
| Scene Builder, ISO, voci switch-to e audio della scena | app | app 2.0.65 | out of scope | Fuori ambito: prodotto video. |
| Controllare due RØDECaster da un’unica app | app | 1.3.4 | yes (sim) | Si possono collegare più console contemporaneamente. |

## 12. Streamer X

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Fader del mix per lo streaming e del mix del monitor per canale | app | - | partial | I preset del mix dello stream vengono mostrati e si possono scegliere. |
| Profili: Streaming, Presentation, Video Call, Gaming, Custom (salvati nell’app) | app | app 2.0.62 | partial | Il preset del mix dello stream si può scegliere. I tuoi profili di un mix sono conservati su questo computer: ciò che riproduce un’uscita viene salvato con un nome e richiamato su qualsiasi uscita, dopo una domanda che dice che cosa cambierebbe; i profili di fabbrica non sono riprodotti. |
| Elaborazione APHEX per canale, alimentazione phantom, modalità strumento, associazione wireless | app | - | partial | L’elaborazione, l’alimentazione phantom e le modalità di ingresso si impostano dalla pagina Canali (vedi le sezioni 1 e 2). L’associazione di un trasmettitore wireless si fa sulla console (vedi la sezione 1). |
| Modalità Presentation per i pad | app | - | partial | Scritto, non ancora provato: il tasto «Presentazione» della pagina Pad (o Ctrl+Maiusc+P) mostra da soli i pad del banco, grandi quanto la finestra permette, per uno schermo tattile o un secondo schermo; Esc o «Esci» torna indietro, con un tasto a schermo intero. |
| Firmware dello Streamer X | app | - | out of scope | Usa la RØDECaster App ufficiale. |

## 13. Schermata cuffie e monitoraggio (solo console)

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Icona dello show nella schermata iniziale, accesso alle registrazioni, icona della memoria | console | 1.0.0 | n/a | |
| Anello LED che segue il volume delle cuffie sul Duo | console | 1.3.3 | n/a | |
| Livelli delle cuffie del RØDECaster Duo registrati all’avvio | console | 1.5.0 | n/a | |
| Anteprima dei pad di suono dal banco 2 in poi (Duo) | console | 1.5.0 | n/a | |

## 14. Impostazioni di sistema

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Luminosità dello schermo | both | 1.4.4 persistent | yes (sim) | |
| Luminosità dei LED dei pulsanti | both | - | yes (sim) | |
| Timer di attenuazione | console | - | yes (sim) | Si sceglie da un elenco fisso di durate. |
| Tema | console | - | partial | Il numero del tema è mostrato in modalità avanzata. Non si sa che aspetto abbia ogni numero, quindi non viene modificato. |
| Stile degli indicatori (Default o Broadcast) | both | 1.0.0 | yes (sim) | |
| Comportamento del pulsante REC | console | 1.0.0 | yes (sim) | |
| Informazioni sul dispositivo (numero di serie, firmware, memoria) | both | 1.0.0 | partial | Firmware, memoria e dettagli della build vengono mostrati; il numero di serie è nascosto. |
| Ripristino di fabbrica («Erase and Reset Device») | both | 1.0.0 | out of scope | La versione dell’app reinstalla il firmware (serve anche per uscire dalla beta). Fuori ambito per OpenStentor: scrive molto ed è distruttivo. |
| Alimentazione: USB-C PD da 30 W (15 V, 2 A); avviso di bassa potenza | console | 1.0.0 | n/a | |
| Spegnimento con doppia pressione del pulsante di accensione | console | 1.0.6 | n/a | |
| Frequenza di campionamento audio, buffer, latenza, numero di canali USB | none | - | yes (sim) | Diagnostica di sola lettura. |
| Nome della console | both | - | partial | La console invia solo il suo modello (“RODECaster Pro II”), non un nome dato da una persona: Impostazioni lo mostra quindi come modello. |

## 15. Firmware

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Aggiornamento del firmware dalla console (Wi-Fi o Ethernet) | console | 1.0.0 | out of scope | Usa la console o la RØDECaster App ufficiale. |
| Aggiornamento del firmware tramite l’applicazione per computer via USB | app | 1.0.0 | out of scope | OpenStentor rimanda allo strumento ufficiale. |
| Canale beta (toccare circa dodici volte il riquadro informativo in Device Information) | console | - | out of scope | |
| Tornare alla versione stabile con il ripristino di fabbrica nell’app | app | - | out of scope | |
| Confronto della versione installata con l’ultima versione, con un link | none | - | partial | OpenStentor mostra lo stato del firmware e apre l’indirizzo dell’aggiornamento. |
| Gli aggiornamenti facoltativi del firmware si possono disattivare (RØDE Central) | app | app 2.0.110 | out of scope | |

## 16. Scorciatoie e automazione

| Funzione | Dove, ufficialmente | Da FW | OpenStentor oggi | Note |
|---|---|---|---|---|
| Controllo di Stream Deck tramite MIDI | none (help article) | - | partial | Uno Stream Deck può eseguire i comandi di OpenStentor; non passa da MIDI. |
| Plugin Stream Deck per la console (il plugin di RØDE) | app | - | partial | Il modulo Bitfocus Companion di OpenStentor comanda i mute, i fader virtuali, i pad, i banchi e il registratore con un riscontro in tempo reale e barre di livello. Non è coperto tutto ciò che l’API non espone (OBS, streaming, show). Il plugin di RØDE non è stato esaminato e nulla è stato provato su una vera console. |
| Scorciatoie da tastiera e script attivati dai pad | none | - | partial | I pad avviano comandi, suoni e scorciatoie tramite associazioni MIDI, impostate dalla pagina Pad o da Impostazioni. Le scorciatoie globali funzionano dove il desktop le offre (GNOME 48 e successivi, KDE). |
| Riga di comando: `save-show`, `info` | none | - | yes (sim) | Non è una funzione ufficiale. |
| Area di notifica, avvio all’accesso, notifiche di disconnessione | none | - | yes (sim) | Ogni notifica ha il suo interruttore. GNOME non mostra alcuna icona nell’area di notifica senza la sua estensione. |
| OBS Studio: scene cambiate da un banco di pad, modalità studio con un pad Take, taglio o dissolvenza, e un tally sui pad | none | - | partial | Dalla 0.7.0, tramite il server WebSocket integrato in OBS 28 e successivi, quindi in OBS non si installa nulla. Trasmissione, OBS: ogni pad di un banco riceve una scena, un pad Take manda l’anteprima in onda, la transizione è un taglio o una dissolvenza, e il pad della scena in onda si accende nella pagina e, se lo chiedi, sulla console. Scritto; non ancora provato con OBS e una console vera. |
| OBS Studio: mostrare o nascondere una sorgente, silenziare un ingresso, replay buffer, screenshot, camera virtuale, registrazione e diretta da un pad; un fader virtuale che regola il volume di un ingresso | none | - | partial | Ognuna è un’azione del pad sotto «Comanda OBS» nell’editor di un pad. In modalità avanzata un fader virtuale può essere collegato a un ingresso di OBS, e un fader fisico non viene mai mosso. Scritto; non ancora provato con OBS e una console vera. |
| Controllo remoto da telefono o tablet: fader, mute, pad, registratore | none | - | partial | Una pagina servita da OpenStentor sulla stessa rete, per Android e iOS senza installare nulla. È disattivata finché non la attivi, un codice di 6 cifre associa ogni dispositivo e il traffico è HTTP semplice, quindi usa una rete di cui ti fidi. Impostazioni, Controllo remoto elenca i dispositivi associati e li dimentica. Scritto; non ancora provato con una console vera. |
| Annulla e ripeti per le impostazioni della console cambiate da OpenStentor | none | - | partial | Le Impostazioni hanno i tasti Annulla e Ripeti accanto al campo di ricerca, con Ctrl+Z, Ctrl+Maiusc+Z e Ctrl+Y. Il trascinamento di un cursore è un solo passo. La cronologia finisce con la console, e le impostazioni di OpenStentor stesso non ne fanno parte. Scritto; non ancora provato con una console vera. |
| Condividere il mix sulla rete locale: un flusso HTTP (browser, VLC, OBS), un flusso RTP a bassa latenza annunciato via SAP, l’interfono VBAN nei due sensi | none | - | partial | Non negli strumenti ufficiali. Disattivato finché non lo attivi, solo rete locale, niente viene scritto sulla console. Trasmissione, Rete locale. Scritto senza console e senza compilare: vedi [local-network.md](local-network.md) per ciò che non è verificato. |
| Uscite audio in rete: un server RTSP (VLC, ffplay, Media Source di OBS; UDP e TCP, password ed elenco di indirizzi) e l’audio NDI tramite GStreamer quando il suo plugin NDI e il runtime NDI sono installati | none | - | partial | Non negli strumenti ufficiali. Avanzato, disattivato per impostazione predefinita. La libreria di NDI non viene mai inclusa, e NDI® è un marchio registrato di Vizrt NDI AB. Scritto senza console e senza compilatore: vedi [local-network.md](local-network.md). |
| Mix fatti su questo computer dai canali della console, per mandare a ogni uscita ciò che le serve e lasciare fuori dei canali | none | - | partial | Niente viene scritto nella console: i mix esistono solo su questo computer. Ogni canale ha un interruttore e un livello, e in modalità avanzata un mute e un pan; il mix è mono o stereo, con un limitatore a -1 dBFS. Le uscite di rete, l’interfono e lo streaming radio possono inviarlo, e su Linux può essere offerto agli altri programmi. Scritto senza console e senza compilatore: vedi [local-network.md](local-network.md). |
| Canali virtuali: un microfono fatto di più canali della console, con taglio basso, riduzione del rumore e altri effetti, per Discord, OBS o una chiamata | none | - | partial | Una scheda della pagina Computer, tra Riproduzione e Microfoni; è anche un mix di Trasmissione, Mix, quindi la radio e le uscite di rete possono inviarlo. Otto effetti in un ordine a tua scelta e una riduzione del rumore (RNNoise) uguale su ogni sistema, che aggiunge 20 ms. Su Linux è un microfono a sé; su Windows e macOS viene riprodotto in un cavo virtuale che installi tu. Niente viene scritto nella console. Scritto, effetti provati su suoni costruiti, non provato in una chiamata vera, su Windows o su macOS: vedi [virtual-channels.md](virtual-channels.md). |
| macOS e Windows | app | - | partial | Entrambi si installano e si aprono su macchine di prova; nessuno è ancora stato usato con una console. |

## Non riprodotto di proposito

RØDECaster Studio (caricamento nel cloud, accesso con account), la gestione degli abbonamenti e i pagamenti di CallMe, la registrazione
di un account RØDE e la parte video di RØDECaster Video sono fuori ambito: dipendono dai servizi online di RØDE o da un altro prodotto.
