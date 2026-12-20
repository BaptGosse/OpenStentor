# Funktionsvergleich mit den offiziellen RØDECaster-Werkzeugen

Diese Seite listet auf, was der RØDECaster Pro II (und sein kleineres Geschwister, der RØDECaster Duo) über seinen eigenen
Touchscreen und über die Desktop-Software von RØDE kann, und wie viel davon OpenStentor heute abdeckt. Sie beruht auf
den öffentlichen Benutzerhandbüchern, Hilfeartikeln und Firmware-Release-Notes von RØDE (Quellen und Zahlenwerte in
[reference-values.md](reference-values.md)). Sie gibt den Text von RØDE nicht wieder.

So liest du die Spalten:

- **Wo offiziell**: `console` (nur Touchscreen und Tasten), `app` (nur die offizielle Desktop-Anwendung), `both`.
- **Seit FW**: die erste Firmware, die die Funktion bietet, soweit RØDE es dokumentiert; `1.0.0` heißt „seit dem Start“;
  ein Strich heißt, dass die Quellen es nicht sagen.
- **OpenStentor heute**: `yes`, `yes (sim)`, `partial`, `no`, `out of scope` oder `n/a`, beurteilt anhand des Codes und des Testbuchs.
  `yes` heißt: an einer echten Konsole gesehen, wie es funktioniert. `yes (sim)` heißt: geschrieben
  und mit der eingebauten simulierten Konsole nutzbar, aber noch nicht an einer echten bestätigt. Die Tests sind geschrieben, wurden aber noch nicht
  ausgeführt, `(sim)` heißt also nicht getestet. Bei `partial` steht in den Hinweisen, was fehlt. Betrachte diese Spalte als Momentaufnahme: Der Code ändert sich schnell.
- Was von Natur aus nur das offizielle Werkzeug kann, ist mit **out of scope** (so steht es in der Spalte) und einem Verweis auf das offizielle Werkzeug markiert.

Zur Benennung: RØDE nennt seine Desktop-Anwendung inzwischen „RØDECaster App“ (eingeführt mit App 2.0.94, Mai 2025). Ältere Handbücher
und einige Seiten sagen noch „RØDE Central“, heute der Name der separaten Multiprodukt-App von RØDE.

## 1. Eingänge und Mikrofone

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Vier XLR/TRS-Kombieingänge (Mikrofon, Line, Instrument) | both | 1.0.0 | yes (sim) | Eingangsliste und Zustand pro Eingang werden gelesen; was geschrieben werden kann, steht in den Zeilen unten. |
| Mikrofon-Gain in dB (Schritte + und -) | both | 1.0.0 | yes (sim) | Der Vorverstärkerbereich reicht von 0 bis 76 dB. |
| Phantomspeisung (48 V) ein/aus | both | 1.0.0 | yes (sim) | |
| Mikrofontyp („Mic Locker“: Pegel und Klangcharakter pro Mikrofon) | both | 1.0.0 | yes (sim) | Die elf Typen, die die Konsole anbietet, lassen sich auswählen. |
| Eingangsmodi Universal dynamisch / Kondensator, Line-In, Instrument | both | 1.0.0 | yes (sim) | Gain und Bearbeitungszustand werden seit 1.2.0 pro Eingangstyp gemerkt. |
| Phasenumkehr (Polarität) | console | - | yes (sim) | Im öffentlichen Handbuch nicht dokumentiert. |
| Stereo-Verkopplung benachbarter Eingänge (1-2, 2-3, 3-4) | both | 1.0.0 | yes (sim) | Das gekoppelte Paar wird hart links und rechts gepannt, zwei Pegelanzeigen pro Fader. |
| Kanalfarbe | both | 1.0.0 | yes (sim) | |
| Eigene Kanalnamen | console | - | partial | Du kannst einen Kanal über den Titel der Seite Kanäle benennen; der Name bleibt auf diesem Computer, für jede Konsole und jeden Kanal, und wird nie in die Konsole geschrieben. Er wird angezeigt, solange der Kanal die Quelle spielt, für die er vergeben wurde; leerst du ihn, kommt der Name der Quelle zurück. |
| Bluetooth-Kanal (ein Gerät gleichzeitig) | both | 1.0.0 | yes (sim) | Gain/Trim seit 1.1.2 aktiv. |
| Kanäle USB 1 Main, USB 1 Chat, USB 2 | both | 1.0.0 | yes (sim) | Die Quelle lässt sich wählen und ihr Pegel einstellen. |
| Funkkanäle: eingebaute Empfänger der RØDE-Serie IV (zwei am Pro II, einer am Duo) | both | 1.2.0 | partial | Ein Wireless-Kanal lässt sich einem Fader zuweisen. Einstellungen, Funkmikrofone, und die Seite Kanäle zeigen den Sender jedes Empfängers: verbunden oder nicht, Akku, Stummschaltung und Aufnahme, soweit die Konsole sie sendet. Von einem echten Sender wurde noch nichts gelesen, die Bedeutung dieser Werte ist also die beste Lesart ihrer Namen (siehe [values.md](protocol/values.md), Abschnitt 2.4). Der Name eines Senders wird nicht gesendet, nur sein Modell, und das ist eine wahrscheinliche Lesart. |
| Neuen Funksender koppeln / entkoppeln, Status (Verbindung, Aufnahme, Mute, Akku) | both | 1.2.0 | partial | Der Status wird gelesen, nie geschrieben. Koppeln und Entkoppeln machst du an der Konsole. Seriennummern bleiben verborgen, bis du sie verlangst, und gelangen nie in ein Protokoll oder einen Export. Die Signalwerte werden im erweiterten Modus so angezeigt, wie sie gesendet werden: ihre Skala ist unbekannt. |
| Steuerung eines Wireless-PRO-Senders von der Konsole aus | console | 1.3.2 | no | |
| Empfänger Wireless GO II / GO (Gen 3) / ME / PRO an USB 2 als zusätzlicher Stereokanal | both | 1.5.0 | no | |
| Empfänger Wireless MICRO CAMERA an USB 2 | both | 1.6.5 | no | |
| RØDE-USB-Mikrofone an USB 2 (PodMic USB, NT-USB+, NT-USB Mini, VideoMic NTG, VideoMic GO II, XCM-50, XDM-100) | both | 1.3.2 | no | Die Bearbeitung der Konsole wirkt auf sie nicht; die eigene Bearbeitung des Mikrofons wird auf dem Kanalbildschirm gesteuert. USB-Mikrofone anderer Hersteller werden von RØDE nicht unterstützt. |
| CallMe-Kanäle (entfernte Gäste) als Mixer-Eingänge | both | 1.6.3 | partial | Call-Kanäle lassen sich einem Fader zuweisen und ihr Pegel einstellen. Siehe Abschnitt 9. |
| Eingänge virtueller Geräte (Game, Music, A, B) | both | 1.3.4 / 1.4.4 | yes (sim) | Unter Linux verschiebt die Seite Computer Anwendungen auf sie. |
| 3,5-mm-TRRS-Headset-Eingang (nur Duo) | console | Duo launch | yes (sim) | Teilt sich den Mix von Headphones 1. |

