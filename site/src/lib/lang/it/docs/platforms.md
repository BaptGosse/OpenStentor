# Sistemi e processori

La stessa applicazione e le stesse pagine ovunque. Ciò che cambia dipende da quello che ogni sistema permette di fare a un
programma, ed è elencato qui.

Il workflow `Builds` compila e impacchetta ogni riga della prima tabella. Compilare non prova nulla
sulla console: finora solo Linux su x86-64 è stato provato con una console vera. Tutto il resto aspetta
le verifiche di [tests/15-platforms.md](tests/15-platforms.md).

## Piattaforme di destinazione

| Sistema | Processore | Target Rust | Come viene compilato |
|--------|-----------|-------------|-----------------|
| Linux, glibc 2.35 | x86-64 | `x86_64-unknown-linux-gnu` | in modo nativo su Ubuntu 22.04 |
| Linux, glibc 2.35 | ARM64 | `aarch64-unknown-linux-gnu` | in modo nativo su Ubuntu 22.04 per ARM |
| Linux, glibc 2.35 | ARMv7, virgola mobile hardware | `armv7-unknown-linux-gnueabihf` | compilato in modo incrociato, avviato con QEMU |
| Linux, glibc 2.35 | RISC-V 64 | `riscv64gc-unknown-linux-gnu` | compilato in modo incrociato, avviato con QEMU |
| Linux, glibc 2.35 | x86 a 32 bit con SSE2 | `i686-unknown-linux-gnu` | compilato in modo incrociato, avviato sulla macchina di compilazione |
| Linux, musl | x86-64 e ARM64 | quello proprio di Alpine | in modo nativo in Alpine 3.24 |
| Linux, openSUSE Leap 16.0 e Tumbleweed | x86-64 e ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm compilato in un container Leap 16.0, provato in container Leap e Tumbleweed, senza console |
| Linux, RHEL 10 e la sua famiglia | x86-64 e ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | rpm compilato in un container AlmaLinux 10, provato in container AlmaLinux, Rocky Linux e CentOS Stream, senza console |
| Linux, Alpine 3.24 (apk) | x86-64 e ARM64 | quello proprio di Alpine | apk fatto dalla versione musl, provato in un container Alpine, senza console |
| NixOS, Nix | x86-64 e ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | compilato da Nix da `flake.nix`, provato su una macchina con Nix e in una macchina virtuale NixOS, senza console |
| Flatpak | x86-64 e ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | compilato nella sandbox Flatpak da `Cargo.lock`, provato in quella sandbox, senza console |
| Linux, Void (xbps) | x86-64 e ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | xbps fatto dagli archivi glibc e musl, provato in container Void, senza console |
| Linux, Slackware -current | x86-64 | `x86_64-unknown-linux-gnu` | SlackBuild che reimpacchetta l’archivio glibc (Slackware -current), solo installato, aggiornato e rimosso in un container |
| Linux, Gentoo | x86-64 e ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | overlay con un ebuild dai sorgenti e uno binario, non provato |
| Snap | x86-64 e ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | ricetta snapcraft compilata su GitHub, installata ed eseguita sulla macchina, senza console |
| Windows 10 e 11 | x86-64 | `x86_64-pc-windows-msvc` | su Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | compilato in modo incrociato su Windows Server 2025 |
| Windows 10 | x86 a 32 bit | `i686-pc-windows-msvc` | compilato in modo incrociato su Windows Server 2025 |
| macOS 12 e successivi | Apple silicon e Intel | entrambi in un’unica applicazione | su macOS 15 |
| FreeBSD 14 e 15 | x86-64 | `x86_64-unknown-freebsd` | in una macchina virtuale di ogni versione, come `.pkg` |
| FreeBSD 14 | ARM64 | `aarch64-unknown-freebsd` | compilato in modo incrociato su Linux, installato in una macchina virtuale ARM64 |
| OpenBSD 8.0, NetBSD 11.1, DragonFly 6.4 | x86-64 | `x86_64-unknown-openbsd`, `-netbsd`, `-dragonfly` | in una macchina virtuale, come archivio; un errore lì non ferma nient’altro |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | controllato solo dal compilatore, nessun pacchetto |

