# Andere Sprachen (Plan)

Entwurf: `docs/superpowers/specs/2026-12-25-andere-sprachen-design.md` (freigegeben
2026-12-25). Jeder Schritt endet mit einer Prüfung (Test oder Bildschirmfoto) und einem
lokalen Commit. Ausführung direkt in der Sitzung.

Für alle Schritte: keine Umgebungsvariablen, nichts aus der EXE ins Repository außer
Adressen, die deutsche Ausgabe läuft nach jedem Schritt weiter.

## 1. Die englische EXE

- [x] `data/map-en111.txt` aus `rtools vermatch <deutsche EXE> <englische EXE> --seeds
      <Adressen aus hooks.rs> --pairs data/pairs-en111.txt` (3933 Paare, 60 geändert);
      `vermatch --pairs` sucht die Paare jetzt in beiden EXEn (nur über Zeiger erreichte
      Funktionen). `VERSIONS`
      bekommt `EN 1.11E` (SHA-256 `f4e2b66cd2ac09b55c22a80ec4af3bc7e3766004430ea4e4c7c12d75f8cc2c33`).
- [x] (alle acht Funktionen "same", alle Daten gefunden) Jede Adresse aus `src/hooks.rs` (Funktionen und Daten) in der englischen EXE
      nachgesehen (`rtools dis`, `rtools vermap --check`): dieselbe Funktion, dieselben
      Daten. Geänderte Funktionen gelesen. Ergebnis in `data/symbols.txt` / PLAN.md.

## 2. Ausgaben im Framework

- [x] (dazu `title`, `versions`) `win32::game::Edition { name, discs, cd_dir }`, `Identity::editions` ersetzt `discs`;
      `Identity::z_archive` relativ zu `cd_dir` (`"DATA.Z"`).
- [x] (heißen `disc_of`, `disc_named`, `edition`, `set_edition`, `installed_edition` nach
      der EXE statt `LANGUAGE.ID`) `setup::edition_of(image) -> Option<&'static Edition>` (nach dem Label),
      `setup::edition()` (die der gespeicherten CD 1, sonst die erste),
      `setup::installed_edition(game_dir)` (`LANGUAGE.ID`). `find_discs`, `saved_discs`,
      `is_disc`, `vfs::discs` und der Launcher nehmen nur Images der Ausgabe von CD 1.
      Tests mit gebauten Images: englischer Satz gefunden, gemischter Satz füllt nur die
      Plätze der Ausgabe von CD 1, `.iso` neben `.cue`.
- [x] `Target::Disc`-Pfade, `ini` und `z_archive` über `cd_dir` der Ausgabe.

## 3. Wechsel der Sprache

- [x] (`setup::change_edition`; der Ordner heißt `aside-<Ausgabe>` und nimmt alle Dateien
      der alten Ausgabe auf, damit nichts gelöscht wird und nichts liegen bleibt)
      Start (Launcher und `granny` allein): `LANGUAGE.ID` passt nicht zu CD 1 → Stände
      (`Identity::game_files`) nach `saves-<Ausgabe>\`, Dateien aus `DATA.Z` neu,
      `compiled.bin` weg, Stände der neuen Ausgabe zurück. Test mit gebauten Archiven:
      nichts geht verloren, hin und zurück.
- [x] (gebaut; von Hand nicht geklickt) Launcher: ein Image einer anderen Ausgabe als CD 1 gewählt → alle Plätze neu.

## 4. Texte

- [x] `Game::text`: Deutsch nur bei der deutschen Ausgabe; der Launcher zeigt bei der
      englischen "Dementia". Bildschirmfotos des Launchers in beiden Sprachen.

## 5. Prüfen und Nachführen

- [x] `tests/install.rs` mit `game_images/English` (Labels, elf Dateien, `ADVENT.IDX` je CD).
- [x] (Laden englisch nicht; dazu: das Debug-Protokoll `ADVENT.OUT` der englischen EXE
      abgestellt, `code_patches`) Geskriptete Läufe englisch: Menü, neue Partie, Küche, Speichern/Laden, Ziehen, F10;
      danach deutsch dasselbe kurz (nichts gebrochen), dazwischen der Wechsel mit Ständen.
- [x] CLAUDE.md, PLAN.md. [x] recomp_kit (lokal committet, nicht gepusht).

## Worauf zu achten ist

- Image der anderen Ausgabe liegt im Nachbarordner (wie `game_images/German` und `English`):
  die Suche darf es nicht nehmen.
- `launcher.cfg` zeigt auf Images, die es nicht mehr gibt: kein Wechsel, keine Stände bewegt.
- Wechsel bricht mitten ab (Archiv unlesbar): die Stände liegen an genau einem Ort.
- Ein Stand gleichen Namens in beiden Sprachen: keiner überschreibt den anderen.
- `LANGUAGE.ID` fehlt (alte Installation): gilt als die Ausgabe, deren EXE da liegt (SHA).
