# Granny: bis zum ersten Bild (Stufe 2)

Stand: 2026-12-25. Status: Entwurf, wartet auf Freigabe.

## Absicht

`granny.exe` startet das Spiel bis zu seinem ersten Bild (Vorspann oder Hauptmenü), in einem
Fenster, mit einem Bildschirmfoto als Beleg. Die Szenen liest das Spiel direkt aus den fünf
CD-Images, ohne dass es je nach einer anderen CD fragt. Ton ist Stufe 3.

## Was untersucht wurde (Fakten)

Alles aus dem Maschinencode der EXE gelesen (`rtools dis`) oder im Lauf mit `--trace-api`
gesehen. Die EXE trägt die Namen ihrer Funktionen als Text in sich, daher die Namen.

**Start (`Winmain.cpp`)**

- Erster Halt aus Stufe 1, **behoben**: Das Spiel legt den Mutex `CRUX_MUTEX` an und beendet
  sich, wenn `GetLastError` danach nicht 0 ist (es hält sich dann für schon gestartet). Unser
  `CreateMutexA` ließ einen alten Fehlercode stehen; es setzt ihn jetzt auf 0.
- `get_preinf` liest Schalter der Kommandozeile: `-h` (CD-Modus, `-h0` eine zweite Art),
  `-H<Pfad>` (Datenpfad), dazu `-m -i -n -p -q -s -v -w -x` (noch nicht angesehen; `-p` und
  `-s` wollen das Kennwort `KAJILA`).
