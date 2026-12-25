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

- [x] Jedes Wort des Launchers durch `Game::text` (`t`, `fill` für Sätze mit Lücken), auch
      die festen Zeilen des Startfensters; Grannys deutsche Wörter in `src/german.rs` (Test:
      jede Übersetzung behält ihre Lücken).
- [x] `launcher/src/look.rs` nach dem Menü des Spiels (violette Wand, schräge fliederfarbene
      Großbuchstaben, orange Blütenherzen, Blüten, eigenes Fenstersymbol). Die drei Seiten
      per Bildschirmfoto geprüft (`--tab=N`). Der Nutzer entscheidet über das Aussehen.
- [ ] Noch englisch: die Fehlermeldungen von `win32::setup` (rund 60) und die
      Fortschrittszeilen mit Prozenten, die Granny nicht zeigt (Musik, Videos).

## 4. Wartezeiten und noch nie Gesehenes

- [x] Szenenwechsel gemessen (`--prof`, Bildschirmfotos, `--audio-out`): es gibt keine
      Ladepause. Die langen Pausen der Eröffnung sind Inszenierung mit durchlaufendem Ton:
      10,6 s Schwarzbild nach einer Abblende (vom Nutzer bestätigt: gewollt) und 8,4 s der
      Brief als Standbild. Kein Thread liest in dieser Zeit, alle warten.
- [x] Warteschleifen: im normalen Spiel wartet jeder Thread in Windows-Aufrufen (kein Kern
      voll); nichts zu tun. Offen bleibt nur die eine Sekunde beim Laden eines Spielstands.
- [x] Inventar-Knöpfe: 1 Spiel laden, 2 Spiel speichern, 3 Optionsbildschirm (öffnet den
      Optionsbildschirm des Spiels, gesehen), 4 Abspann, 5 Spiel beenden (Namen gesehen,
      nicht geklickt).
- [ ] Szene einer anderen CD, ein Gegenstand im Inventar: nur durch Spielen zu sehen.
