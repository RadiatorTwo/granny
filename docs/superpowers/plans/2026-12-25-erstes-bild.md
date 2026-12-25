# Granny Stufe 2: bis zum ersten Bild — Umsetzungsplan

**Goal:** `granny.exe` zeigt das erste Bild des Spiels; die Szenen kommen direkt aus den fünf
CD-Images, ohne CD-Wechsel.

**Architecture:** Das Spiel läuft in seinem eigenen Festplattenmodus (`[Dev] MultiRes=1`).
Die Dateischicht von `win32` bekommt Einhängepunkte (`platform/vfs.rs`): ein Pfad des Spiels
zeigt auf den Spielordner oder auf eine Datei in einem Image. `iso.rs` liest Dateien im Image
an beliebiger Stelle (`IsoFile`). Die `ADVENT.INI` entsteht beim Start im Spielprojekt.

**Spec:** `docs/superpowers/specs/2026-12-25-erstes-bild-design.md` (freigegeben 2026-12-25).

## Global Constraints

- Wie in Stufe 1: nichts aus dem Spiel in Git, keine Umgebungsvariablen, die Images werden nie
  verändert, `cargo fmt` nie ausführen, Code und Kommentare Englisch, Commits nur lokal und
  ohne KI-Zeile, das Kit `C:\!Code2\recomp_kit` wird nur gelesen.
- Spiele ohne Einhängepunkte verhalten sich wie bisher (`Game::mounts` ist leer vorbelegt).
- Tests mit echtem Material kehren mit einer Notiz zurück, wenn `game_images/` fehlt.
- Kein Import als leere Hülle, außer mit Kommentar, warum das dem Spiel gleich ist.

## Review Focus

1. `IsoFile` an Sektorgrenzen und am Dateiende; Lesen über das Ende liefert 0 Bytes, kein Fehler.
2. Zwei Threads lesen dieselbe Image-Datei über verschiedene Griffe: jeder hat seine eigene
   Stelle (eigener Dateigriff je `IsoFile`, kein geteilter Zeiger).