## 2. Kanalbearbeitung

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Bearbeitung pro Kanal ein/aus (jeder Kanal außer SMART Pads) | both | 1.0.0 | yes (sim) | In 1.3.3 behoben: Die Bearbeitung blieb nach einem Neustart eingeschaltet, obwohl sie ausgeschaltet worden war. |
| Einfacher Editor (Depth, Sparkle, Punch) | both | 1.0.0 | yes (sim) | Die angezeigte Skala ist angenommen, an der Hardware zu bestätigen. |
| Erweiterter Editor, eine Seite pro APHEX-Prozessor, Live-Visualisierung | both | 1.0.0 | yes (sim) | Kurven werden für EQ, Filter, Gate, De-Esser und Kompressor gezeichnet. Die Gain-Reduction wird nicht angezeigt: Die Konsole sendet dafür keinen Wert (siehe die Zeile zur Broadcast-Messung). |
| Hochpassfilter | both | 1.0.0 | yes (sim) | Einige Flags zur Bereichserweiterung haben eine unbekannte Bedeutung. |
| Noise Gate (Threshold, Attack, Hold, Release, Range, Hysterese) | both | 1.0.0 | yes (sim) | Die Anzeigeeinheiten werden noch kalibriert. Beschriftungen in 1.0.6 korrigiert. |
| De-Esser | both | 1.0.0 | yes (sim) | |
| Kompressor | both | 1.0.0 | yes (sim) | Behandlung des Ratio-Werts in 1.6.3 und 1.7.0 behoben. Anzeigekurve des Ratio-Werts unbestätigt. |
| Dreiband-Parametrik-EQ (Low Shelf, Mid Bell, High Bell, Gain, Q) | both | 1.0.0 | yes (sim) | |
| Aural Exciter | both | 1.0.0 | yes (sim) | Rauschproblem in 1.5.2 behoben. |
| Big Bottom | both | 1.0.0 | yes (sim) | |
| Pan | both | 1.0.0 | yes (sim) | Stereo-gekoppelte Kanäle werden hart gepannt. |
| Bearbeitungs-Presets: Neutral, Podcast Studio, Broadcast | both | 1.0.0 | yes (sim) | Die Auswahl des Presets wird geschrieben; vor 1.0.8 wurden Presets bei einer neuen Show nicht zurückgesetzt. |
| Eigene Bearbeitungs-Presets speichern und löschen | console | 1.0.0 | partial | Deine Presets werden auf dem Computer gespeichert, nicht auf der Konsole. |
| Immer aktive Kanaleffekte: Hall und Echo | console | 1.0.0 | yes (sim) | Hall und Echo liegen im Schritt Effects der Seite Channels. |
| Pegelreduktionsanzeige im Anzeigemodus Broadcast | console | 1.0.0 | no | Nichts zu zeichnen: Der Zustand der Konsole enthält nur Pegel- und Spitzenanzeigen, und kein Dokument des Protokolls nennt einen Wert für das, was Kompressor, Gate oder De-Esser wegnehmen. Nicht angezeigt statt erfunden. Das Testbuch (E05-40) fragt eine Konsole danach. |
| Feinsteuerung der Stimmeffekte | console | 1.0.9 | yes (sim) | Der Schritt Effects der Seite Channels bietet sie. |

## 3. Fader und Mixe

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Sechs physische und drei virtuelle Fader (Pro II); vier plus drei (Duo) | both | 1.0.0 | yes | Live-Positionen, Farben und Mutes werden angezeigt. |
| Jeden Eingang jedem Fader zuweisen; Layout per Drag-and-drop | both | 1.0.0 | partial | Die Quelle eines Kanals wird auf der Seite „Kanäle“ gewählt. „Kanäle anordnen“ (die Taste oben auf dieser Seite) zeigt die Fader der Reihe nach mit den Quellen, die auf keinem liegen: Ziehe eine Quelle oder einen Fader auf einen Fader, um sie dorthin zu legen oder die Plätze zu tauschen, lege einen Fader auf die Liste, um ihn freizugeben, oder wähle einen aus und dann den Ort, auch mit der Tastatur. Während des Anordnens wird nichts geschrieben: Die Änderungen werden aufgelistet („Fader 3: Music statt Game“), eine Quelle, die gleich beim Eintreffen zu hören wäre, wird vor dem Anwenden angekündigt (ein Fader oben, einer, dessen Stellung die Konsole nicht meldet, ein Kanal im Abhörmodus, eine Quelle mit eigenem Pegel in einem Mix), dann werden die Schritte einzeln geschrieben, in einer Reihenfolge, die nie eine Quelle auf zwei Fadern verlangt; es wird abgebrochen, wenn sich inzwischen eine Quelle auf der Konsole ändert, und das Ergebnis wird mit dem ganzen Zustand der Konsole verglichen, bevor es als erledigt gemeldet wird. Nur die Quelle wandert: Die Seite sagt, dass Gate, EQ, Kompressor, De-Esser, Preset, Pan und Stummschaltung beim Fader bleiben. Ein einziges Rückgängig mit derselben Frage bringt die frühere Anordnung zurück, und nach einem Abbruch auf halbem Weg lässt sie sich in den Entwurf zurückholen. Anordnungen lassen sich für jede Konsole unter einem Namen speichern, und „wie auf einer neuen Konsole“ wird für die Pro II und die Duo angeboten (Anleitungen). Geschrieben; noch nicht im Simulator oder auf einer echten Konsole ausprobiert. |
| Fader-Pegel vom Computer aus steuern | app | - | yes | An den virtuellen Fadern gesehen. Der Pegel eines physischen Faders lässt sich erst schreiben, nachdem du ihn in den Einstellungen eingeschaltet hast. |
| Mute pro Kanal | both | 1.0.0 | yes | Von der Seite Console, der Seite Mixes und von der Kommandozeile aus. |
| Listen (Solo) pro Kanal, Modus Post-Fader oder Pre-Fader | both | 1.0.0 | yes | Solo ist nur auf Headphones 1 zu hören. |
| Rückkanal durch gleichzeitiges Drücken von Listen und Mute | console | 1.0.0 | no | |
| Pegelanzeigen: Default oder Broadcast (dBFS plus Pegelreduktion) | console | 1.0.0 | partial | Der Stil lässt sich in den Einstellungen wählen; die Gain-Reduction wird nicht angezeigt, die Konsole sendet keinen Wert dafür. |
| Markierungen für Unity Gain, Anzeige „Fader auf null“ | console | 1.0.5 | yes (sim) | Auf den Fadern, die in Mixe und Computer und auf der Seite Konsole gezeichnet sind: Die lange Marke steht bei 0 dB und eine zweite liegt ihr gegenüber; beide werden dicker, wenn die Fader-Kappe auf 0 dB steht, und die unterste Marke wird lang und rot, wenn der Fader ganz unten ist. Es wird nichts geschrieben. |
| Encoder: Drücken schaltet durch Monitorausgänge und virtuelle Kanäle, Halten schaltet den gewählten virtuellen Kanal stumm | console | 1.0.5 / 1.0.6 | no | Nur an der Hardware. |
| Eigener Sub-Mix pro Ausgang: Pegel pro Kanal, Kopplung an den Main Mix mit Offset, Mute | both | 1.0.8 | yes (sim) | Pegel, Kopplung an den Main Mix und Mute werden in der Matrix der Seite Mixes eingestellt. |
| Mix-Minus pro Ausgang (standardmäßig an für USB Chat, USB 2 und CallMe) | both | 1.0.0 | yes (sim) | Jeder Ausgang kann seine eigene Quelle weglassen. |
| Option Main Mix pro Ausgang (seit 1.1.2 Standard für Kopfhörer) | both | 1.1.2 | yes (sim) | |
| Eigenes Routing für USB 1 Main, USB 1 Chat, USB 2 und Bluetooth | both | 1.0.5 | yes (sim) | |
| Ducking (Tiefenregelung, wirkt auch auf Sound-Kanäle) | console | 1.3.2 / 1.3.3 | yes (sim) | Die Ducker-Tiefe lässt sich auf der Seite Mixes einstellen. |
| Notfall-Mute | console | - | partial | Nur gelesen. |

