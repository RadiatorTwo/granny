# Andere Sprachen: die englische Ausgabe "Dementia" (Entwurf)

Stand 2026-12-25. Vom Nutzer freigegeben (2026-12-25) und gebaut. Abweichung beim Bauen: der
Ordner heißt `aside-<Sprache>` und nimmt alle Dateien der abgelösten Ausgabe auf, nicht nur
die Stände (so wird nichts gelöscht). Plan: `docs/superpowers/plans/2026-12-25-andere-sprachen.md`.

## Wozu

Der Port läuft bisher nur mit der deutschen Ausgabe. Er soll mit jeder Ausgabe laufen, die
der Spieler besitzt; die erste weitere ist die englische (fünf ISO-Images in
`game_images\English`). Entscheidung des Nutzers (2026-12-25): **entweder oder**, wie bei den
anderen Spielen. Es liegt ein Satz Images vor, eine Sprache ist installiert.

## Was die englische Ausgabe unterscheidet

| | Deutsch | Englisch |
|---|---|---|
| Titel | Granny | Dementia |
| CD-Labels | `GRANNY1`..`GRANNY5` | `DEMENTIA1`..`DEMENTIA5` |
| Ordner auf der CD | `GERMAN` (`GERMAN.ID`: `SubDir=German`) | `ENGLISH` (`ENGLISH.ID`: `SubDir=English`) |
| `CRUX.EXE` | 1.10G, 1 036 288 Bytes, 4988 Funktionen | 1.11E, 1 040 896 Bytes, 5446 Funktionen, SHA-256 `f4e2b66c...` |
| `DATA.Z` | 9 Dateien | dazu `data/CHANGECD.PAL`, `data/CHANGECD.SMA` |
| `LANGUAGE.ID` (installiert) | `German` | `English` |
| Image-Format | .cue + .bin (roh) | .iso |

`rtools missing` auf der englischen EXE: keine nicht unterstützte Instruktion.
`rtools vermatch`: 3887 Funktionen gepaart, 3797 gleich, 90 geändert.

## Ziele

- Englische Images im Launcher wählen, installieren, spielen: Logos, Menü, neue Partie,
  Speichern und Laden, die Linie beim Ziehen (Hook), F10-Menü.
- Die deutsche Ausgabe läuft unverändert weiter.
- Eine dritte Sprache braucht später nur: einen Eintrag in `VERSIONS` mit Adresskarte, einen
  Eintrag in der Liste der Ausgaben, bei Bedarf Texte.

Nicht-Ziele: zwei Sprachen nebeneinander; Übersetzen des Spiels selbst; Ausgaben, deren EXE
wir nicht kennen (die meldet der Start wie bisher als unbekannte Version).

Auf keinen Fall: Spielstände der einen Sprache gehen beim Wechsel verloren oder werden von
der anderen EXE geladen.

## Wege

1. **Liste der Ausgaben in `Identity` (gewählt).** `Identity` nennt je Ausgabe Labels und
   CD-Ordner. Welche gilt, sagen die Images (vor der Installation) und `LANGUAGE.ID` (danach).
   Passt zum Kit, klein, eindeutige Fehlermeldungen ("CD 3 gehört zur deutschen Ausgabe").
2. Ganz ohne Liste: Ordner aus `*.ID` auf der CD, CD-Nummer aus `DISK.n`. Braucht keine
   Labels, aber die EXE muss ohnehin bekannt sein; eine unbekannte Ausgabe käme bis zur
   Installation und scheiterte erst dann. Verworfen.
3. Ein eigenes Programm je Sprache (Cargo-Feature). Zwei Downloads für dasselbe Spiel.
   Verworfen.

## Entwurf

**EXE.** `VERSIONS` bekommt `EN 1.11E` mit der Karte `data/en_1.11e.map` (Ausgabe von
`rtools vermatch`, nur Adressen: darf ins Repository). Jede Adresse aus `src/hooks.rs` (6
Funktionen, 9 Daten) wird in der englischen EXE nachgesehen (`rtools dis`): gleiche Funktion,
gleiche Daten. Eine der 90 geänderten Funktionen unter den Hooks wird gelesen, nicht
angenommen.

**Ausgaben (Framework, allgemein).** `Identity::discs` wird zu einer Liste von Ausgaben:

```rust
pub struct Edition { name: &'static str, discs: &'static [&'static str], cd_dir: &'static str }
editions: &[
    Edition { name: "German",  discs: &["GRANNY1", ..],   cd_dir: "GERMAN" },
    Edition { name: "English", discs: &["DEMENTIA1", ..], cd_dir: "ENGLISH" },
]
```

- `z_archive` wird relativ zum CD-Ordner (`DATA.Z`), ebenso die Mounts (`ADVENT.RES`,
  `ADVENT.IDX`, `ADVENT.000`, `ADVENT.RTS`, `SENTENCE.BIN`) und `ADVENT.INI` für `src/ini.rs`.
- `setup::find_discs`, `saved_discs`, `is_disc`, `vfs::discs`: die Ausgabe ist die, zu der
  CD 1 gehört; nur Images dieser Ausgabe füllen die fünf Plätze.
- Die laufende Ausgabe: `LANGUAGE.ID` im Spielordner, mit den gespeicherten Images verglichen.

**Wechsel der Sprache.** Der Spieler wählt im Launcher ein Image der anderen Ausgabe. Dann:

1. Die fünf Plätze werden geleert und aus der Umgebung des gewählten Images neu gefüllt.
2. Beim nächsten Start (Launcher oder `granny` allein) passt `LANGUAGE.ID` nicht zu CD 1: die
   Dateien aus `DATA.Z` werden neu installiert, `compiled.bin` verworfen.
3. Spielstände (`*.SAV`, `*.$ST`) wandern vorher nach `saves-<Sprache>\` im Spielordner und
   die der neuen Sprache von dort zurück. Mein Vorschlag; ob Stände zwischen 1.10G und 1.11E
   passen, ist nicht geprüft, und sie tragen deutsche bzw. englische Namen.

**Texte des Ports.** `Game::text` gibt Deutsch nur bei der deutschen Ausgabe, sonst das
englische Original. Vor der ersten Installation richtet sich der Launcher nach den gewählten
Images, ohne Images nach Deutsch. Der Name des Ports bleibt "Granny" (Programm, Ordner,
Registry); der Launcher zeigt bei der englischen Ausgabe "Dementia" als Titel.

**ISO.** `images_in` kennt `.iso` schon; geprüft wird es mit den echten Images.

**Tests.** `tests/install.rs`: dieselben Prüfungen mit `game_images/English` (Labels, die elf
Dateien, `ENGLISH/ADVENT.IDX` je CD verschieden), ein gemischter Satz wird abgelehnt, der
Wechsel räumt die Stände weg und holt sie zurück (gebaute Images). Geskriptete Läufe in
beiden Sprachen mit Screenshots: Menü, Küche, Speichern/Laden, Ziehen.

**Danach.** CLAUDE.md und PLAN.md nachführen; die Framework-Änderung ins recomp_kit nach
Rückfrage.

## Dem Bauenden überlassen

Namen im Code, die genaue Form der Fehlermeldungen, ob `Edition::name` zugleich der Inhalt von
`LANGUAGE.ID` ist (so vorgesehen).
