# Granny Stufe 1: Projekt, Launcher, Installation — Umsetzungsplan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ein Spielprojekt in `C:\!Code2\granny`, dessen Launcher das Spiel aus dem Image von CD 1 installiert, alle fünf Images kennt und `granny.exe` startet.

**Architecture:** Das Projekt entsteht aus `recomp_kit/template` mit eigener Kopie der Crates. Neu in der Kopie: ein Leser für InstallShield-3-Archive (`isz.rs`), zwei `Identity`-Felder (Archiv auf der CD, Namen der Discs), in `setup.rs` die Installation aus dem Archiv und die Suche der Discs, im Launcher eine Disc-Liste. Die großen Spieldaten bleiben in den Images.

**Tech Stack:** Rust (Edition und Abhängigkeiten wie im Kit), egui/eframe (Launcher), sha2. Keine neue Abhängigkeit.

**Spec:** `docs/superpowers/specs/2026-12-25-launcher-installation-design.md`; Referenzskript `docs/superpowers/specs/isz_reference.py`.

## Global Constraints

- Die Images unter `game_images/` werden nie verändert, verschoben oder gelöscht. Der Launcher löscht nichts.
- Nichts aus dem Spiel kommt in Git: `game_images/`, `game_files/`, entpackte Dateien.
- Keine Umgebungsvariablen. Schalter sind Kommandozeilen-Argumente.
- `cargo fmt` nie ausführen.
- Das Kit `C:\!Code2\recomp_kit` wird nur gelesen. Alle Änderungen in `C:\!Code2\granny\crates\...`.
- Code, Kommentare, `CLAUDE.md`, `PLAN.md`, Launcher-Texte: Englisch, im Stil der vorhandenen Dateien (Doc-Kommentare in ganzen Sätzen).
- Bestehendes Verhalten für Spiele ohne die neuen Felder bleibt unverändert.
- Commits: nur lokal, ohne `Co-Authored-By` oder andere KI-Zeile, und nur wenn der Nutzer Commits freigegeben hat (sonst den Commit-Schritt überspringen und es im Bericht sagen). Kein Push.
- Tests, die echtes Material brauchen, suchen `game_images/` relativ zu `CARGO_MANIFEST_DIR` des Spiel-Crates und kehren mit einer `eprintln!`-Notiz zurück, wenn es fehlt (kein `#[ignore]`, kein Fehlschlag).
- Feste Werte: `CRUX.EXE` SHA-256 `4dd7e01d4751060a938278b5f517b118a34825877aae1e991389a2907a0be5cd`, 1 036 288 Bytes. Disc-Namen `GRANNY1` … `GRANNY5`. Archiv auf CD 1: `GERMAN/DATA.Z`.

## Review Focus

1. Eine `.cue`, deren `.bin` fehlt oder umbenannt ist: klare Meldung mit dem Pfad, kein Absturz (Task 4).
2. `DATA.Z` beschädigt oder abgeschnitten: `Err` mit Meldung, kein `panic`, keine Endlosschleife, keine `CRUX.EXE` im Spielordner (Task 2, Task 3).
3. Abgebrochene Installation (einige Dateien da, EXE fehlt): der nächste Versuch vervollständigt sie (Task 3).
4. Zwei Kopien derselben Disc oder ein fremdes Image im Suchbereich: die erste passende gewinnt, Fremdes wird übergangen (Task 4).
5. Pfade mit `!`, Leerzeichen, Klammern, Umlauten in `launcher.cfg`: kommen unverändert zurück (Task 5).

## Dateien

| Datei | Aufgabe |
|---|---|
| `Cargo.toml`, `src/`, `launcher/`, `crates/`, `CLAUDE.md`, `PLAN.md`, `.gitignore` | aus der Vorlage (Task 1) |
| `src/lib.rs` | `Identity` von Granny |
| `crates/win32/src/isz.rs` (neu) | InstallShield-3-Archiv und PKWARE-DCL-Entpacker |
| `crates/win32/src/game.rs` | zwei neue `Identity`-Felder |
| `crates/win32/src/iso.rs` | Datenträgername |
| `crates/win32/src/setup.rs` | Installation aus dem Archiv, Disc-Suche, gespeicherte Discs |
| `crates/tools/src/main.rs` | `rtools isz` |
| `crates/launcher/src/saves.rs`, `lib.rs` | Disc-Pfade in `launcher.cfg`, Disc-Liste |
| `tests/install.rs` (neu, Spiel-Crate) | Tests am echten Material |