Nessun codice dipende da SSE, NEON o dall’ordine dei byte in memoria. I processori a 32 bit richiedono istruzioni
atomiche a 64 bit, che hanno ARMv7 e ogni x86 dal Pentium in poi; ARMv6 (Raspberry Pi 1 e Zero) non è
supportato.

## Cosa funziona dove

«Scritto» significa che il codice esiste e compila, ma non è mai stato provato con una console.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Console: fader, pad, impostazioni, show | funziona | scritto | scritto | FreeBSD: scritto. Gli altri: nessun accesso alla console, la demo funziona |
| Collegamento e scollegamento | segnalati dal sistema | cercati ogni secondo | cercati ogni secondo | FreeBSD: cercati ogni due secondi. Gli altri: no |
| Protezione dai blocchi | guardiano o kernel, controllati prima dell’apertura | vedi [sotto](#freeze-protection) | vedi sotto | FreeBSD: vedi sotto. Gli altri: nessuna console |
| Più console | sì | sì, memoria rifiutata finché ne sono collegate due | come Windows | FreeBSD: sì, archiviazione rifiutata finché ce ne sono due collegate. Gli altri: no |
| Memoria dei pad e scheda SD | udisks | scritto | scritto | FreeBSD: l’archiviazione dei pad quando è montata, non la scheda. Gli altri: no |
| Indicatori di livello | PipeWire | WASAPI, scritto | Core Audio, scritto | no |
| Registrare l’audio della console sul computer | PipeWire | no | no | no |
| Riprodurre le registrazioni | `pw-play` | l’applicazione stessa | l’applicazione stessa | `pw-play` se installato |
| Anteprime | `pw-play` | l’applicazione stessa | `afplay` | `pw-play` se installato |
| Spostare le applicazioni tra i canali della console | sì | solo dalle impostazioni di Windows | non offerto da macOS | no |
| Sorgenti combinate | sì | no | no | no |
| Binding MIDI | ALSA | WinMM, scritto | Core MIDI, scritto | no |
| Socket di automazione, istanza unica | socket Unix | named pipe | socket Unix | socket Unix |
| WebSocket e OSC | sì | sì | sì | sì |
| Finestra di scelta dei file | zenity o kdialog | Windows | macOS | zenity o kdialog |
| Cestino | freedesktop | Cestino | Cestino | freedesktop |
| Avvio all’accesso | voce del desktop | chiave `Run` del registro | launch agent | voce del desktop |
| Icona nell’area di notifica, per restare aperta senza finestra | sì | no | no | no |
| Notifiche del desktop | il servizio del desktop | un toast creato da PowerShell, senza pulsante | `osascript`, senza pulsante | il servizio del desktop |
| Scorciatoie da tastiera globali | il portale GlobalShortcuts, dove il desktop lo ha | nessuna: la pagina dà il comando da associare | nessuna: la pagina dà il comando da associare | il portale GlobalShortcuts, dove il desktop lo ha |
| Suoni riprodotti da un pad | `pw-play`, sull’uscita abituale o su un canale della console | l’applicazione stessa | `afplay` | `pw-play` se installato |
| Scorciatoie da tastiera premute da un pad | il portale RemoteDesktop, dove il desktop lo ha | nessuna: la pagina lo dice | nessuna: la pagina lo dice | il portale RemoteDesktop, dove il desktop lo ha |
| Conversione dei suoni | ffmpeg | ffmpeg | ffmpeg | ffmpeg |

## Protezione dai blocchi

Quando una sessione è aperta, la console invia i suoi aggiornamenti e aspetta che il computer li prenda. Se
nessuno legge più, i suoi fader e i suoi pulsanti smettono di rispondere finché non viene riavviata.

Su Linux questo è stato osservato. Un piccolo guardiano installato dai pacchetti continua a leggere, oppure lo fa il kernel stesso con
un parametro di avvio; OpenStentor controlla, per ogni console, che uno dei due lo faccia prima di aprirla
([install.md](install.md#freeze-protection)).

Su Windows e macOS:

- noto: l’applicazione ufficiale vi funziona e può essere chiusa, e nessuno dei due sistemi ha un’impostazione come
  quella di Linux;
- non noto: se il sistema continua a leggere un’interfaccia definita dal produttore che nessun programma tiene aperta.
  Né Microsoft né Apple lo documentano, e non è stato provato;
- cosa fa OpenStentor: la prima connessione avvia un lettore che resta finché la console non viene scollegata
  o OpenStentor non viene chiuso. Riconnettere, inviare suoni o cambiare show non lascia mai la console senza
  un lettore. Chiudere OpenStentor sì, come chiudere l’applicazione ufficiale.

La verifica E15-30 risolve la questione. Se la console si blocca dopo la chiusura di OpenStentor, il rimedio è tenere
OpenStentor in esecuzione.

Su FreeBSD `hidraw(4)` legge il canale a interruzione solo finché il suo nodo è aperto, e una seconda apertura è rifiutata (`EBUSY`). Non è stato osservato se la console si blocca quando nessuno la legge più. OpenStentor fa come su Windows e macOS: la prima connessione avvia un lettore che resta finché la console non viene scollegata o OpenStentor non esce, così nessun altro programma può aprire il nodo nel frattempo. La verifica E15-72 chiarisce la questione.

## Memoria della console

La console mette a disposizione la memoria dei pad e la scheda SD come dischi USB. OpenStentor li riconosce dalla loro
identità e dalle loro cartelle, e non tocca mai un altro disco.

- Linux: `lsblk` e `udisksctl`.
- Windows: il disco viene trovato tramite WMI. Poi viene bloccato e smontato con i
  controlli di volume documentati, che falliscono se un programma ha ancora un file aperto. OpenStentor non usa «Espelli»: la
  memoria fa parte dello stesso dispositivo USB dell’interfaccia di controllo e della scheda audio, e Windows
  li spegnerebbe tutti. Il passaggio avviene tramite Windows PowerShell; un computer il cui criterio vieta
  `Add-Type` (modalità linguaggio vincolata, Windows in modalità S) non può usare i trasferimenti.
- FreeBSD: `geom disk list` e `mount -p`; vedi [BSD](#bsd).
- macOS: `diskutil`, e `system_profiler` per l’identità USB di ogni disco. Quando non dice nulla, la scheda SD
  viene riconosciuta solo dal nome e dalla cartella.

La console non riprende mai la sua memoria finché questo computer la usa ancora: OpenStentor la smonta prima,
anche quando l’ha montata un’esecuzione precedente o il sistema, e chiede quando non ci riesce. macOS monta la scheda SD in
scrittura; OpenStentor la rimonta in sola lettura prima di leggerla. Windows non può: lì la scheda resta
scrivibile per gli altri programmi durante una copia, e OpenStentor la legge soltanto.

Con due console collegate, Windows e macOS rifiutano qualsiasi accesso alla memoria finché non è stato provato lì: vedi
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

### Espellere la scheda SD

Quando la scheda è prestata al computer e nessuna copia è in corso, la pagina Registrazioni offre «Espelli la scheda». Si può espellere solo la scheda SD, mai la memoria dei pad. Linux: `udisksctl unmount`, poi `udisksctl power-off`; se il sistema risponde «occupato», OpenStentor nomina i programmi che hanno un file sulla scheda. macOS: `diskutil eject`. Windows: il verbo «Espelli» della Shell, poi un’attesa di dieci secondi. La scheda viene poi restituita alla console, e sulla scheda non si scrive mai.

### Stato della scheda

La riga sopra le registrazioni dice quanto spazio resta e, quando il computer ha la scheda, cosa può leggere senza scrivere: il file system, la dimensione della partizione, il blocco e i flag «non chiuso correttamente» ed «errori» del settore di avvio. Il settore di avvio viene letto solo se il sistema lascia all’utente leggere il disco e nessun programma ha la scheda montata in scrittura; altrimenti la riga si basa su ciò che dice la console. Le dimensioni sono confrontate con una tolleranza del 15 %.

## Indicatori di livello

Su Linux la scheda audio fornisce l’ID del prodotto USB e la disposizione dei canali. Windows e macOS danno solo
un nome, quindi la console viene riconosciuta dalla presenza di `RODECaster`, escluso il dispositivo di chat. Con il
dispositivo multitraccia a 20 canali ogni fader ha il suo indicatore; con il dispositivo stereo ce l’ha solo
il mix principale. Il dispositivo multitraccia di Windows potrebbe richiedere il driver ufficiale; non è stato verificato.

macOS chiede all’utente il permesso prima che un’applicazione possa ascoltare un dispositivo audio.

## Audio delle applicazioni

- Linux: OpenStentor sposta le applicazioni tramite PipeWire.
- Windows: l’utente può dare a ogni applicazione la sua uscita in Impostazioni, Sistema, Audio, Mixer del volume,
  e Windows se la ricorda. Nessuna interfaccia documentata permette a un programma di farlo.
- macOS: un’unica uscita per tutto il computer. Solo le applicazioni con impostazioni audio proprie possono usare
  un altro dispositivo. Per fare di più servirebbe un driver audio virtuale; OpenStentor non ne installa uno.

`openstentor_computer::system::ROUTING` contiene queste spiegazioni, i passaggi e l’indirizzo della pagina
delle impostazioni, che la pagina Computer mostra.

## Canali offerti agli altri programmi

Su Windows e macOS il driver di RØDE offre i canali della console come dispositivi. Su Linux l’interruttore «Offri ogni canale agli altri programmi» (pagina Computer, in fondo a Canali virtuali) crea un microfono virtuale per il mix principale e per ogni fader che porta una sorgente, per esempio «RØDECaster: Alice», con un processo `pw-loopback` ciascuno; serve `pw-loopback`. Scritto, non ancora provato in OBS né in una DAW.

### Canali virtuali

Un [canale virtuale](https://github.com/BaptGosse/OpenStentor/blob/main/docs/virtual-channels.md) offerto è una sorgente a sé, indipendente dall’interruttore qui sopra. Windows e macOS lasciano aggiungere un microfono solo a un driver, e OpenStentor non ne installa: ogni due secondi cerca un cavo virtuale (CABLE Input, BlackHole, Loopback Audio, Soundflower) e vi riproduce ogni canale offerto; l’altro programma sceglie l’altro lato del cavo. Il cavo deve funzionare a 48 kHz. Scritto senza un computer Windows o macOS, mai provato.

## Disegno della finestra

La scheda grafica disegna la finestra tramite OpenGL (basta ES 2.0). Quando non ci riesce, OpenStentor riparte
da solo con il renderer software. Sceglilo direttamente con una vecchia scheda grafica, in una macchina
virtuale, con un desktop remoto, o dove OpenGL stesso è emulato, il che è più lento del renderer
software:

```
openstentor --renderer software
```

`--renderer gpu` vieta il ripiego. La variabile `SLINT_BACKEND` (`winit-software`,
`winit-femtovg`) fa lo stesso e disattiva il ripiego automatico.

## BSD

Ogni file BSD è stato provato in una macchina virtuale, senza console: installato, avviato con `--version`, tutte le pagine disegnate con la console simulata e senza scheda grafica, aggiornato e rimosso (`.github/workflows/bsd.yml`). Nessun BSD ha visto una console vera.

### FreeBSD

La console passa da `hidraw(4)`, letto in `sys/dev/hid/hidraw.c` di FreeBSD 15.

- Il modulo `hidraw` deve essere caricato (`kldload hidraw`). Il kernel dalla 14.2 in poi contiene la parte USB dello stack HID (`usbhid`); le precedenti non sono state guardate.
- `/dev/hidrawN` si apre una sola volta (una seconda apertura dà `EBUSY`) e appartiene a root, gruppo `operator`, modo 0600. Il pacchetto crea il gruppo `openstentor`, e una regola `devd` gli dà i nodi del produttore `19f7`. Uno script fa lo stesso per i nodi già presenti all’avvio della macchina ([install.md](install.md#freebsd)).
- I report si leggono e si scrivono come su Linux: una `read(2)` per ogni report, e il primo byte di una scrittura è il numero del report. Le scritture verso la console sono quelle di Linux, dallo stesso codice, nello stesso ordine e allo stesso ritmo.
- FreeBSD rifiuta una scrittura prima di inviarla quando ha più byte di quanti ne contenga il report di uscita (`ENOBUFS`) o quando l’interfaccia non ha un canale a interruzione in uscita (`ENODEV`); non ripiega su un trasferimento di controllo come fa Linux. Allora nulla arriva alla console, e OpenStentor lo dice.
- Le console vengono dall’albero dei dispositivi (`sysctl dev.hidraw dev.hidbus dev.usbhid`): identificativo USB, numero di serie, versione e porta. Il descrittore di report non viene letto, cosa che richiede una `ioctl`: sono riconosciuti solo gli identificativi USB della tabella, e un dispositivo USB che mostra più interfacce HID è rifiutato invece di essere indovinato. I nodi di `/dev` sono guardati ogni due secondi. Lo scollegamento termina le letture con `EIO`; OpenStentor si ricollega quando la console torna.
- Archiviazione dei pad: usata quando è montata, da te (`mount -t msdosfs`) o dal tuo desktop. OpenStentor non monta mai un disco, non ne formatta mai uno, e smonta solo il volume che gli è stato dato (`umount`, che richiede il permesso). Il disco è riconosciuto dalla sua descrizione in `geom disk list` e dalla sua cartella, mai dal suo identificativo USB: l’archiviazione è rifiutata finché due console sono collegate. La scheda SD è exFAT, che FreeBSD legge solo con un port, e non dà etichetta: non è proposta.
- Suono: l’anteprima e i suoni dei pad passano da `pw-play` quando PipeWire è installato. Misuratori di livello, registrazione del suono della console e spostamento delle applicazioni tra i canali richiedono ciò che PipeWire dice solo con ALSA, su Linux: le pagine dicono che non è disponibile su questo sistema. Il plugin OSS di PipeWire non è stato provato.
- Cartelle, cestino, notifiche e portali seguono le convenzioni freedesktop, tramite D-Bus dove il desktop lo offre.

### OpenBSD, NetBSD e DragonFly

Compilano, e la finestra si apre con la console simulata (`openstentor --demo`). La console vera e propria non è proposta; l’applicazione dice «Questo sistema non riesce ancora a raggiungere la console.» Non è stata iniziata, perché un’ipotesi sbagliata scrive su una console vera:

- OpenBSD e NetBSD (`sys/dev/usb/uhid.c`, `sys/dev/hid/uhid.c`) collegano un nodo `uhid` per ogni numero di report di un’interfaccia. La console ne usa quattro (da 1 a 4): un trasporto aprirebbe quattro nodi e scriverebbe senza il numero del report, che il nodo aggiunge da sé. Niente di questo è stato provato, e senza `ioctl` nulla dice quale nodo sia quale console.
- DragonFly conserva il vecchio `uhid(4)` di FreeBSD, che qui non è stato letto.

## Dove si trova il codice

`crates/device/src/platform`, `app/src/platform` e `crates/computer/src/system` contengono un file per
sistema con gli stessi elementi in ciascuno. Un nuovo sistema è un nuovo file lì; il resto del codice non chiede mai
su quale sistema gira. Ciò che manca a un sistema è un errore il cui testo viene mostrato dall’interfaccia.
