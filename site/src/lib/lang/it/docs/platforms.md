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
| Linux, Mageia 10 | x86-64 e ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | l’rpm di Fedora, provato in un container Mageia 10, senza console |
| Snap | x86-64 e ARM64 | `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | ricetta snapcraft compilata su GitHub, installata ed eseguita sulla macchina, senza console |
| Windows 10 e 11 | x86-64 | `x86_64-pc-windows-msvc` | su Windows Server 2025 |
| Windows 11 | ARM64 | `aarch64-pc-windows-msvc` | compilato in modo incrociato su Windows Server 2025 |
| Windows 10 | x86 a 32 bit | `i686-pc-windows-msvc` | compilato in modo incrociato su Windows Server 2025 |
| macOS 12 e successivi | Apple silicon e Intel | entrambi in un’unica applicazione | su macOS 15 |
| FreeBSD, NetBSD | x86-64 | `x86_64-unknown-freebsd`, `x86_64-unknown-netbsd` | controllato solo dal compilatore, nessun pacchetto |
| Linux | POWER, IBM Z (big-endian) | `powerpc64le-`, `s390x-unknown-linux-gnu` | controllato solo dal compilatore, nessun pacchetto |

Nessun codice dipende da SSE, NEON o dall’ordine dei byte in memoria. I processori a 32 bit richiedono istruzioni
atomiche a 64 bit, che hanno ARMv7 e ogni x86 dal Pentium in poi; ARMv6 (Raspberry Pi 1 e Zero) non è
supportato.

## Cosa funziona dove

«Scritto» significa che il codice esiste e compila, ma non è mai stato provato con una console.

| | Linux | Windows | macOS | BSD |
|-|-------|---------|-------|-----|
| Console: fader, pad, impostazioni, show | funziona | scritto | scritto | nessun accesso alla console; la demo funziona |
| Collegamento e scollegamento | segnalati dal sistema | cercati ogni secondo | cercati ogni secondo | no |
| Protezione dai blocchi | guardiano o kernel, controllati prima dell’apertura | vedi [sotto](#freeze-protection) | vedi sotto | non applicabile |
| Più console | sì | sì, memoria rifiutata finché ne sono collegate due | come Windows | no |
| Memoria dei pad e scheda SD | udisks | scritto | scritto | no |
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

## Memoria della console

La console mette a disposizione la memoria dei pad e la scheda SD come dischi USB. OpenStentor li riconosce dalla loro
identità e dalle loro cartelle, e non tocca mai un altro disco.

- Linux: `lsblk` e `udisksctl`.
- Windows: il disco viene trovato tramite WMI. Poi viene bloccato e smontato con i
  controlli di volume documentati, che falliscono se un programma ha ancora un file aperto. OpenStentor non usa «Espelli»: la
  memoria fa parte dello stesso dispositivo USB dell’interfaccia di controllo e della scheda audio, e Windows
  li spegnerebbe tutti. Il passaggio avviene tramite Windows PowerShell; un computer il cui criterio vieta
  `Add-Type` (modalità linguaggio vincolata, Windows in modalità S) non può usare i trasferimenti.
- macOS: `diskutil`, e `system_profiler` per l’identità USB di ogni disco. Quando non dice nulla, la scheda SD
  viene riconosciuta solo dal nome e dalla cartella.

La console non riprende mai la sua memoria finché questo computer la usa ancora: OpenStentor la smonta prima,
anche quando l’ha montata un’esecuzione precedente o il sistema, e chiede quando non ci riesce. macOS monta la scheda SD in
scrittura; OpenStentor la rimonta in sola lettura prima di leggerla. Windows non può: lì la scheda resta
scrivibile per gli altri programmi durante una copia, e OpenStentor la legge soltanto.

Con due console collegate, Windows e macOS rifiutano qualsiasi accesso alla memoria finché non è stato provato lì: vedi
[architecture/consoles.md](architecture/consoles.md#what-each-system-provides).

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

## Dove si trova il codice

`crates/device/src/platform`, `app/src/platform` e `crates/computer/src/system` contengono un file per
sistema con gli stessi elementi in ciascuno. Un nuovo sistema è un nuovo file lì; il resto del codice non chiede mai
su quale sistema gira. Ciò che manca a un sistema è un errore il cui testo viene mostrato dall’interfaccia.