---

### Task 1: Projekt aus der Vorlage

**Files:**
- Create: alles, was `new-game.ps1` erzeugt, in `C:\!Code2\granny`
- Modify: `src/lib.rs`, `.gitignore`, `CLAUDE.md`, `PLAN.md`

**Interfaces:**
- Produces: Crate `granny` mit `granny::GAME` (wie `mygame::GAME` der Vorlage), Programme `granny` und `granny-launcher`.

- [ ] **Step 1: Erzeugen und hineinverschieben**

`new-game.ps1` verlangt ein Ziel, das es nicht gibt:

```powershell
& C:\!Code2\recomp_kit\tools\new-game.ps1 -Name granny -Title "Granny" -Target C:\!Code2\granny_new
Get-ChildItem -Force C:\!Code2\granny_new | Move-Item -Destination C:\!Code2\granny
Remove-Item C:\!Code2\granny_new
```

Vorher prüfen, dass in `C:\!Code2\granny` nur `docs/` und `game_images/` liegen (kein Namenskonflikt). `Remove-Item` ohne `-Recurse`: der Ordner muss leer sein.

- [ ] **Step 2: `.gitignore` und `git init`**

`.gitignore` enthält mindestens `target/`, `game_images/`, `game_files/`, `launcher.cfg`, `*.log` (vorhandene Zeilen der Vorlage behalten). Dann `git init` und mit `git status --short` prüfen, dass nichts aus `game_images/` erscheint.

- [ ] **Step 3: `Identity` in `src/lib.rs`**

Werte: `title: "Granny"`, `exe: "CRUX.EXE"`, `folder: "Granny"`, `log_file: "granny.log"`, eine Version `{ sha256: "4dd7e01d4751060a938278b5f517b118a34825877aae1e991389a2907a0be5cd", name: "DE 1.10G", map: None }`, `cd: Some(("GRANNY1", 0))` (Seriennummer unbekannt: TODO in `PLAN.md`), `cab_left_out: None`, `video_marker: None`, `required: &[]`. `install_dir` und `registry_key`: in `SETUP.INS` und in den Zeichenketten der EXE nachsehen (Referenz: `python -I docs/superpowers/specs/isz_reference.py <DATA.Z> <ordner>` entpackt die EXE; `DATA.Z` und `SETUP.INS` mit `rtools iso <CD1.bin> --extract <ordner>` in einen Ordner außerhalb des Projekts holen). Nicht lesbar: `install_dir: r"C:\Granny"`, `registry_key: r"HKEY_LOCAL_MACHINE\Software\Granny"`, beides als offener Punkt in `PLAN.md`.

- [ ] **Step 4: `CLAUDE.md` und `PLAN.md` füllen**

Die Abschnitte der Vorlage mit den Fakten aus dem Spec, Abschnitt "Was untersucht wurde", und der Liste "Spätere Stufen" füllen. Auf Englisch.

- [ ] **Step 5: Prüfen**

Run: `cargo test --release --workspace` in `C:\!Code2\granny`, dann `cargo check --release --manifest-path launcher/Cargo.toml`
Expected: beides ohne Fehler (die Tests des Kits laufen in der Kopie).

- [ ] **Step 6: Commit** `Project from recomp_kit's template, Granny's identity`

---

### Task 2: InstallShield-3-Archiv (`isz.rs`) und `rtools isz`

**Files:**
- Create: `crates/win32/src/isz.rs`
- Modify: `crates/win32/src/lib.rs` (`pub mod isz;`), `crates/tools/src/main.rs`
- Test: Unit-Tests in `isz.rs`

**Interfaces:**
- Produces:

