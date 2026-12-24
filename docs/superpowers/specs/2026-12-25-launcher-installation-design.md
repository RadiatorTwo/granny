# Granny: Projektstart, Launcher und Installation (Stufe 1)

Stand: 2026-12-25. Status: Entwurf, wartet auf Freigabe.

## Absicht

"Granny - Die Oma im Schleudertrauma" (1997, 5 CDs, 2D-Adventure) soll auf heutigen Systemen
laufen und dabei modernisiert werden. Die Methode ist dieselbe wie bei den bisherigen Ports:
die EXE des Spielers wird mit iced-x86 gelesen und mit Cranelift neu übersetzt, Windows und
DirectX sind in Rust nachgebaut. Diese Stufe liefert nur den Anfang: das Projekt und einen
Launcher, der das Spiel aus dem Image von CD 1 installiert.

## Was untersucht wurde (Fakten)

- Jede CD ist ein `.cue` + `.bin` unter `game_images/CD1` bis `CD5`. Datenträgernamen
  `GRANNY1` bis `GRANNY5`. `iso.rs` aus recomp_kit liest alle fünf `.bin` ohne Änderung.
- Inhalt jeder CD: `AUTORUN.*`, `GERMAN.ID`, `GRANNY.ICO` und der Ordner `GERMAN` mit
  `ADVENT.RES` (550 bis 630 MB), `ADVENT.IDX`, `ADVENT.RTS`, `ADVENT.INI`, `ADVENT.000`,
  `SENTENCE.BIN`, `DISK.n`, `VERSION.INF` (1.10G). Keine Audio-Tracks.
- Nur CD 1 hat den Installer: InstallShield 3 (`SETUP.EXE`, `SETUP.INS`, `DATA.Z`).
  `DATA.Z` enthält 9 Dateien in 3 Ordnern:
  - (Wurzel) `VERSION.INF`
  - `data`: `DISK.1` bis `DISK.5` (Textlisten, welche Szenen auf welcher CD liegen)
  - `program`: `CRUX.EXE` (1 036 288 Bytes), `ERRORS.TXT`, `LANGUAGE.ID`
- Die Dateien in `DATA.Z` sind mit PKWARE DCL "implode" gepackt. Ein Python-Testskript hat
  alle 9 korrekt entpackt (Größen stimmen, `CRUX.EXE` ist eine gültige PE-Datei).
- `CRUX.EXE` ist ein 32-Bit-Windows-Programm. Importe: KERNEL32, USER32, GDI32, comdlg32,
  ADVAPI32, WINMM, COMCTL32, DDRAW (`DirectDrawCreate`), DSOUND (`DirectSoundCreate`).
  `rtools missing`: 4988 Funktionen, 0 nicht unterstützte Anweisungen.
- Die EXE kennt Dateinamen wie `%sADVENT.CD%d.RES`, `%s%s.cd%d.IDX`, `ResPath%d`,
  `%sDISK.%d`, `%sBUNCH.INI`, `%sRESCUE.SAV`, `*.sav`. Sie fragt `GetLogicalDrives` und
  `GetDriveTypeA` ab (CD-Suche). Wie sie die CDs genau findet, ist noch nicht untersucht.
- recomp_kit kennt bisher: ein einzelnes Image je Spiel; InstallShield nur im neueren
  Kabinett-Format (`iscab.rs`), nicht `DATA.Z`.

## Ziele dieser Stufe

1. Ein Spielprojekt in `C:\!Code2\granny` aus `recomp_kit/template` mit eigener Kopie der
   Crates (wie bei den anderen Ports). `game_images/` bleibt, wo es ist.
2. Der Launcher installiert das Spiel aus dem Image von CD 1: die 9 Dateien aus `DATA.Z` nach
   `game_files/`. Die EXE wird per SHA-256 als Version 1.10G (deutsch) erkannt.
3. Der Launcher kennt alle fünf Images, findet sie selbst und merkt sie sich. Die großen
   Daten werden nicht kopiert (Variante A, siehe unten).
4. `granny.exe` (das Spielprogramm) startet, übersetzt `CRUX.EXE` und beginnt sie auszuführen.
   Wie weit sie kommt, wird in `PLAN.md` als Ausgangspunkt der nächsten Stufe festgehalten.

## Nicht-Ziele dieser Stufe

- Das Spiel muss noch kein Bild zeigen und nicht spielbar sein.
- Das Lesen der Spieldaten aus den Images während des Spiels (der unsichtbare "CD-Wechsel").
- Ton, Sprache, Modernisierung (Skalierung, Bildrate, Speicherstände).
- Echte CDs im Laufwerk für alle fünf Discs. Nur Images. (Die Installation von einer echten
  CD 1 bleibt, soweit das Kit sie ohnehin kann, wird hier aber nicht geprüft.)
- Ein eigenes Aussehen des Launchers (bleibt zunächst das schlichte des Kits).

## Was nie passieren darf

