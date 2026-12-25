# Stufe 4: Besser als das Original (Entwurf)

Stand 2026-12-25. Vom Nutzer freigegeben (2026-12-25): "Scharf" als Vorgabe, Qualität vor
Geschwindigkeit, Gamepad gestrichen, Reihenfolge wie unten. Plan:
`docs/superpowers/plans/2026-12-25-besser-als-das-original.md`.

## Was von Stufe 4 schon da ist

- Bildrate: die Linie beim Ziehen folgt der Maus (`src/hooks.rs`), die Animationen bleiben
  bei 9 Bildern je Sekunde. Gemessen mit geskripteter Maus; mit echter Maus noch nicht
  gesehen.
- Laden und Speichern öffnen unsere eigenen Dialoge (deutsch, in den Farben des Menüs), das
  Inventarfenster geht auf.
- Fenster 1280x960, Alt+Enter schaltet randloses Vollbild (aus dem Kit).

## Was fehlt

| Nr | Punkt | Heute |
|----|-------|-------|
| 1 | Scharfe Skalierung | Das Bild (640x480) wird ohne Filter auf die Fenstergröße gezogen. Bei krummen Faktoren (1080p: 2,25) werden Pixel ungleich breit, Schrift und Kanten wirken zerhackt. |
| 2 | Eigenes Einstellungsmenü | Es gibt keins: `Game::options` ist leer, also kein F10-Menü und keine Einstellungen im Launcher. Vollbild geht nur über Alt+Enter, die Fenstergröße nur über `--window`. |
| 3 | Spielstände | Speichern und Laden mit eigenem Namen ist nicht durchgespielt. Die Sicherung des Launchers kennt die Spielstände nicht (`Identity::game_files` ist leer; die Stände heißen `<Name>.SAV`, dazu `*.$ST` und `RESCUE.SAV`, alle im Spielordner). |
| 4 | Launcher | Englisch und im Standard-Aussehen von egui (`launcher/src/look.rs` ist leer). |
| 5 | Wartezeiten | 3 bis 8 s Stillstand beim Laden einer Szene, nicht gemessen. Warteschleifen des Spiels drehen außerhalb des Ziehens leer (ein Kern voll). |
| 6 | Noch nie gesehen | Eine Szene von CD 2 bis 5 (zeigt das Spiel kurz sein "CD wechseln"-Bild?), ein Gegenstand im Inventar (Bild, Name, Nehmen, Ansehen), die anderen vier Knöpfe des Inventars, die Küche von Hand gespielt. |

## Entwurf

### 1. Skalierung

Eine Einstellung "Skalierung" mit drei Werten:

- **Scharf** (Vorgabe): das Bild wird erst ohne Filter auf das größte ganze Vielfache
  gebracht, das ins Fenster passt, der Rest bis zur Fenstergröße geglättet. Ergebnis: harte,
  gleich breite Pixel, nur an den Pixelkanten eine schmale weiche Naht. Bei ganzen Faktoren
  (Fensterhöhe 960 oder 1440: 2x, 3x) identisch mit "Pixelgenau".
- **Pixelgenau**: nur ganze Vielfache, der Rest des Fensters bleibt schwarz.
- **Weich**: bilinear geglättet.

Keine "intelligenten" Vergrößerer (xBR, HQx): die Bilder sind gerenderte und gemalte
256-Farben-Bilder mit Rasterung, solche Filter verschmieren sie zu Flecken.

Das Seitenverhältnis bleibt 4:3 mit schwarzen Balken. Breitbild gibt es nicht: die Szenen
sind feste 640x480-Bilder, mehr Bild als das ist nicht auf den CDs.

Umsetzung: im Shader, der das 2D-Bild ins Fenster malt (`crates/win32/src/platform/gl.rs`,
`paint`), als allgemeine Einstellung des Kits mit fertiger Menüzeile (`options::scaling`).
Geprüft mit Bildschirmfotos bei 1280x960, 1920x1080 und 2560x1440, je Wert.

### 2. Einstellungsmenü (F10) und Launcher-Einstellungen

Eine Seite "Anzeige": Vollbild, Fenstergröße, Skalierung (VSync nicht: das Spiel zeigt 9
Bilder je Sekunde, und ein Warten auf den Bildschirm würde nur die Maus verzögern). Dieselbe Seite
erscheint von selbst als Reiter im Launcher. Während das Menü offen ist, steht das Spiel
(macht das Kit).

Die Wörter des Menüs sind heute fest englisch. Sie gehen künftig wie die der Dialoge durch
`Game::text`; Granny übersetzt sie. Vorher prüfen, ob das Spiel F10 selbst benutzt, sonst
eine andere Taste.

### 3. Spielstände

- Durchspielen und festhalten (geskriptet, mit Bildschirmfotos): Speichern unter eigenem
  Namen, vorhandenen Stand ersetzen, Laden aus dem Menü und aus dem Inventar, `RESCUE.SAV`
  (wann schreibt das Spiel ihn, wird er angeboten?).
- Sicherung: `Identity::game_files` bekommt Muster (`*.SAV`, `*.$ST`), damit "Sichern" und
  "Wiederherstellen" des Launchers die Spielstände mitnehmen. Mit Test.

### 4. Launcher

- Deutsch: jedes Wort des Launchers geht durch `Game::text` (Änderung am Kit-Launcher),
  Granny liefert die deutschen Wörter.
- Aussehen nach dem Menü des Spiels: Schieferviolett als Grund, grauviolette Schrift, Orange
  als Akzent (dieselben Farben wie `Game::palette`), Knöpfe als flache Tafeln mit hellem
  Rand, der Titel groß. Keine Datei des Spiels, keine Schrift aus dem Spiel: eine freie
  Schrift mit Lizenz in `launcher/assets`.
- Ablauf: ich baue es, zeige ein Bildschirmfoto neben dem Menü des Spiels, der Nutzer
  entscheidet.

### 5. Wartezeiten

Erst messen (`--prof` beim Szenenwechsel), dann beheben, was es ist. Verdacht: das Lesen der
600-MB-Dateien aus den rohen Abbildern (jeder Sektor einzeln). Die leer drehenden
Warteschleifen bekommen überall die Pause, die sie beim Ziehen schon haben, wenn die Messung
zeigt, dass das Spiel dadurch nicht langsamer wird.

### 6. Noch nie Gesehenes

Mit geskripteten Läufen so weit es geht (Szene einer anderen CD über einen Spielstand oder
den Szenennamen), der Rest ist Spielen von Hand durch den Nutzer. Was dabei auffällt, wird
gleich behoben.

## Nicht Teil dieser Stufe

- Breitbild (siehe 1).
- Gamepad: ein reines Maus-Adventure, gestrichen.
- Veröffentlichung (Tag `v*`): eigener Schritt danach.

## Reihenfolge

1. Skalierung und Einstellungsmenü (1, 2): sofort sichtbar, klein.
2. Spielstände (3).
3. Launcher deutsch und im Aussehen des Spiels (4).
4. Wartezeiten und noch nie Gesehenes (5, 6).

Änderungen am Kit (`crates/win32`, `crates/launcher`) entstehen hier; die Übernahme nach
recomp_kit wird am Ende einmal gefragt.