```rust
/// A file of the archive: its folder ("" for the top, "program"), name and sizes.
pub struct File { pub folder: String, pub name: String, pub size: u32, pub packed: u32, pub offset: u32 }
pub struct Archive { pub files: Vec<File> }
impl Archive {
    pub fn parse(z: &[u8]) -> Result<Archive, String>;
    /// `f`'s contents, checked against its size.
    pub fn unpack(&self, z: &[u8], f: &File) -> Result<Vec<u8>, String>;
}
/// PKWARE DCL "implode" data unpacked; at most `limit` bytes (more is an error).
pub fn explode(packed: &[u8], limit: usize) -> Result<Vec<u8>, String>;
```

Format (alle Werte little-endian; geprüft am echten `DATA.Z` durch `isz_reference.py`, dort stehen auch die drei Code-Tabellen und `BASE`/`EXTRA`):

- Kopf: Magie `13 5D 65 8C` bei 0; `u16` Dateizahl bei 0x0C; `u32` Offset des Verzeichnisses bei 0x29; `u16` Ordnerzahl bei 0x31.
- Verzeichnis: zuerst je Ordner `u16` Dateizahl, `u16` Länge des Eintrags, `u16` Namenslänge, Name ab +6; nächster Eintrag bei + Länge des Eintrags.
- Danach die Dateieinträge in Ordner-Reihenfolge: `u32` Größe bei +3, `u32` gepackte Größe bei +7, `u32` Offset bei +0x0B, `u16` Länge des Eintrags bei +0x17, `u8` Namenslänge bei +0x1D, Name ab +0x1E.
- `explode`: Byte 0 = Literale codiert (1) oder roh (0), Byte 1 = Wörterbuch-Bits (4 bis 6; anderes ist ein Fehler). Bits von unten gelesen; Codes mit invertierten Bits kanonisch decodiert; Länge 519 beendet.

- [ ] **Step 1: Tests schreiben**

```rust
#[test] fn explode_blast_example() {
    // the example of zlib's contrib/blast
    assert_eq!(explode(&[0x00, 0x04, 0x82, 0x24, 0x25, 0x8f, 0x80, 0x7f], 100).unwrap(), b"AIAIAIAIAIAIA");
}
#[test] fn explode_rejects_bad_input() {
    assert!(explode(&[], 100).is_err());
    assert!(explode(&[0x00, 0x09, 0xff], 100).is_err());                      // dictionary bits
    assert!(explode(&[0x00, 0x04, 0x82, 0x24, 0x25], 100).is_err());          // ends early
    assert!(explode(&[0x00, 0x04, 0x82, 0x24, 0x25, 0x8f, 0x80, 0x7f], 5).is_err()); // over the limit
    // a copy from before the start of the output
    assert!(explode(&[0x00, 0x04, 0x03, 0x00, 0x00, 0x00], 100).is_err());
}
#[test] fn parse_built_archive()  // two folders ("", "program"), two files, one of them the blast
                                  // example: names, folders, sizes; unpack gives "AIAIAIAIAIAIA"
#[test] fn parse_rejects_bad_archives() // wrong magic; directory offset past the end; an entry
                                        // whose offset + packed size is past the end: Err, no panic
```

Den letzten `explode`-Fall ggf. so anpassen, dass er wirklich ein Kopieren vor den Anfang auslöst (erstes Bit 1, also ein Längen/Abstand-Paar bei leerer Ausgabe). Das Testarchiv baut eine Hilfsfunktion im Testmodul aus den Feldern oben.

- [ ] **Step 2: Tests laufen lassen**

Run: `cargo test --release -p win32 isz`
Expected: FAIL (Modul fehlt).

- [ ] **Step 3: Implementieren**

Alle Zugriffe über `get(..)` mit Fehlertext, keine Indizierung, die bei schlechten Daten abbricht. Die Ausgabe von `explode` wächst höchstens bis `limit`; `Archive::unpack` gibt `f.size` als Grenze und meldet eine abweichende Länge.

- [ ] **Step 4: Tests laufen lassen**

Run: `cargo test --release -p win32 isz`
Expected: PASS, 4 Tests.

- [ ] **Step 5: `rtools isz <DATA.Z> [--extract <folder>]`**

Neben `iscab` in `crates/tools/src/main.rs`; Zeile je Datei `folder/name size`, mit `--extract` in die Ordner des Archivs entpackt. In die Usage-Zeile und den Kopfkommentar aufnehmen.