- Die Images werden nie verändert, verschoben oder gelöscht. Der Launcher löscht nichts.
- Nichts aus dem Spiel (Images, `game_files/`, entpackte Dateien) kommt in Git.
- Keine Umgebungsvariablen (Regel aus recomp_kit): Schalter sind Kommandozeilen-Argumente.
- `cargo fmt` wird nicht ausgeführt.

## Wege, die zur Wahl standen

- **A (gewählt vom Nutzer): Daten bleiben in den Images.** Installiert werden nur die
  Programmdateien aus `DATA.Z`. Der Launcher merkt sich die fünf Images; das Spiel liest
  später direkt daraus. Keine 3 GB Kopie, Images bleiben unberührt. Preis: das Spiel braucht
  die Images dauerhaft, und die Dateischicht muss später Dateien aus Images liefern können.
- **B: alle fünf `ADVENT.RES` auf die Platte kopieren.** Einfacher für die spätere
  Dateischicht, aber 3 GB doppelt und eine lange Installation.
- **C: den Original-Installer (`SETUP.EXE`) ausführen lassen.** Verworfen: ein zweites
  Programm zu übersetzen, nur um 9 Dateien zu entpacken, lohnt nicht.

## Der Entwurf

### 1. Projekt

- `recomp_kit/tools/new-game.ps1` verlangt einen Zielordner, den es noch nicht gibt. Deshalb:
  in einen Nachbarordner erzeugen (Name `granny`, Titel "Granny"), dann den Inhalt nach
  `C:\!Code2\granny` verschieben. Ergebnis: Crate `granny`, Programme `granny.exe` und
  `granny-launcher.exe`.
- `.gitignore`: `game_images/`, `game_files/`, `target/`. Dann `git init` (noch kein Commit
  ohne Auftrag des Nutzers).
- `CLAUDE.md` und `PLAN.md` aus der Vorlage, mit den Fakten von oben gefüllt. `PLAN.md`
  nennt die späteren Stufen (siehe Ende).
- `Identity` in `src/lib.rs`: Titel "Granny", `exe: "CRUX.EXE"`, eine Version (SHA-256 der
  entpackten EXE, Name "DE 1.10G"), `folder: "Granny"`, `cd: Some(("GRANNY1", ...))`.
  Registry-Schlüssel und `install_dir`: aus `SETUP.INS` und der EXE ablesen, soweit lesbar;
  sonst ein begründeter Platzhalter mit TODO in `PLAN.md`.

### 2. InstallShield-3-Archiv lesen (`crates/win32/src/isz.rs`, neu)

Eigener Rust-Code, keine neue Abhängigkeit:

- `explode(packed) -> Result<Vec<u8>, String>`: PKWARE DCL entpacken (Kopf: Literal-Art und
  Wörterbuchgröße; Längen- und Abstandscodes, Ende bei Länge 519).
- `Archive::parse(bytes)`: Kopf (Magie `13 5D 65 8C`, Dateizahl bei 0x0C, Verzeichnis-Offset
  bei 0x29, Ordnerzahl bei 0x31), dann Ordner- und Dateieinträge (Name, Ordner, gepackte und
  entpackte Größe, Offset).
- `Archive::unpack(&File)`: eine Datei entpacken, Größe gegen den Eintrag prüfen.
- Die Vorlage für beides ist das geprüfte Python-Skript dieser Untersuchung:
  `docs/superpowers/specs/isz_reference.py` (Code-Tabellen, Feld-Offsets der Ordner- und
  Dateieinträge). Aufruf: `python -I isz_reference.py DATA.Z [zielordner]`.
- `rtools isz <DATA.Z> [--extract <ordner>]`: Inhalt zeigen oder entpacken.

Tests: `explode` gegen das bekannte Beispiel aus zlibs `blast.c`
(`00 04 82 24 25 8f 80 7f` ergibt `AIAIAIAIAIAIA`); `Archive::parse` gegen ein im Test
zusammengebautes kleines Archiv; dazu ein Test mit dem echten `DATA.Z`, der übersprungen
wird, wenn `game_images/` fehlt (prüft Dateiliste und SHA-256 der EXE).

### 3. Installation (`crates/win32/src/setup.rs`)

- `Identity` bekommt ein neues Feld für "das Spiel liegt auf der CD in einem
  InstallShield-3-Archiv": Pfad des Archivs auf der CD (`GERMAN/DATA.Z`). Andere Spiele
  setzen es auf `None`; das bisherige Verhalten bleibt unverändert.
- Ist das Feld gesetzt und noch keine bekannte EXE installiert: `DATA.Z` aus dem Image lesen
  und alle 9 Dateien **flach** nach `game_files/Granny/` entpacken (ohne die Ordner `data`
  und `program` des Archivs; die Namen überschneiden sich nicht). So liegt `CRUX.EXE` dort,
  wo `setup` die EXE sucht, und `DISK.n` neben ihr, wie es die Namen in der EXE
  (`%sDISK.%d`) nahelegen. Wie beim Kabinett-Weg: erst unter einem `.part`-Namen schreiben,
  die EXE zuletzt, damit ein Abbruch keine halbe Installation hinterlässt.