- `get_working_dirs` legt die Ordner fest:
  - Programmordner: wo die EXE liegt.
  - Ordner der Szenenlisten: der Programmordner, letzter Teil durch `DATA` ersetzt
    (`...\Granny\program` wird `...\Granny\DATA\`). Das Spiel erwartet also die Anordnung des
    Installers (`program\CRUX.EXE`, `data\DISK.n`), nicht alles in einem Ordner.
  - Datenpfad: ohne Schalter das aktuelle Verzeichnis; mit `-h` sucht `cd_find` ein
    CD-Laufwerk mit `GERMAN.ID` (darin `[Path] SubDir=German`) und nimmt `X:\German\`.
- `ADVENT.INI` muss da sein, mit `[Status] Inifile` ungleich 0: gesucht im Programmordner,
  dann im Datenpfad. Fehlt sie, wirft das Spiel eine Ausnahme und endet (zweiter Halt). Die
  `ADVENT.INI` liegt auf jeder CD (`GERMAN\ADVENT.INI`, auf CD 1 und 2 gleich), der Installer
  kopiert sie nicht. Das Spiel schreibt seine Einstellungen (Maus, Ton, Text) in diese Datei.

**Szenendaten (`READRES.cpp`, "bunch")**

- `ADVENT.INI`, `[Dev] MultiRes`: bei 1 liest das Spiel alles von der Festplatte. Für CD n
  nimmt es `[Dev] ResPath<n>` als Ordner und öffnet dort `ADVENT.cd<n>.IDX` und
  `ADVENT.cd<n>.RES`. Ohne `MultiRes` öffnet es `ADVENT.IDX` und `ADVENT.RES` im Datenpfad und
  erkennt die eingelegte CD an der Datei `DISK.*` dort.
- Welche Szene auf welcher CD liegt, steht in `DISK.1` bis `DISK.5` (im Ordner `DATA`).
- `bunch_replace_disk` zeigt das Bild "CD wechseln" und wartet, bis sich
  `<ResPath n>ADVENT.CD<n>.RES` oder `<Datenpfad>DISK.<n>` öffnen lässt. Im Modus `MultiRes`
  gelingt das sofort. Ob das Wechselbild dabei kurz aufblitzt, ist noch nicht gesehen.
- `ADVENT.IDX` ist je CD verschieden; `ADVENT.RTS`, `ADVENT.000`, `SENTENCE.BIN` sind auf
  CD 1 und CD 2 Byte für Byte gleich (CD 3 bis 5 noch nicht verglichen).

**Versuch mit einer `ADVENT.INI` von Hand** (die der CD plus `[Dev] MultiRes=1`): Das Spiel
öffnet sein Fenster, ruft `DirectDrawCreate`, `SetDisplayMode`, legt die Hauptfläche und
einen Clipper an und endet dann (dritter Halt): Es fragt `GetDeviceCaps(SIZEPALETTE)` und
verlangt 256, also einen Bildschirm mit 256 Farben und Palette. Unser `GetDeviceCaps`
antwortet fest mit 16 Bit und kennt den Wert nicht.

**Framework**

- Die Dateischicht (`host_path`, `CreateFileA`) kennt nur echte Dateien im Spielordner. Eine
  Datei, die in einem Image liegt, kann das Spiel bisher nicht öffnen. `iso.rs` kann Dateien
  nur als Ganzes herauskopieren, nicht an beliebiger Stelle lesen.
- `ddraw.rs` kann schon 8-Bit-Flächen mit Palette (von Motorhead).
- 24 Importe fehlen noch (Liste in `PLAN.md`); welche das Spiel bis zum ersten Bild wirklich
  ruft, zeigt erst der Lauf.

## Ziele dieser Stufe

1. Das Spiel sieht die Ordner so, wie der Installer sie anlegt, und findet `ADVENT.INI`.
2. Das Spiel liest `ADVENT.cd1.RES` bis `ADVENT.cd5.RES` (und die `.IDX`) direkt aus den fünf
   Images. Nichts Großes wird kopiert, kein CD-Wechsel wird verlangt.
3. Das Spiel kommt bis zu seinem ersten Bild; `--shot` zeigt es.
4. `PLAN.md` hält fest, wo das Spiel danach steht (Ausgangspunkt für Stufe 3).

## Nicht-Ziele dieser Stufe

- Ton, Sprache, Musik (Stufe 3). `DirectSoundCreate` darf funktionieren oder sauber
  scheitern, je nachdem, was das Spiel ohne Ton verträgt.
- Skalierung, Vollbild, Bildrate, eigenes Menü, Spielstände (Stufe 4).
- Die Reste aus der Prüfung von Stufe 1 (stehen in `PLAN.md`).
- Importe, die das Spiel bis zum ersten Bild nicht ruft.

## Was nie passieren darf

- Nichts aus der EXE oder von den CDs im Repository (auch keine `ADVENT.INI` als Vorlage:
  sie wird beim ersten Start aus dem Image gelesen).
- Keine Umgebungsvariablen.
- Kein Schreiben in die Images.

## Wege, die zur Wahl standen (CDs ohne Wechsel)

- **A (empfohlen): der Festplattenmodus des Spiels.** `MultiRes=1`, und unsere Dateischicht
  liefert `ADVENT.cd<n>.RES` und `.IDX` aus dem Image von CD n. Das Spiel selbst bleibt
  unverändert und benutzt einen Weg, den seine Entwickler vorgesehen haben. Jede CD hat
  eigene Dateinamen, offene Dateien bleiben beim Wechsel der Szene gültig.
- **B: CD-Modus (`-h`), ein Laufwerk D:, das von selbst das Image wechselt**, sobald das
  Spiel nach `DISK.<n>` fragt. Das Wechselbild erscheint jedes Mal, und das Spiel prüft
  offene Dateien auf "CD changed in open file". Mehr Sonderfälle, kein Gewinn.
- **C: alles auf die Festplatte kopieren** (3 GB). In Stufe 1 abgelehnt.

## Der Entwurf

### 1. Ordner, wie das Spiel sie sieht (`crates/win32`, Dateischicht)

Neu: eine Tabelle von Einhängepunkten, die das Spiel (`impl Game`) nennt. Jeder Eintrag
bildet einen Pfad des Spiels auf eine Quelle ab:

| Pfad des Spiels | Quelle |
| --- | --- |
| `C:\Program Files\Granny\program\` | der Spielordner (wie bisher, `install_dir`) |
| `C:\Program Files\Granny\DATA\` | der Spielordner |
| `C:\Program Files\Granny\RES\ADVENT.cd<n>.RES` | Image n, `GERMAN/ADVENT.RES` |
| `C:\Program Files\Granny\RES\ADVENT.cd<n>.IDX` | Image n, `GERMAN/ADVENT.IDX` |

Auf der Platte bleibt der Spielordner flach wie in Stufe 1 (keine neue Installation nötig).
`Identity::install_dir` wird `C:\Program Files\Granny\program`. Das aktuelle Verzeichnis ist
der Programmordner, er ist damit auch der Datenpfad.

Dateien, die das Spiel im Datenpfad sucht und die nur auf der CD liegen (`ADVENT.RTS`,
`ADVENT.000`, `SENTENCE.BIN`, vielleicht mehr): als einzelne Einträge aus dem Image von CD 1
eingehängt. Welche das sind, zeigt der Lauf.

`host_path` bleibt für echte Dateien zuständig. Davor steht eine Auflösung
`resolve(Pfad) -> Echt(PathBuf) | Image(n, Eintrag)`, die `CreateFileA`,
`GetFileAttributesA`, `FindFirstFileA` und die Größenabfragen benutzen. Pfade werden ohne
Rücksicht auf Groß- und Kleinschreibung verglichen. Schreiben auf einen Image-Eintrag wird
abgelehnt (`ERROR_ACCESS_DENIED`).

### 2. Dateien im Image lesen (`crates/win32/src/iso.rs`)

Neu: `Iso::open_file(&Entry) -> IsoFile`, mit `Read` und `Seek`. Bei rohen Images (2352
Bytes je Sektor) rechnet es die Stelle in der Datei auf Sektor und Versatz um und liest nur
die 2048 Nutzbytes je Sektor; große Lesevorgänge sektorweise in einen Puffer. `IsoFile`
hat seinen eigenen Dateigriff auf das Image (das Spiel liest in einem eigenen Thread,
`bunch_reading_thread`).

In `kernel32.rs` wird aus `Obj::File(std::fs::File)` eine Datei, die entweder echt ist oder
ein `IsoFile`. `ReadFile`, `SetFilePointer`, `GetFileSize`, `CloseHandle` gehen für beide.
Dateiabbildungen (`MapViewOfFile`) nur, falls das Spiel sie für diese Dateien benutzt.

Die Pfade der fünf Images kommen aus `setup::saved_discs` (die `launcher.cfg` des Launchers).
Fehlt ein Image, startet das Spiel trotzdem; erst das Öffnen von `ADVENT.cd<n>.RES` scheitert,
mit einer klaren Meldung im Log, welches Image fehlt.

### 3. `ADVENT.INI` (im Spielprojekt, `src/`)

Beim Start, wenn im Spielordner keine `ADVENT.INI` liegt: aus dem Image von CD 1 lesen
(`GERMAN/ADVENT.INI`) und um den Abschnitt `[Dev]` ergänzen (`MultiRes=1`, `ResPath1` bis
`ResPath5`, alle `C:\Program Files\Granny\RES\`). Eine vorhandene Datei bleibt, wie sie ist,
bis auf diese sechs Zeilen: Sie werden bei jedem Start geprüft und nachgetragen, damit eine
ältere Datei nicht in den CD-Modus zurückfällt. Das ist Sache dieses Spiels und steht nicht
im Framework.

### 4. Bildschirm mit 256 Farben (`gdi32.rs`, `ddraw.rs`)

`GetDeviceCaps` antwortet nach dem Modus, den das Spiel mit `SetDisplayMode` gesetzt hat:
bei 8 Bit `BITSPIXEL` 8, `SIZEPALETTE` 256, `NUMRESERVED` 20, `RASTERCAPS` mit `RC_PALETTE`.
Vor `SetDisplayMode` bleibt es bei den heutigen Antworten. Was das Spiel darüber hinaus von
GDI-Paletten will (`SetSystemPaletteUse` fehlt noch), zeigt der Lauf.

### 5. Weiter bis zum Bild

Danach der gewohnte Gang (GUIDE 4 und 6): starten, den nächsten Halt mit `--trace-api`
finden, die Ursache im Code des Spiels nachlesen, beheben, wieder starten. Fehlende Importe
werden gebaut, wenn das Spiel sie ruft: richtig, nicht als leere Hülle, außer wo das Ergebnis
dem Spiel nachweislich gleich ist (dann mit Kommentar, warum). Jede allgemeine Korrektur am
Framework bekommt einen Test.

Blitzt in `bunch_replace_disk` das Wechselbild auf, ersetzt ein Hook die Funktion durch
ihren Kern (Liste der neuen CD laden, Dateien öffnen) ohne das Bild.

### 6. Kommandozeile

`recomp::config` liest unsere `--name`-Schalter. `get_preinf` wertet jedes Wort aus, das mit
`-` beginnt, und nimmt das zweite Zeichen als Schalter; bei `--name` ist das wieder `-`, und
das kennt es nicht. Unsere Schalter stören das Spiel also nicht, solange sie mit `--`
beginnen. Der Pfad der EXE als Argument ohne `-` wird vom Spiel übergangen.

## Prüfung (wann die Stufe fertig ist)

- `cargo test --workspace` läuft durch. Neu darin:
  - `IsoFile`: an vielen Stellen gelesen (Anfang, Sektorgrenze, Ende, über das Ende hinaus),
    gleich dem, was `Iso::read` liefert; mit einem kleinen Image, das der Test selbst baut
    (2048 und 2352 Bytes je Sektor), und mit den echten Images, wenn sie da sind.
  - die Auflösung der Einhängepunkte (Groß- und Kleinschreibung, unbekannte Pfade, Schreiben
    abgelehnt).
  - `CreateMutexA` löscht den Fehlercode; `GetDeviceCaps` nach `SetDisplayMode` mit 8 Bit.
  - das Ergänzen der `ADVENT.INI` (neu angelegt; vorhandene mit eigenen Werten behalten).
- `granny.exe --shot=...` zeigt das erste Bild des Spiels; im Log steht kein Lesen aus einer
  Datei außerhalb von Spielordner und Images.
- Ein Lauf mit `--trace-api`, in dem das Spiel eine Szene von einer anderen CD öffnet (falls
  das bis zum ersten Bild schon vorkommt; sonst in `PLAN.md` als offen vermerkt).
- `PLAN.md` und `CLAUDE.md` sind auf dem Stand.

## Eigene Festlegungen (nicht vom Nutzer entschieden, bitte prüfen)

- Weg A (`MultiRes`) statt eines Laufwerks, das die CD selbst wechselt.
- Der Spielordner bleibt flach; die Anordnung `program` und `DATA` gibt es nur aus Sicht des
  Spiels. Die Alternative wäre, wie der Installer in zwei Unterordner zu installieren (dann
  müsste Stufe 1 neu installieren, und `compiled.bin`, `registry.txt` lägen daneben).
- `ADVENT.INI` gehört zu den Dateien des Spielers im Spielordner (Einstellungen), wird also
  bei einer neuen Installation nicht überschrieben.
- Der Ordner `RES` existiert nur als Name; er wird nirgends angelegt.

## Dem Bauenden überlassen

- Name und genaue Form der Einhängetabelle (`Game::mounts` oder Felder in `Identity`).
- Puffergröße und Zwischenspeicher in `IsoFile` (erst messen: GUIDE 8a).
- Reihenfolge, in der die fehlenden Importe gebaut werden.

## Spätere Stufen (je ein eigener Entwurf)

3. Ton und Sprache. 4. Besser als das Original (Skalierung, Bildrate, Fenster und Vollbild,
Spielstände, Launcher auf Deutsch im Aussehen des Spiels).