Run (DATA.Z vorher außerhalb des Projekts entpackt, siehe Task 1 Step 3): `cargo run --release -p tools -- isz <ordner>\GERMAN\DATA.Z`
Expected: 9 Zeilen, darunter `program/CRUX.EXE 1036288`.

- [ ] **Step 6: Commit** `isz: InstallShield 3 archives (data.z), rtools isz`

---

### Task 3: Installation aus dem Archiv

**Files:**
- Modify: `crates/win32/src/game.rs` (Identity), `crates/win32/src/setup.rs`, `src/lib.rs`, `template`-Reste gibt es im Projekt nicht
- Test: `tests/install.rs`; Unit-Test in `setup.rs`

**Interfaces:**
- Consumes: `isz::Archive::{parse, unpack}`; vorhanden in `setup.rs`: `from_image`, `from_folder`, `install`, `game_exe`, `check`, `named`, `in_folder`, `hex`, `unknown`, `crate::splash::{status, progress}`.
- Produces:

```rust
// game.rs, in Identity, after cab_left_out:
/// the game is on its CD only inside an InstallShield 3 archive: its path on the CD
/// ("GERMAN/DATA.Z"). `setup` installs every file of it into the game folder, without the
/// archive's folders. None: no such archive
pub z_archive: Option<&'static str>,

// setup.rs
/// Every file of the InstallShield 3 archive `z` into `game`, flat; ...
fn from_z(z: &[u8], source: &str, game: &Path) -> Result<(), String>;
```

Granny: `z_archive: Some("GERMAN/DATA.Z")`.

Verhalten von `from_z`: Archiv lesen; die EXE (`id().exe`, Groß/Klein egal) zuerst im Speicher entpacken und ihre SHA-256 gegen `id().versions` prüfen (unbekannt: `Err(unknown(..))`, nichts geschrieben); dann jede andere Datei nach `game/<name>`: schon vorhandene bleiben, sonst unter `<name>.part` schreiben und umbenennen; die EXE zuletzt. Zwei Dateien gleichen Namens in verschiedenen Ordnern des Archivs: `Err` (flach nicht möglich). Fortschritt über `splash::progress` wie in `Copy`.

Einbau: in `from_image` neben dem `cab`-Zweig (keine bekannte EXE lose auf dem Image und `z_archive` gesetzt: Datei über `iso.get` je Pfadteil lesen, `from_z`); in `from_folder` und `install` entsprechend über `in_folder`. Fehlt das Archiv auf dem Image: die vorhandene Meldung "holds no … : is it the … CD?".

- [ ] **Step 1: Tests schreiben**

`tests/install.rs` (Spiel-Crate; `win32::game::set(&granny::GAME)` einmal über `std::sync::Once`; Hilfsfunktion `cd(n) -> Option<PathBuf>` liefert `game_images/CD{n}/…(Disc {n}).cue`, sonst Notiz und `return`; Zielordner ein frischer Ordner unter `std::env::temp_dir()`):

```rust
#[test] fn installs_from_cd1() {
    // before: size and modified time of the .bin
    let exe = win32::setup::install_image(&cue, &root).unwrap();
    assert_eq!(exe, root.join("Granny").join("CRUX.EXE"));
    for n in ["CRUX.EXE","ERRORS.TXT","LANGUAGE.ID","VERSION.INF","DISK.1","DISK.2","DISK.3","DISK.4","DISK.5"] {
        assert!(root.join("Granny").join(n).is_file(), "{n}");
    }
    assert_eq!(std::fs::metadata(&exe).unwrap().len(), 1_036_288);
    assert!(win32::setup::check(&exe).is_ok());
    // no *.part left in the folder; the .bin's size and modified time as before
}
#[test] fn interrupted_install_goes_on() {
    // install, delete CRUX.EXE and DISK.3, write "x" into ERRORS.TXT, install again:
    // CRUX.EXE and DISK.3 are back, ERRORS.TXT is still "x" (files there are kept)
}
#[test] fn cd2_is_not_the_install_disc() {
    let e = win32::setup::install_image(&cd2_cue, &root).unwrap_err();
    assert!(e.contains("CRUX.EXE"), "{e}");
    assert!(!root.join("Granny").join("CRUX.EXE").exists());
}
```