- Falls das Spiel die Dateien später doch woanders erwartet, korrigiert das die nächste
  Stufe; als offener Punkt in `PLAN.md` zu nennen.

### 4. Fünf Images

- Das Spiel nennt seine Discs: neues Feld in `Identity`, die Datenträgernamen in Reihenfolge
  (`GRANNY1` ... `GRANNY5`). Leer bei Spielen mit einer CD.
- `iso.rs` gibt den Datenträgernamen eines Images zurück (neue kleine Funktion).
- `setup::find_discs(first_image) -> Vec<Option<PathBuf>>`: sucht Images (`.cue`, `.bin`,
  `.iso`, `.img`, `.mdf`) im Ordner des ersten Images, im Ordner darüber und in dessen
  Unterordnern (so passt die Ablage `game_images/CD1` ... `CD5`), und ordnet sie nach
  Datenträgernamen zu. Eine `.cue` und ihre `.bin` zählen als ein Image.
- `launcher.cfg` merkt sich alle fünf Pfade. Das Spielprogramm kann sie über eine Funktion
  in `setup` lesen (die nächste Stufe braucht sie).

### 5. Launcher (`crates/launcher`)

Für Spiele mit mehreren Discs zeigt die Installationsseite statt einer Zeile eine Liste:

```text
CD 1  ✓  ...\CD1\Granny ... (Disc 1).cue      [Image...]
CD 2  ✓  ...\CD2\Granny ... (Disc 2).cue      [Image...]
CD 3  ✓  ...
CD 4  –  nicht gefunden                        [Image...]
CD 5  ✓  ...
```

- Der Spieler wählt das Image von CD 1 (oder der Launcher findet es wie bisher neben sich
  oder in `game_files`); die übrigen werden automatisch gesucht. Jede Zeile lässt sich von
  Hand setzen. Ein gewähltes Image mit falschem Datenträgernamen wird abgelehnt, mit Meldung.
- "Play" installiert beim ersten Mal (wie bisher) und startet dann `granny.exe`. Fehlt ein
  Image, startet es nicht und sagt, welche CD fehlt.
- Spiele mit einer CD sehen den Launcher unverändert.

### 6. Erster Start des Spielprogramms

`granny.exe` findet die installierte EXE, prüft die Version, übersetzt sie (mit Cache) und
führt sie aus. Erwartet wird, dass sie früh an etwas Fehlendem stehen bleibt (eine
Windows-Funktion, die CD-Suche). Diese Stelle wird mit der Logausgabe in `PLAN.md`
eingetragen. Nichts davon wird in dieser Stufe behoben.

## Prüfung (wann die Stufe fertig ist)

- `cargo test --release --workspace` grün, einschließlich der neuen Tests.
- `cargo check --release` im Launcher grün; Launcher und Spiel bauen im Release.
- Am echten Material: Launcher starten, nur CD 1 wählen. Alle fünf Images erscheinen mit
  Haken; nach "Play" liegen die 9 Dateien flach in `game_files/Granny/`, die SHA-256 der EXE
  stimmt, die `.bin`-Dateien sind unverändert (Größe und Änderungsdatum wie vorher).
- Ein Image wegnehmen (Pfad von Hand auf leer): "Play" verweigert mit klarer Meldung.
- `granny.exe` läuft bis in den Code der EXE; die Abbruchstelle steht in `PLAN.md`.

## Eigene Festlegungen (nicht vom Nutzer entschieden, bitte prüfen)

- Namen: Crate und Programm `granny`, Spielordner `game_files/Granny`.
- Die Texte des Launchers bleiben vorerst englisch wie im Kit; Deutsch und ein eigenes
  Aussehen kommen mit einer späteren Stufe.
- Alles Neue (Archivleser, mehrere Discs) entsteht in der Kopie der Crates in diesem
  Projekt, allgemein gehalten, so dass es später ins Kit zurückfließen kann. Das Kit selbst
  wird in dieser Stufe nicht angefasst.
- Die Design-Datei wird nicht committet, solange kein Auftrag dazu da ist.

## Dem Bauenden überlassen

- Der genaue Name und Typ der neuen `Identity`-Felder und die Aufteilung der Funktionen.
- Die Darstellung der Disc-Liste im Launcher im Rahmen der Skizze.
- Das Format der fünf Pfade in `launcher.cfg`.

## Spätere Stufen (je ein eigener Entwurf)

2. Das Spiel startet bis zum ersten Bild: fehlende Windows-Funktionen, DirectDraw in 2D,
   Dateien aus den Images ohne sichtbaren CD-Wechsel.
3. Ton und Sprache.
4. Modernisierung: scharfe Skalierung auf heutige Auflösungen, Bildrate, Fenster und
   Vollbild, Speicherstände, deutscher Launcher im Aussehen des Spiels.
