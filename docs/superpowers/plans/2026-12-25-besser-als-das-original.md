# Stufe 4: Besser als das Original (Plan)

Entwurf: `docs/superpowers/specs/2026-12-25-besser-als-das-original-design.md`. Jeder Schritt
endet mit einer Prüfung (Test oder Bildschirmfoto) und einem lokalen Commit.

## 1. Skalierung und Einstellungsmenü

- [x] `display::Scaling` (Scharf, Pixelgenau, Weich; REG_DWORD `Scaling`), der Shader in
      `gl.rs` (`sharp`: jeder Bildpunkt ein Quadrat mit harten Kanten, Fensterpixel über
      einer Kante nach Fläche gemischt), `window::fit` mit ganzen Vielfachen und ganzen
      Rändern (Test `a_frame_fits_the_window_by_any_factor_or_a_whole_one`).
- [x] Menüzeile `options::scaling`; die Wörter des Menüs durch `Game::text`
      (`options::word`), Umlaute in der Menüschrift.
- [x] Granny: Seite "Anzeige" (Vollbild, Fenstergröße, Skalierung), deutsch.
- [x] Geprüft: 1920x1080 alle drei Werte (Ausschnitte verglichen), 1280x960 Scharf und
      Pixelgenau bildpunktgleich.

## 2. Spielstände

- [x] `Identity::game_files` mit Mustern (`*.SAV`, `*.$ST`; `setup::matching`), Sicherung
      und Wiederherstellung des Launchers nehmen sie mit (Test
      `saves_under_any_name_are_backed_up_and_restored`).
- [x] Geskriptet durchgespielt: Speichern unter eigenem Namen ("Oma"), Ersetzen mit
      Rückfrage, Laden. Der erste Knopf des Inventars ist "Spiel laden", der zweite
      "Spiel speichern".
- [ ] `RESCUE.SAV`: wann das Spiel ihn schreibt, ist nicht gesehen.

## 3. Launcher

- [ ] Jedes Wort des Launchers durch `Game::text`; Grannys deutsche Wörter.
- [ ] `launcher/src/look.rs` nach dem Menü des Spiels; Bildschirmfoto neben dem Menü für
      den Nutzer.

## 4. Wartezeiten und noch nie Gesehenes

- [ ] Szenenwechsel messen (`--prof`), beheben.
- [ ] Warteschleifen außerhalb des Ziehens.
- [ ] Szene einer anderen CD, Gegenstand im Inventar, die vier anderen Knöpfe.