Unit-Test in `setup.rs` (ohne Spielmaterial): `from_z` mit Müll (`b"not an archive"`) gibt `Err` und legt in einem leeren Zielordner keine Datei an.

- [ ] **Step 2: Tests laufen lassen**

Run: `cargo test --release --test install`
Expected: FAIL (`holds no CRUX.EXE`).

- [ ] **Step 3: Feld und `from_z` implementieren**, `z_archive: None` überall ergänzen, wo eine `Identity` gebaut wird (`rg -n "cab_left_out:"` im Projekt).

- [ ] **Step 4: Tests laufen lassen**

Run: `cargo test --release --workspace`
Expected: PASS, auch die drei Tests in `install`.

- [ ] **Step 5: Commit** `setup: a game inside an InstallShield 3 archive (Identity::z_archive)`

---

### Task 4: Fünf Discs finden

**Files:**
- Modify: `crates/win32/src/game.rs`, `crates/win32/src/iso.rs`, `crates/win32/src/setup.rs`, `src/lib.rs`
- Test: Unit-Tests in `iso.rs`, Tests in `tests/install.rs`

**Interfaces:**
- Consumes: `setup::data_track` (vorhanden, privat), `Iso::open`.
- Produces:

```rust
// game.rs, in Identity, after cd:
/// the volume labels of the game's CDs in order, when it has more than one ("GRANNY1", ...);
/// empty: one CD
pub discs: &'static [&'static str],

// iso.rs
impl Iso {
    /// The volume's label (ISO 9660: the primary descriptor's, without the padding; UDF: "").
    pub fn label(&self) -> &str;
}

// setup.rs
/// The label of the CD image `image` (a .cue: of its data track); an error names what is wrong.
pub fn image_label(image: &Path) -> Result<String, String>;
/// The images of `Identity::discs`, in their order, looked for by label around `first`: in its
/// folder, in the folder above and in that one's folders. A .cue stands for its .bin.
pub fn find_discs(first: &Path) -> Vec<Option<PathBuf>>;
/// The file the launcher keeps the images in, next to the program.
pub const DISCS_FILE: &str = "launcher.cfg";
/// The images the launcher saved (its lines `disc1=`...), in `Identity::discs`' order.
pub fn saved_discs(dir: &Path) -> Vec<Option<PathBuf>>;
```

Granny: `discs: &["GRANNY1", "GRANNY2", "GRANNY3", "GRANNY4", "GRANNY5"]`.

Regeln: Vergleich der Namen ohne Groß/Klein. Liegt neben einer `.bin` eine `.cue`, die auf sie zeigt, wird die `.cue` geliefert und die `.bin` nicht noch einmal. Bei mehreren Treffern für eine Disc gewinnt der erste in sortierter Reihenfolge, `first` selbst hat Vorrang für seinen Platz. Dateien, die `Iso::open` nicht öffnet, und Images mit anderem Namen werden übergangen. `image_label` für eine `.cue`, deren `.bin` fehlt: `Err("<bin path>: named by <cue path>, is missing")`. `saved_discs`: Zeilen `discN=<path>` (N ab 1); leere oder fehlende Zeile und nicht mehr vorhandene Datei ergeben `None`.

- [ ] **Step 1: Tests schreiben**

`iso.rs`: ein Test baut ein 2048-Byte-Image im Temp-Ordner (Sektor 16: `\x01CD001\x01`, Name `"TESTDISC"` mit Leerzeichen aufgefüllt bei 40..72, gültiger Wurzel-Eintrag bei 156; Sektor 17: `\xffCD001`) und prüft `label() == "TESTDISC"`.

`tests/install.rs`:

```rust
#[test] fn finds_all_five_from_the_first() {
    let found = win32::setup::find_discs(&cd(1));
    assert_eq!(found.len(), 5);
    for (n, p) in found.iter().enumerate() {
        let p = p.as_ref().expect("disc found");
        assert!(p.extension().unwrap().eq_ignore_ascii_case("cue"));
        assert_eq!(win32::setup::image_label(p).unwrap(), format!("GRANNY{}", n + 1));
    }
}
#[test] fn cue_without_its_bin() {
    // a temp folder with a.cue: FILE "gone.bin" BINARY
    let e = win32::setup::image_label(&cue).unwrap_err();
    assert!(e.contains("gone.bin") && e.contains("missing"), "{e}");
}
#[test] fn strangers_and_copies() {
    // a temp folder: the built TESTDISC image, a text file named x.iso, and first = CD1's cue
    // elsewhere: find_discs(temp/testdisc.iso) gives five None and does not fail
}
#[test] fn saved_discs_reads_the_launchers_file() {
    // dir with launcher.cfg "image=x\ndisc1=<cd1 cue>\ndisc2=\ndisc3=C:\\gone (1)!.cue\n":
    // [Some(cd1), None, None, None, None]
}
```