## 4. Ausgänge und Monitoring

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Vier Kopfhörerausgänge (Pro II), zwei (Duo), unabhängige Hardware-Pegelregler | console | 1.0.0 | partial | Pegel gelesen. |
| Kopfhörertyp: hohe oder niedrige Empfindlichkeit | both | 1.0.0 | yes (sim) | Optimiert die Aussteuerung. |
| Kopfhörer-Mix-Modus (Main Mix standardmäßig; benutzerdefiniert) | both | 1.1.2 | yes (sim) | |
| Symmetrischer Stereo-Monitorausgang (Lautsprecher) mit Pegel per Encoder | console | 1.0.0 | partial | Der Pegel folgt dem Encoder der Konsole; Mute, Auto-Mute und fester Pegel lassen sich einstellen. |
| Monitor-Auto-Mute, wenn ein Mikrofon-Fader oben ist | both | 1.0.0 | yes (sim) | Das Auto-Mute wird seit 1.0.4 nur von Mikrofon-Fadern ausgelöst. |
| Auto-Mute des Bluetooth-Ausgangs | both | 1.0.4 | yes (sim) | |
| Fester Pegel (Line-Pegel) des Monitorausgangs | both | 1.0.0 | yes (sim) | |
| Pegelregelung für Monitor und Bluetooth auf dem Wiedergabebildschirm der Aufnahmen | console | 1.0.5 | no | |
| Master Compellor (Kompressor auf den Main-Mix-Ausgängen) | both | 1.0.0 | yes (sim) | Wird seit 1.3.2 auf die Aufnahmedateien des Main Mix angewendet. |
| Ausgangsverzögerung, 0 bis 2 s, Schritte von 1 ms (Tasten für 100 ms) | both | 1.0.0 | partial | Die Verzögerung des Main Mix geht auf die Millisekunde genau oder in 100-ms-Schritten, von 0 bis 2 s. Die Konsole kennt nur eine Verzögerung (`masterDelayOn`, `masterDelaySeconds`), und von keinem anderen Ausgang ist eine Eigenschaft bekannt, also gibt es keine Verzögerung pro Ausgang anzubieten. |
| Umschalter USB 1 Main Stereo oder Multitrack | both | 1.0.5 | yes (sim) | Die Konsole trennt sich kurz, wenn sich das ändert; OpenStentor fragt vorher. |
| Erweiterter Eingangsmodus (virtuelles Gerät) für USB 1 | both | 1.3.4 | partial | Funktion des Treibers für Windows und macOS. Unter Linux legt der Schalter „Jeden Kanal anderen Programmen anbieten“ (Seite Computer, ganz unten bei Virtuelle Kanäle) ein virtuelles Mikrofon für den Hauptmix und für jeden Fader mit einer Quelle an, benannt wie in der Anwendung, mit einer Taste, die den Namen kopiert. Geschrieben, noch nicht ausprobiert; siehe [platforms.md](platforms.md#channels-offered-to-other-software). |
| Listen-Modus (Pre/Post-Fader) | both | 1.0.0 | yes (sim) | |

## 5. SMART Pads (alle Typen)

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| 8 Pads pro Bank, 8 Bänke (64 Aktionen) am Pro II; 6 Pads, 48 Aktionen am Duo | both | 1.0.0 | yes | Bankwechsel und Pad-Liste. |
| Pad-Namen, Farben | both | 1.0.0 | yes (sim) | |
| Pad leeren, Pad-Typ ändern | both | 1.0.0 | yes (sim) | |
| Pad-Optionen werden beim Bankwechsel zurückgesetzt (Verhalten) | console | 1.0.5 | n/a | |
| Sound-Pad: eine WAV- oder MP3-Datei zuweisen | both | 1.0.0 | yes | Über den Übertragungsmodus; wandelt mit ffmpeg in 48 kHz, 24 Bit, Stereo-WAV um. |
| Sound-Pad: den Ton auf den Computer exportieren | app | 1.0.0 | yes (sim) | Ganz oder an seinen Grenzen gekürzt gespeichert. |
| Wiedergabe des Sound-Pads: Toggle / One Shot / Hold | both | 1.0.0 | yes (sim) | |
| Sound-Pad: Loop (nicht bei One Shot) | both | 1.0.0 | yes (sim) | |
| Sound-Pad: Replay oder Continue (bei Toggle) | both | 1.0.2 | yes (sim) | |
| Sound-Pad: Anfang und Ende kürzen, Ein- und Ausblenden, Scrubber | both | 1.0.0 | yes (sim) | Eigene Seite. |
| Sound-Pad: Trim (Gain) pro Pad | both | 1.3.2 | yes (sim) | Trim bleibt seit 1.4.4 über Neustarts erhalten. |
| Sound-Pad: direkt vom Mixer auf ein Pad aufnehmen | console | 1.0.0 | yes | Der Computer nimmt aus dem Main-Mix, einem Kanal oder dem eigenen Ton des Computers auf und legt das Ergebnis auf das Pad. Zuerst unter Linux. |
| Sound-Pad: Routing des Rückkanals, einschließlich CallMe | both | 1.6.4 | no | |
| Effekt-Pad: einen Mikrofonkanal wählen (seit 1.1.1 einer pro Pad) | both | 1.1.1 | yes (sim) | Vier Mikrofone und zwei Funkkanäle lassen sich wählen. |
| Effekt-Pad: Latching oder Momentary | both | 1.0.0 | yes (sim) | |
| Effekt-Pad: Hall (Low Cut, High Cut, Größe/Typ) | both | 1.0.0 | partial | Menge, Low-Cut und High-Cut lassen sich einstellen. Die Größe wird unter den fünf der Konsole gewählt, benannt 1 bis 5, weil die Namen nicht bekannt sind; sie liegt hinter In Erprobung. |
| Effekt-Pad: Echo (Pegel, Low Cut, High Cut, Delay bis 1 s, Decay) | both | 1.0.0 | yes (sim) | |
| Effekt-Pad: Megafon (Intensität) | both | 1.0.0 | yes (sim) | |
| Effekt-Pad: Roboter (drei Stimmtypen, Pegel), Stimmverzerrung, Pitch Shift (grob und fein, plus oder minus 12 Halbtöne) | both | 1.0.0 (more control 1.0.9) | partial | Roboter, Stimmverzerrung und Pitch Shift lassen sich einstellen. Die drei Roboter-Typen werden hinter In Erprobung gewählt, benannt 1 bis 3, weil die Namen nicht bekannt sind. Der Roboter-Pegel wird angezeigt, und der Pad-Editor ändert ihn nie, weil seine Bedeutung nur vermutet ist; Kopieren, Verschieben oder Tauschen eines Pads, ein neues Effekt-Pad, ein Board-Import und eine Wiederherstellung übernehmen seinen Wert, und ein Board-Import weist einen Wert außerhalb des Bereichs seiner Eigenschaft zurück. |
| Mixer-Pad: Censor (Standard-Piepton oder eigener aufgenommener Sound, Latching oder Momentary, Pegel-Trim seit 1.6.9) | both | 1.0.0 | partial | Pegel und Modus des Pieptons lassen sich einstellen; der eigene Sound wird an der Konsole gewählt. |
| Mixer-Pad: Trash Talk (unterbricht die Zuspielung an die Mix-Minus-Kanäle USB und Bluetooth) | both | 1.0.0 | yes (sim) | |
| Mixer-Pad: Fade In/Out (Ausblendzeiten, Option Exclude Host) | both | 1.0.0 | yes (sim) | |
| Mixer-Pad: Back Channel (beteiligte Quellen wählen) | both | 1.0.0 | yes (sim) | Die Quellen, die dich hören, solange das Pad gehalten wird, lassen sich ankreuzen. |
| Mixer-Pad: Ducking | both | 1.0.0 | yes (sim) | |
| Trigger-Pad: MIDI-Nachricht (CC oder Note, Nummer, Kanal, Wert, ein / aus / beides) | both | 1.0.0 | yes (sim) | Das MIDI-Mapping beginnt seit 1.0.8 bei Kanal 1. |
| Trigger-Pad: einen Sound auf dem Computer abspielen | none | - | partial | Der Editor eines Trigger-Pads hat „Auf diesem Computer“: ein Sound aus der Bibliothek, der Ausgang (der gewohnte oder ein Kanal der Konsole, Linux), die Lautstärke (Linux und macOS), Toggle, One Shot oder Hold, und alles stoppen. Keine offizielle Funktion. Noch nie an einer echten Konsole gehört. |
| Trigger-Pad: Tastenkürzel | none | - | partial | Das Kürzel wird aufgenommen, indem man es drückt. Es wird über das RemoteDesktop-Portal des Desktops (GNOME, KDE) gedrückt, das einmal fragt, oder vom System selbst unter Windows, macOS (Bedienungshilfen-Berechtigung) und X11-Desktops ohne Portal; Wayland ohne Portal kann es nicht drücken, und die Seite sagt es. Geschrieben, unter Windows und macOS noch nicht ausprobiert. Keine offizielle Funktion. |
| Trigger-Pad: einen Befehl oder eine Aktion von OpenStentor ausführen | none | - | yes (sim) | Wird am Pad eingestellt; die Zuordnung ist die aus Einstellungen, MIDI-Zuordnungen. Sie wirkt nur, solange OpenStentor läuft. |
| Quick-Dial-Pad (CallMe, mit Anzeige des Anrufzustands seit 1.7.0) | both | 1.6.5 | partial | Der Telefonbucheintrag und der Anrufplatz lassen sich einstellen. |
| Video-Pad (Input 1-4, Scene A-E, Media A-E, Overlay A-E, Auto, Cut, FTB) im Sync-Modus | console | 1.7.3 | yes (sim) | Die Aktion und ihr Eingang oder Buchstabe lassen sich wählen. |
| Fortschritt der Pad-Wiedergabe auf dem Bildschirm | console | - | yes (sim) | Ein Balken läuft am Fuß des Pads entlang, solange sein Sound spielt, auf der Seite Pads und auf der Seite Konsole, aus `padProgress`. Es wird nichts geschrieben. Es ist nicht bekannt, ob eine echte Konsole diesen Wert während der Wiedergabe sendet: Das Testbuch (E07-116) sucht danach. |
| Eine ganze Bank kopieren, verschieben, importieren und exportieren | none | - | yes (sim) | Der Import bleibt aus, bis du ihn in Settings einschaltest. |

## 6. Aufnahme und Speicher

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Gleichzeitig auf microSD (SDHC/SDXC) und auf ein USB-C-Laufwerk aufnehmen | console | 1.0.0 | partial | Datenträger, freier Platz und Ziel werden gelesen. |
| Zustand und sicheres Auswerfen der SD-Karte | app | - | partial | Eine Zustandszeile (freier Platz, Dateisystem, Fehler, die der Computer ohne Schreiben lesen kann) und „Karte auswerfen“, wenn die Konsole sie ausleiht. Geschrieben, nicht an einer echten Konsole ausprobiert. |
| Karte oder Laufwerk formatieren / löschen | console, app | 1.0.0 | no | Absichtlich ausgelassen, bis jeder Schreibzugriff verstanden ist. |
| Start, Stopp, Pause mit der Taste REC; zwei Tastenmodi (Pause bei kurzem Druck oder Stopp bei kurzem Druck) | console | 1.0.0 | yes (sim) | Starten, Pausieren, Fortsetzen und Stoppen von den Seiten Console und Recordings aus. |
| Mindestlänge einer Aufnahme 3 s | console | - | n/a | |
| Marker während der Aufnahme setzen (Timer antippen; Pause setzt seit 1.0.2 ebenfalls einen, in Aufnahmen, die während der Pause gemacht wurden, seit 1.6.3) | console | 1.0.2 | yes (sim) | Marker lassen sich während der Aufnahme setzen. |
| Multitrack auf microSD / USB: aus, Pre-Fader oder Post-Fader | both | 1.0.0 | yes (sim) | |
| Bearbeitung in Multitrack-Dateien umgehen | console | 1.0.0 | yes (sim) | Die Datei des Main Mix bleibt bearbeitet. |
| Multitrack-Inhalt folgt der Kanalanordnung des Mixers (CallMe und Wireless eingeschlossen) | console | 1.7.3 | no | CallMe-Kanäle sind nicht im USB-Multitrack. |
| Aufnahmenliste und Wiedergabe am Gerät, Sprünge von 15 s und 30 s, Sprünge zu Markern | console | 1.0.0 | partial | An der Konsole: die Liste, Wiedergabe und Stopp. An den Kopien: Wiedergabe von jeder Stelle, Sprünge von 15 und 30 Sekunden, 1x bis 2x, Marker. |
| Nicht destruktives Kürzen und Ausblenden am Gerät | console | 1.0.0 | partial | Wird an den Kopien auf dem Computer gemacht, die nie verändert werden: Die Schnitte werden beim Export angewendet. |
| Aufnahmen löschen (an der Konsole oder in der App) | both | 1.0.0 | yes | Eine Kopie auf dem Computer kommt in den Papierkorb. Das Löschen an der Konsole fragt zuerst nach, nennt die Aufnahmen und sagt, dass es sich nicht rückgängig machen lässt (an einer Konsole bestätigt, 18. Dez. 2026). |
| Aufnahmen von der SD-Karte herunterladen | app | 1.0.0 | yes (sim) | Jede Datei wird nach dem Kopieren geprüft. |
| Export mit Plattform-Presets oder eigenem Format, eigener Abtastrate, Bitrate, Lautheit; Kürzen; Stapelexport | app | - | partial | WAV, FLAC, MP3, AAC oder Opus, mit der Lautstärke, die Podcasts oder Videoseiten verlangen, mit Schnitten, Cover und Kapiteln; im erweiterten Modus kann die Abtastrate 44,1 oder 48 kHz sein (standardmäßig wie aufgenommen; Opus ist immer 48 kHz und MP3 nie über 48 kHz). |
| USB-Multitrack an eine DAW: 16 Kanäle | both | 1.0.0 | partial | Unter Linux zeigt PipeWire das Gerät als einen Eingang mit 20 Kanälen (16 im älteren Layout), dessen Ports `AUX0` und so weiter heißen; in einer DAW steht dann „Line 3“. OpenStentor kann jeden Kanal als eigenes, benanntes Mikrofon anbieten (siehe den erweiterten Modus oben). Geschrieben, noch nicht ausprobiert. |
| Die Taste REC sendet MIDI CC 17 (Kanal 1), um eine DAW zu starten | console | 1.0.0 | no | |
| Aufnahmen zu RØDECaster Studio hochladen | both | 1.8.0 beta | out of scope | Cloud-Dienst von RØDE; nicht Teil von OpenStentor. |

## 7. Shows (Konfigurations-Schnappschüsse)

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Die gesamte Konfiguration als Show auf microSD oder USB-Laufwerk exportieren | console | 1.0.0 | yes | OpenStentor speichert stattdessen auf dem Computer und entfernt dabei Zugangsdaten. |
| Eine Show importieren | console | 1.0.0 | partial | OpenStentor stellt die Shows wieder her, die es selbst gespeichert hat; das Wiederherstellen bleibt aus, bis du es einschaltest. |
| Neue Show mit dem Einrichtungsassistenten; behält Mute und Solo (1.0.2) | console | 1.0.0 | n/a | Geschieht auf der Konsole: OpenStentor legt dort nie eine Show an und löscht oder setzt keine zurück. Der Einrichtungsassistent sagt das und bietet an, die Konsole so zu speichern, wie sie jetzt ist. |
| Einrichtungsassistent (Sprache, Uhrzeit, Firmware, Kopfhörer, Mixer-Layout) | console | 1.0.0 | partial | Ein Einrichtungsassistent von OpenStentor in sechs Schritten, die sich überspringen lassen: Sprache und Design der Anwendung, die Konsole mit Modell und Firmware, die Mikrofone mit 48 V und dem Gain-Assistenten, die Kopfhörermodelle, die Anordnung der Fader, dann das Eingestellte und der Vorschlag, eine Show zu speichern. Er öffnet sich einmal von selbst, beim ersten Start mit einer Konsole, die dieser Computer noch nicht gesehen hat, und aus den Einstellungen und aus „Info“. Er schreibt nur über die Bedienelemente der anderen Seiten, mit deren Fragen und deren Rückgängig. Sprache und Uhrzeit der Konsole stellt er nicht ein. Auf einer echten Konsole noch nicht gesehen. |
| Kompatibilität mit Shows, die mit älterer Firmware exportiert wurden | console | 1.0.7, 1.6.4 | n/a | Muss beim Wiederherstellen alter Shows berücksichtigt werden. |
| Shows vergleichen, umbenennen, duplizieren | none | - | yes (sim) | Erfolgt an den Shows, die auf diesem Computer gespeichert sind. |

## 8. Soundboard und Dateiübertragung

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Übertragungsmodus (die Konsole stellt den Speicher bereit; Audio pausiert) | app | 1.0.1 | yes | Wird nach der Benutzung immer wieder aus dem Übertragungsmodus genommen. |
| Sounddateien per Drag-and-drop auf Pads ziehen | app | 1.0.0 | yes (sim) | Dateidialog (zenity oder kdialog) oder Pfadfeld. |
| Nur WAV und MP3 werden akzeptiert; beschädigte Dateien werden entfernt | both | 1.0.1 | yes (sim) | OpenStentor wandelt in das native WAV-Format der Konsole um. |
| 4 GB interner Speicher für Pad-Sounds | both | 1.0.0 | partial | Der Platz wird vor dem Senden geprüft; ungenutzte Dateien lassen sich auflisten und löschen. |
| Soundboard am PC, von Pads ausgelöst | none | - | yes (sim) | Die Seite Pads hat eine zweite Seite, „Auf diesem Computer“: Kacheln in Seiten, die du benennst, jede mit Namen, Farbe, einem Sound der Bibliothek, Lautstärke und Umschalten, Einmal oder Halten. Eine Kachel spielt per Klick, durch ein MIDI-Trigger-Pad der Konsole, per globalem Tastenkürzel, über die Kommandozeile (`openstentor sound play NAME`) oder die lokale API. Die Sounds spielen auf dem Computer, über den gewohnten Ausgang oder einen Kanal der Konsole, und auf die Konsole wird nichts geschrieben. Eine Kachel lässt sich auf ein Pad kopieren, und ein Pad, dessen Sound in der Bibliothek liegt, kann zur Kachel werden. |

## 9. Bluetooth, Netzwerk und Anrufe

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Bluetooth-Kopplung (Settings, System, Bluetooth) mit Breitband-Sprache; ein Gerät gleichzeitig | console | 1.0.0 | partial | Status gelesen: verbunden oder nicht, wie viele Geräte gekoppelt sind, sichtbar oder nicht, mit dem, was zu tun ist, wenn nichts verbunden ist. Die Adresse des Telefons wird nie angezeigt, und das Koppeln machst du an der Konsole. |
| Unterstützung von Bluetooth-Headsets als Ausgabegerät, Auto-Mute, Umgang mit Umgebungsgeräuschen | console | 1.0.2 / 1.0.4 / 1.0.6 | no | |
| WLAN (2,4 und 5 GHz) und Ethernet, mit gleichzeitigen Verbindungen | console | 1.6.3 | partial | Einstellungen, Netzwerk und Bluetooth, sagt, was verbunden ist (Ethernet, WLAN), mit dem, was zu tun ist, wenn nichts verbunden ist, und ein abgelehntes WLAN-Passwort wird benannt. Namen und Adressen bleiben verborgen, bis du sie verlangst; Passwörter werden nie gelesen, angezeigt oder protokolliert. Die Signalstärke sendet die Konsole nicht. WEP wird seit 1.0.4 unterstützt; WPA3-Netzwerke werden nicht aufgelistet (1.6.6). |
| Datum und Uhrzeit, NTP-Abgleich, Zeitzone, Anzeige auf dem Startbildschirm | console | 1.0.7 | partial | Zeitzone, Sommerzeit, Uhrzeitformat und Uhr auf dem Startbildschirm werden angezeigt. Datum, Uhrzeit und die NTP-Einstellung stehen nicht im Zustand der Konsole, deshalb sagt die Anwendung das, statt einen Wert zu zeigen. Uhrzeitformat und Uhr auf dem Startbildschirm werden nur hinter Einstellungen, In Erprobung, geschrieben. Die Zeitzone wird gelesen, nie geschrieben: Nur eine Zone ist benannt, und ein Schreiben verschiebt die Uhr nicht. |
| Sprache (10 Sprachen der Oberfläche) | both | 1.0.0 | yes (sim) | Stellt die Sprache des Konsolenbildschirms ein. |
| RØDE CallMe: Anrufe von RØDECaster zu RØDECaster per Code | console | 1.6.3 (final 1.6.5) | partial | Nicht nachgebaut: Es verlangt die Registrierung des Geräts im Portal von RØDE. Die Alternative ist der Reiter Gäste der Seite Übertragung, der jede Anruf-App (Discord, Zoom, Jitsi, ein Telefon über Bluetooth) auf den Kanal Chat schickt und sie USB 1 Chat hören lässt, einen Mix-Minus. Geschrieben, noch nicht ausprobiert. Siehe [guests.md](guests.md). |
| CallMe-Gäste im Webbrowser (URL und QR-Code) | console | 1.6.3 | partial | Die Alternative ist „Gast einladen“: ein VDO.Ninja-Raum mit zufälligem Namen, ein Link zum Kopieren für den Gast und der Link des Gastgebers im Browser geöffnet, dann wird der Browser des Gastgebers auf Chat und USB 1 Chat geschickt. Auch `openstentor guest invite`. Kein QR-Code. Geschrieben, noch nicht ausprobiert. Siehe [guests.md](guests.md). |
| CallMe-Hosting ein/aus, Anrufe annehmen oder ablehnen, Warteschlange für bis zu zwei Anrufer | console | 1.6.3 | partial | Der Schalter fürs Hosten und der Zustand jedes Anrufplatzes (frei, Verbindung wird aufgebaut, im Gespräch, Gespräch endet gleich) werden in einfachen Worten angezeigt, nie geändert. Die Gegenseite eines Anrufs wird nie gelesen. |
| CallMe-Quick-Dial-Plätze, Löschbestätigung (1.6.8) | console | 1.6.3 | no | |
| CallMe Pro: SIP (UDP, TCP, TLS, automatische Annahme), Codecs (Opus, G.722, G.711, PCM), Jitter-Puffer, bis zu drei Kanäle | console | 1.6.3 | partial | Ob ein Konto ausgefüllt ist und ob die Konsole registriert ist, wird angezeigt; der Kontoname bleibt verborgen, bis du ihn verlangst, und die Passwörter werden nie gelesen. Nicht geändert. Zahlungen sind nicht Teil des Vorhabens. |
| CallMe: Icecast-Streaming-Ausgang („CALLME ICECAST“) | console | 1.7.4 beta | partial | Geschrieben, noch nicht ausprobiert. OpenStentor streamt den Hauptmix der Konsole selbst von diesem Computer an Icecast-, SHOUTcast- und AzuraCast-Server, statt über die Cloud von RØDE zu gehen: siehe [streaming.md](streaming.md). |
| Ende-zu-Ende-Verschlüsselung des CallMe-Audios | console | 1.6.3 | n/a | |
| Tailscale oder andere Nutzung in privaten Netzwerken | none | - | n/a | Keine offizielle Funktion. |

## 10. MIDI

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| USB-MIDI-Gerät („RØDECaster Pro MIDI“ an USB 1) in den Systemeinstellungen aktivieren | both | 1.0.0 | yes (sim) | |
| Standardnachrichten der Pads: CC auf Kanal 1, nach Position nummeriert | console | 1.0.0 | partial | Trigger-Pads sind bearbeitbar. |
| Steuernachrichten, die die Konsole empfängt: REC (CC 17), Pad-Bank (CC 0), Kanaltaste (CC 20), Listen (CC 24), Mute (CC 27), Pad (CC 35), Pad-Farbe (CC 37) | console | - | no | Aus den Hilfeartikeln von RØDE; prüfe sie nach, bevor du dich darauf verlässt. |
| Korrekturen für doppelte Nachrichten und Note On/Off | console | 1.0.6, 1.0.8 | n/a | |
| MIDI-Mapping-Vorlagen für DAW und Stream Deck | none | - | no | RØDE veröffentlicht nur Anleitungsartikel. |

## 11. RØDECaster Sync und Video

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Sync-Modus: ein USB-C-Kabel zu einem RØDECaster Video CORE; gemeinsamer Mixer mit neun Kanälen | console | 1.7.3 | partial | Der Sync-Zustand und die Videokanäle werden angezeigt; Sync wird an der Konsole eingeschaltet. |
| Erweiterte Kompatibilität mit RØDECaster Video und Video S (braucht deren Firmware 1.4) | console | 1.7.6 | no | |
| Korrektur des Auto-Mute mit Wireless und Sync | console | 1.7.7 | n/a | |
| Video-Pads (siehe Abschnitt 5), REC startet die Videoaufnahme | console | 1.7.3 | partial | Video-Pads lassen sich einstellen, siehe Abschnitt 5. |
| Scene Builder, ISO, Switch-to und Szenen-Audio-Elemente | app | app 2.0.65 | out of scope | Nicht Teil von OpenStentor: ein Videoprodukt. |
| Zwei RØDECaster-Geräte mit einer App steuern | app | 1.3.4 | yes (sim) | Mehrere Konsolen lassen sich gleichzeitig verbinden. |

## 12. Streamer X

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Fader für Stream-Mix und Monitor-Mix pro Kanal | app | - | partial | Die Presets des Stream-Mix werden angezeigt und lassen sich wählen. |
| Profile: Streaming, Presentation, Video Call, Gaming, Custom (in der App gespeichert) | app | app 2.0.62 | partial | Die Stream-Mix-Voreinstellung lässt sich wählen. Deine eigenen Profile eines Mixes werden auf diesem Computer aufbewahrt: Was ein Ausgang spielt, wird unter einem Namen gespeichert und auf jedem Ausgang zurückgeholt, nach einer Frage, die sagt, was sich ändern würde; die Werksprofile werden nicht nachgebaut. |
| APHEX-Bearbeitung pro Kanal, Phantomspeisung, Instrumentenmodus, Funkkopplung | app | - | partial | Die Verarbeitung, die Phantomspeisung und die Eingangsmodi stellst du auf der Seite Kanäle ein (siehe Abschnitte 1 und 2). Das Koppeln eines Funksenders geschieht an der Konsole (siehe Abschnitt 1). |
| Presentation-Modus für Pads | app | - | partial | Geschrieben, noch nicht ausprobiert: Die Taste „Präsentation“ der Seite Pads (oder Strg+Umschalt+P) zeigt die Pads der Bank allein, so groß, wie das Fenster erlaubt, für einen Touchscreen oder einen zweiten Bildschirm; Esc oder „Beenden“ führt zurück, mit einer Vollbildtaste. |
| Firmware des Streamer X | app | - | out of scope | Nutze die offizielle RØDECaster App. |

## 13. Kopfhörer und Monitoring-Bildschirm (nur Konsole)

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Show-Symbol auf dem Startbildschirm, Zugang zu den Aufnahmen, Speichersymbol | console | 1.0.0 | n/a | |
| LED-Ring als Rückmeldung zur Kopfhörerlautstärke des Duo | console | 1.3.3 | n/a | |
| Kopfhörerpegel des RØDECaster Duo werden beim Start übernommen | console | 1.5.0 | n/a | |
| Vorhören von Sound-Pads ab Bank 2 (Duo) | console | 1.5.0 | n/a | |

## 14. Systemeinstellungen

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Bildschirmhelligkeit | both | 1.4.4 persistent | yes (sim) | |
| Helligkeit der Tasten-LEDs | both | - | yes (sim) | |
| Dim-Timer | console | - | yes (sim) | Eine feste Liste von Zeiten steht zur Wahl. |
| Theme | console | - | partial | Die Nummer des Themes wird im erweiterten Modus angezeigt. Wie jede Nummer aussieht, ist nicht bekannt, deshalb wird sie nicht geändert. |
| Anzeigestil der Pegel (Default oder Broadcast) | both | 1.0.0 | yes (sim) | |
| Verhalten der Taste REC | console | 1.0.0 | yes (sim) | |
| Geräteinformationen (Seriennummer, Firmware, Speicher) | both | 1.0.0 | partial | Firmware, Speicher und Build-Details werden angezeigt; die Seriennummer ist ausgeblendet. |
| Werkseinstellungen („Erase and Reset Device“) | both | 1.0.0 | out of scope | Die Version der App installiert die Firmware neu (auch zum Verlassen der Beta). Nicht Teil von OpenStentor: schreibintensiv und zerstörerisch. |
| Stromversorgung: 30 W USB-C PD (15 V, 2 A); Warnung bei zu wenig Leistung | console | 1.0.0 | n/a | |
| Ausschalten durch zweimaliges Drücken der Power-Taste | console | 1.0.6 | n/a | |
| Abtastrate, Puffer, Latenz, Anzahl der USB-Kanäle | none | - | yes (sim) | Diagnose, nur lesend. |
| Name der Konsole | both | - | partial | Die Konsole sendet nur ihr Modell („RODECaster Pro II“), keinen Namen, den jemand ihr gegeben hat; Einstellungen zeigt es deshalb als Modell. |

## 15. Firmware

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Firmware-Update von der Konsole aus (WLAN oder Ethernet) | console | 1.0.0 | out of scope | Nutze die Konsole oder die offizielle RØDECaster App. |
| Firmware-Update über die Desktop-App per USB | app | 1.0.0 | out of scope | OpenStentor verweist auf das offizielle Werkzeug. |
| Beta-Kanal (etwa zwölfmal auf das Infofeld in den Geräteinformationen tippen) | console | - | out of scope | |
| Zurück zur stabilen Version über das Zurücksetzen auf Werkseinstellungen in der App | app | - | out of scope | |
| Abgleich der installierten Version mit der neuesten Version, mit Link | none | - | partial | OpenStentor zeigt den Firmware-Status und öffnet die URL des Updaters. |
| Optionale Firmware-Updates lassen sich abschalten (RØDE Central) | app | app 2.0.110 | out of scope | |

## 16. Tastenkürzel und Automatisierung

| Funktion | Wo offiziell | Seit FW | OpenStentor heute | Hinweise |
|---|---|---|---|---|
| Stream-Deck-Steuerung über MIDI | none (help article) | - | partial | Ein Stream Deck kann Befehle von OpenStentor ausführen; es läuft nicht über MIDI. |
| Stream-Deck-Plugin für die Konsole (das eigene Plugin von RØDE) | app | - | partial | Das Bitfocus-Companion-Modul von OpenStentor steuert Stummschaltungen, virtuelle Fader, Pads, Bänke und den Recorder mit Live-Rückmeldung und Pegelbalken. Nicht abgedeckt ist alles, was die API nicht anbietet (OBS, Streaming, Shows). Das Plugin von RØDE wurde nicht untersucht, und nichts wurde an einer echten Konsole ausprobiert. |
| Tastenkürzel und Skripte, die von Pads ausgelöst werden | none | - | partial | Pads starten Befehle, Sounds und Tastenkürzel über MIDI-Zuordnungen, eingestellt auf der Seite Pads oder in den Einstellungen. Globale Tastenkürzel funktionieren dort, wo der Desktop sie anbietet (GNOME 48 und neuer, KDE). |
| Kommandozeile: `save-show`, `info` | none | - | yes (sim) | Keine offizielle Funktion. |
| Systemleiste, Start beim Anmelden, Benachrichtigungen bei Trennung | none | - | yes (sim) | Jede Benachrichtigung hat ihren Schalter. GNOME zeigt ohne seine Erweiterung kein Symbol im Benachrichtigungsbereich. |
| OBS Studio: Szenen über eine Bank von Pads wechseln, Studiomodus mit Take-Pad, Schnitt oder Fade und ein Tally auf den Pads | none | - | partial | Ab 0.7.0, über den in OBS 28 und neuer eingebauten WebSocket-Server, in OBS wird also nichts installiert. OBS, Szenen und Pads: Jedes Pad einer Bank bekommt eine Szene, ein Take-Pad schaltet die Vorschau auf Sendung, der Übergang ist ein Schnitt oder ein Fade, und das Pad der Szene auf Sendung leuchtet auf der Seite und, wenn du willst, an der Konsole. Geschrieben; noch nicht mit OBS und einer echten Konsole ausprobiert. |
| OBS Studio: eine Quelle ein- oder ausblenden, einen Eingang stummschalten, Replay-Puffer, Screenshot, virtuelle Kamera, Aufnahme und Stream von einem Pad aus; ein virtueller Fader, der den Pegel eines Eingangs regelt | none | - | partial | Jedes ist eine Pad-Aktion unter „OBS steuern“ im Editor eines Pads. Im erweiterten Modus lässt sich ein virtueller Fader mit einem Eingang von OBS verknüpfen, und ein physischer Fader wird nie bewegt. Geschrieben; noch nicht mit OBS und einer echten Konsole ausprobiert. |
| Fernsteuerung per Smartphone oder Tablet: Fader, Stummschaltungen, Pads, Recorder | none | - | partial | Eine Seite, die OpenStentor im selben Netz anbietet, für Android und iOS ohne Installation. Sie ist aus, bis du sie einschaltest, ein 6-stelliger Code koppelt jedes Gerät, und der Verkehr läuft über einfaches HTTP, nimm also ein Netz, dem du traust. Einstellungen, Fernsteuerung listet die gekoppelten Geräte auf und vergisst sie. Geschrieben; noch nicht mit einer echten Konsole ausprobiert. |
| Rückgängig machen und Wiederholen der Konsoleneinstellungen, die in OpenStentor geändert wurden | none | - | partial | Die Einstellungen haben neben dem Suchfeld die Tasten Rückgängig und Wiederholen, mit Strg+Z, Strg+Umschalt+Z und Strg+Y. Das Ziehen eines Reglers ist ein Schritt. Der Verlauf endet mit der Konsole, und die Einstellungen von OpenStentor selbst gehören nicht dazu. Geschrieben; noch nicht mit einer echten Konsole ausprobiert. |
| Den Mix im lokalen Netzwerk teilen: ein HTTP-Stream (Browser, VLC, OBS), ein RTP-Stream mit geringer Latenz, per SAP angekündigt, die VBAN-Sprechanlage in beide Richtungen | none | - | partial | Nicht in den offiziellen Werkzeugen. Aus, bis man es einschaltet, nur lokales Netzwerk, nichts wird auf der Konsole gespeichert. Übertragung, Lokales Netzwerk. Ohne Konsole und ohne Kompilieren geschrieben: siehe [local-network.md](local-network.md) für das, was nicht geprüft ist. |
| Tonausgänge im Netzwerk: ein RTSP-Server (VLC, ffplay, Media Source von OBS; UDP und TCP, Passwort und Adressliste) und NDI-Ton über GStreamer, wenn sein NDI-Plugin und die NDI-Runtime installiert sind | none | - | partial | Nicht in den offiziellen Werkzeugen. Erweitert, standardmäßig aus. Die Bibliothek von NDI wird nie mitgeliefert, und NDI® ist eine eingetragene Marke von Vizrt NDI AB. Ohne Konsole und ohne Compiler geschrieben: siehe [local-network.md](local-network.md). |
| Mixe auf diesem Computer aus den Kanälen der Konsole, um jedem Ausgang zu senden, was er braucht, und Kanäle wegzulassen | none | - | partial | Nichts wird in die Konsole geschrieben: Die Mixe gibt es nur auf diesem Computer. Jeder Kanal hat einen Schalter und einen Pegel, im erweiterten Modus auch Stummschaltung und Panorama; der Mix ist mono oder stereo, mit einem Limiter bei -1 dBFS. Die Netzwerkausgänge, die Sprechanlage und das Radio-Streaming können ihn senden, und unter Linux lässt er sich anderen Programmen anbieten. Ohne Konsole und ohne Compiler geschrieben: siehe [local-network.md](local-network.md). |
| Virtuelle Kanäle: ein Mikrofon aus mehreren Kanälen der Konsole, mit Low Cut, Rauschunterdrückung und weiteren Effekten, für Discord, OBS oder einen Anruf | none | - | partial | Ein Reiter der Seite Computer, zwischen Wiedergabe und Mikrofone; er ist auch ein Mix von Übertragung, Mixe, das Radio und die Netzwerkausgänge können ihn also senden. Acht Effekte in einer Reihenfolge deiner Wahl und eine Rauschunterdrückung (RNNoise), die auf jedem System gleich ist und 20 ms hinzufügt. Unter Linux ist es ein eigenes Mikrofon; unter Windows und macOS wird es in ein virtuelles Kabel gespielt, das du installierst. In die Konsole wird nichts geschrieben. Geschrieben, Effekte an gemachten Klängen getestet, nicht in einem echten Anruf, nicht unter Windows und nicht unter macOS ausprobiert: siehe [virtual-channels.md](virtual-channels.md). |
| macOS und Windows | app | - | partial | Beide lassen sich auf Testrechnern installieren und öffnen; mit einer Konsole wurde noch keine benutzt. |

## Absichtlich nicht nachgebildet

RØDECaster Studio (Cloud-Upload, Konto-Anmeldung), die Verwaltung von CallMe-Abos und Zahlungen, die Registrierung eines RØDE-Kontos
und die Videoseite des RØDECaster Video sind nicht Teil von OpenStentor: Sie hängen von den Online-Diensten von RØDE oder von einem anderen Produkt ab.