3. Ein Pfad des Spiels mit `..`, anderer Schreibung oder `/` statt `\` trifft denselben
   Einhängepunkt oder keinen, nie eine Datei außerhalb von Spielordner und Images.
4. Schreiben auf eine Image-Datei: abgelehnt, das Image bleibt unberührt.
5. Ein fehlendes Image: das Spiel startet, das Log nennt das Image.

## Dateien

| Datei | Aufgabe |
|---|---|
| `crates/win32/src/iso.rs` | `IsoFile` (`Read` + `Seek`), `Iso::open_file` |
| `crates/win32/src/platform/vfs.rs` (neu) | Einhängepunkte, Auflösung, `GuestFile` (echt oder Image) |
| `crates/win32/src/game.rs` | `Game::mounts` |
| `crates/win32/src/platform/kernel32.rs` | Dateifunktionen über `vfs`; `CreateMutexA` (erledigt) |
| `crates/win32/src/platform/gdi32.rs`, `ddraw.rs` | `GetDeviceCaps` nach dem Bildmodus |
| `src/lib.rs`, `src/ini.rs` (neu) | Einhängepunkte von Granny, `install_dir`, `ADVENT.INI` |
| `tests/` (Spiel-Crate) | Tests am echten Material |

---

### Task 1: `IsoFile`

- [ ] `Iso` merkt sich seinen Pfad. `Iso::open_file(&Entry) -> io::Result<IsoFile>`: eigener
      Dateigriff, Liste der Abschnitte (Sektor, Bytes; bei ISO 9660 einer, bei UDF mehrere),
      Größe, Stelle. `Read` liest über Sektorgrenzen (bei 2352/2448 Bytes je Sektor nur die
      2048 Nutzbytes), `Seek` mit Start, Current, End.
- [ ] Test: ein Image, das der Test baut (2048 und 2352 Bytes je Sektor, eine Datei über
      mehrere Sektoren): an vielen Stellen gelesen gleich `Iso::read`; über das Ende hinaus.
- [ ] Test am echten Material: `GERMAN/ADVENT.IDX` von CD 1 ganz und in Stücken.

### Task 2: Einhängepunkte und `GuestFile`

- [ ] `Game::mounts() -> Vec<Mount>`; `Mount { guest, to: GameDir | Disc(n, Pfad im Image) }`.
      Ein Einhängepunkt ist eine Datei oder ein Ordner (dann gilt er für alles darunter).
- [ ] `vfs::resolve(Pfad) -> Host(PathBuf) | Image(n, Pfad)`: relative Pfade ab dem aktuellen
      Verzeichnis (`install_dir`), `.` und `..` aufgelöst, ohne Rücksicht auf Schreibung; ohne
      Treffer wie bisher `host_path`.
- [ ] `GuestFile`: echte Datei oder `IsoFile`, mit Lesen, Stelle, Größe; Schreiben und
      Verlängern einer Image-Datei scheitern. `Obj::File`, `Obj::Mapping` und `VIEWS` tragen
      `GuestFile`.
- [ ] Die Images: beim ersten Zugriff aus `setup::saved_discs` geöffnet; fehlt eines, eine
      Zeile im Log mit seiner Nummer und dem Namen der CD.
- [ ] `CreateFileA`, `GetFileAttributesA`, `FindFirstFileA` (ohne Platzhalter und mit:
      eingehängte Dateien eines Ordners erscheinen in der Liste), `GetFileSize` über `vfs`.
- [ ] Tests: Auflösung (Schreibung, `..`, `/`, kein Treffer), Schreiben abgelehnt.

### Task 3: Granny: Ordner und `ADVENT.INI`

- [ ] `install_dir` = `C:\Program Files\Granny\program`; Einhängepunkte laut Entwurf
      (`DATA\`, `RES\ADVENT.cd<n>.RES` und `.IDX`).
- [ ] `src/ini.rs`: `advent_ini(vorhanden: Option<&str>, von_cd: &str) -> String` (reine
      Funktion): legt an oder trägt die sechs `[Dev]`-Zeilen nach, alles andere bleibt.
      `on_start` ruft sie und schreibt die Datei nur, wenn sich etwas ändert.
- [ ] Tests: neu angelegt; vorhandene mit eigenen Werten; vorhandener `[Dev]`-Abschnitt mit
      falschem `MultiRes`; Zeilenenden bleiben CRLF.
- [ ] Die `ADVENT.INI` von Hand aus dem Versuch löschen und prüfen, dass der Start sie anlegt.

### Task 4: Bildschirm mit 256 Farben

- [ ] `GetDeviceCaps` fragt `ddraw` nach dem gesetzten Modus: bei 8 Bit `BITSPIXEL` 8,
      `SIZEPALETTE` 256, `NUMRESERVED` 20, `NUMCOLORS` 20, `RASTERCAPS` mit `RC_PALETTE`,
      `HORZRES`/`VERTRES` die des Modus. Test dazu.

### Task 5: Halt für Halt bis zum Bild

- [ ] Schleife: `granny.exe --trace-api`, letzten Aufruf und Ausnahme finden, im Code des
      Spiels nachlesen (`rtools dis`), beheben, Test für jede allgemeine Korrektur.
- [ ] Dateien, die das Spiel im Datenpfad sucht und die nur auf der CD liegen: einhängen.
- [ ] Fehlende Importe bauen, sobald das Spiel sie ruft.
- [ ] `--shot`: das erste Bild; das Foto ansehen (richtige Farben, ganzes Bild).
- [ ] Blitzt "CD wechseln" auf: Hook für `bunch_replace_disk`.

### Task 6: Übergabe

- [ ] `cargo test --workspace`; `PLAN.md` (wo das Spiel steht, was gelernt wurde),
      `CLAUDE.md` (neue Fakten, neue Teile des Frameworks), `data/symbols.txt` (Funktionen und
      Daten, die gelesen wurden). Commit.