- [ ] **Step 2: Tests laufen lassen** — `cargo test --release --workspace`, Expected: FAIL (Funktionen fehlen).
- [ ] **Step 3: Implementieren.** `discs: &[]` überall ergänzen, wo eine `Identity` gebaut wird.
- [ ] **Step 4: Tests laufen lassen** — Expected: PASS.
- [ ] **Step 5: Commit** `setup: a game's CDs found by their labels (Identity::discs)`

---

### Task 5: Disc-Liste im Launcher

**Files:**
- Modify: `crates/launcher/src/saves.rs`, `crates/launcher/src/lib.rs`
- Test: Unit-Tests in `saves.rs`

**Interfaces:**
- Consumes: `win32::setup::{find_discs, image_label, install_image}`, `win32::id().discs`.
- Produces:

```rust
// saves.rs, in Settings:
/// the images of a game with several CDs, in `Identity::discs`' order ("" for none)
pub discs: Vec<String>,
/// What keeps the game from starting: the first CD of `labels` without an image.
pub fn missing_disc(labels: &[&str], discs: &[String]) -> Option<usize>;
```

`launcher.cfg`: zusätzlich Zeilen `disc1=…`, `disc2=…` (so liest sie `setup::saved_discs`). `image` bleibt und ist bei einem Spiel mit Discs immer gleich `discs[0]`.

Verhalten bei `id().discs` nicht leer (sonst alles wie bisher):

- Die Installationsseite zeigt statt der einen Zeile je Disc eine Zeile: `CD n`, ein Haken oder Strich, der Pfad (oder "not found"), Knopf `Image` (Dateidialog mit dem vorhandenen Filter). Die Hinweiszeile darüber: `Choose the image of CD 1; the launcher looks for the others next to it. The images are read while you play and never changed.`
- Wird CD 1 gesetzt (Dialog, Textfeld gibt es hier nicht, oder der automatische Fund `Msg::Found`), läuft `find_discs` auf einem eigenen Thread (neue `Msg::Discs(Vec<Option<PathBuf>>)`) und füllt nur leere Zeilen.
- Ein von Hand gewähltes Image, dessen `image_label` nicht der Name der Zeile ist, wird nicht übernommen; Status (Fehler): `That is <label>, not CD <n> (<expected>).` bzw. die Fehlermeldung von `image_label`.
- Beim Start des Launchers: gespeicherte Pfade, die es nicht mehr gibt, werden geleert.
- `Play` und `Install`: zuerst `missing_disc`; bei `Some(n)` nichts starten, Status (Fehler): `The image of CD <n+1> is missing. Choose it on this page.` Sonst wie bisher mit `discs[0]` als Image.

- [ ] **Step 1: Tests schreiben** (`saves.rs`)

```rust
#[test] fn discs_round_trip() {
    let s = Settings { image: "a".into(), perf_log: true,
        discs: vec![r"C:\!Code2\gra nny\CD1\Granny - Die Oma (Germany) (Disc 1).cue".into(), String::new(), r"D:\Spiele\Übung\3.cue".into()] };
    assert_eq!(Settings::parse(&s.to_text()), s);
}
#[test] fn old_file_without_discs() { assert!(Settings::parse("image=x\nperf_log=0\n").discs.is_empty()); }
#[test] fn missing_disc_names_the_first() {
    let l = ["A", "B", "C"];
    assert_eq!(missing_disc(&l, &["x".into(), "".into(), "".into()]), Some(1));
    assert_eq!(missing_disc(&l, &["x".into()]), Some(1));        // shorter than the labels
    assert_eq!(missing_disc(&l, &["x".into(), "y".into(), "z".into()]), None);
    assert_eq!(missing_disc(&[], &[]), None);
}
```

`parse`: Lücken (`disc3` ohne `disc2`) ergeben leere Einträge dazwischen; leere Einträge am Ende werden von `to_text` geschrieben und von `parse` behalten, so dass der Rundlauf stimmt.

- [ ] **Step 2: Tests laufen lassen** — `cargo test --release --manifest-path launcher/Cargo.toml -p launcher`, Expected: FAIL.
- [ ] **Step 3: `saves.rs` implementieren, Tests PASS.**
- [ ] **Step 4: Die Seite in `lib.rs` umbauen** (Verhalten oben). Die vorhandenen Bausteine nutzen (`look.note`, `look.button`, `rfd`-Dialog der einen Zeile, `self.say`).
- [ ] **Step 5: Prüfen**

Run: `cargo check --release --manifest-path launcher/Cargo.toml`, dann `cargo build --release` und `cargo build --release --manifest-path launcher/Cargo.toml`
Expected: ohne Fehler und ohne neue Warnungen.

- [ ] **Step 6: Commit** `launcher: the images of a game with several CDs`

---

### Task 6: Probe am echten Material und Übergabe

**Files:**
- Modify: `PLAN.md`, `CLAUDE.md`

- [ ] **Step 1: Vorher-Zustand der Images notieren** — Größe und Änderungszeit aller fünf `.bin` und `.cue`.

- [ ] **Step 2: Launcher von Hand**

`granny.exe` und `granny-launcher.exe` liegen nach dem Bau in verschiedenen `target/release`-Ordnern; so zusammenlegen, wie `launcher/src/main.rs` und der Launcher (`program()`) es erwarten (nachsehen, nicht raten), ohne `game_files/` oder `launcher.cfg` ins Repository zu bringen. Launcher starten, als Image nur CD 1 wählen.
Expected: fünf Zeilen mit Haken und den Pfaden unter `game_images/CD1` … `CD5`. Den Schritt führt aus, wer ein Fenster bedienen kann; sonst Bildschirmfoto bzw. dem Nutzer die drei Handgriffe nennen und sein Ergebnis abwarten.

- [ ] **Step 3: Play**

Expected: `game_files/Granny/` enthält die 9 Dateien flach, `CRUX.EXE` mit der SHA-256 aus den Global Constraints; `launcher.cfg` hat `disc1` … `disc5`; `granny.exe` startet.

- [ ] **Step 4: Fehlende Disc**

Launcher schließen, in `launcher.cfg` die Zeilen `image=`, `disc1=` und `disc4=` auf einen Ordner zeigen lassen, in dem nur eine Kopie der `.cue` von CD 1 ohne ihre `.bin` liegt (ein Temp-Ordner; an `game_images/` nichts ändern). Launcher starten, Play drücken.
Expected: kein Start; der Status nennt die fehlende CD. Danach CD 1 wieder über den Knopf wählen: alle fünf Zeilen haben wieder Haken.

- [ ] **Step 5: Erster Lauf des Spielprogramms**

Run: `target\release\granny.exe` (findet `game_files` im aktuellen Ordner), danach `granny.log` lesen.
Expected: die EXE wird übersetzt und ausgeführt; sie bleibt früh an etwas Fehlendem stehen. Die letzten Zeilen des Logs und die fehlende Funktion bzw. Adresse wörtlich in `PLAN.md` unter "Stage 2 starts here" eintragen. Nichts davon beheben.

- [ ] **Step 6: Images unverändert** — Größe und Änderungszeit mit Step 1 vergleichen. Expected: identisch.

- [ ] **Step 7: `PLAN.md` und `CLAUDE.md` nachziehen** — was fertig ist, die offenen Punkte (Registry-Schlüssel, `install_dir`, CD-Seriennummer, ob das Spiel die Dateien flach erwartet), die neuen Teile (`isz.rs`, `z_archive`, `discs`) im Abschnitt über den Aufbau.

- [ ] **Step 8: Schlussprüfung**

Run: `cargo test --release --workspace` und `cargo check --release --manifest-path launcher/Cargo.toml`
Expected: PASS.

- [ ] **Step 9: Commit** `Stage 1 done: where the game stops (PLAN.md)`
