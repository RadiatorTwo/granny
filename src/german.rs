//! The game is German: so are the words of everything the port adds (the load and save
//! dialogs, the settings menu, the start window, the launcher). The kit's words are English;
//! `Game::text` hands each one here. A sentence's `{}` are filled in the same order.

pub fn text(english: &'static str) -> &'static str {
    match english {
        // dialogs
        "Yes" => "Ja",
        "No" => "Nein",
        "Cancel" => "Abbrechen",
        "Abort" => "Abbrechen",
        "Retry" => "Wiederholen",
        "Ignore" => "Ignorieren",
        "Open" => "Laden",
        "Save" => "Speichern",
        "Save As" => "Spiel speichern",
        "File name:" => "Name:",
        "This file already exists. Replace it?" => "Diesen Spielstand gibt es schon. Ersetzen?",
        // the settings menu (F10) and the launcher's tab for it
        "Display" => "Anzeige",
        "Fullscreen" => "Vollbild",
        "Borderless over the whole display (Alt+Enter too)" => {
            "Randlos über den ganzen Bildschirm (auch Alt+Enter)"
        }
        "Resolution" => "Fenstergröße",
        "The window's size and what is drawn at; Auto: the window's" => {
            "Die Größe des Fensters; Auto: wie es gerade ist"
        }
        "Scaling" => "Skalierung",
        "Sharp: hard pixels at any size. Whole: whole factors only. Smooth: blurred" => {
            "Scharf: harte Pixel in jeder Größe. Pixelgenau: nur ganze Vielfache. Weich: geglättet"
        }
        "Sharp" => "Scharf",
        "Whole" => "Pixelgenau",
        "Smooth" => "Weich",
        "Off" => "Aus",
        "On" => "An",
        "Close" => "Schließen",
        "Arrows: choose and change   PgUp/PgDn: page" => "Pfeile: wählen und ändern",
        "or Esc: close" => "oder Esc: schließen",
        // the start window
        "Looking for the game..." => "Das Spiel wird gesucht...",
        "Compiling the game..." => "Das Spiel wird übersetzt...",
        "Decoding the game's functions..." => "Die Funktionen des Spiels werden gelesen...",
        "Translating the game's code..." => "Der Code des Spiels wird übersetzt...",
        "Compiling the game's code... {} of {} functions" => {
            "Der Code des Spiels wird übersetzt... {} von {} Funktionen"
        }
        "Linking the compiled code..." => "Der übersetzte Code wird verbunden...",
        "Starting the game..." => "Das Spiel startet...",
        "Reading the installer on the CD..." => "Das Installationsprogramm der CD wird gelesen...",
        "Installing the game..." => "Das Spiel wird installiert...",
        // the launcher
        "Launcher" => "Start",
        "Ready." => "Bereit.",
        "Game" => "Spiel",
        "Saves" => "Spielstände",
        "Play" => "Spielen",
        "Installed in {}" => "Installiert in {}",
        "Choose the image of CD 1 (.cue with its .bin file, .iso, .bin, .img, .mdf); the launcher looks for the others next to it. The images are read while you play and never changed." => {
            "Wähle das Abbild von CD 1 (.cue mit seiner .bin-Datei, .iso, .bin, .img, .mdf); die anderen sucht der Launcher daneben. Die Abbilder werden beim Spielen gelesen und nie verändert."
        }
        "Image" => "Abbild",
        "Choose the image of CD {}" => "Das Abbild von CD {} wählen",
        "CD image" => "CD-Abbild",
        "not found" => "nicht gefunden",
        "Install" => "Installieren",
        "That is {}, not CD {} ({})." => "Das ist {}, nicht CD {} ({}).",
        "The image of CD {} is missing. Choose it on the Game page." => {
            "Das Abbild von CD {} fehlt. Wähle es auf der Seite Spiel."
        }
        "Choose the game's CD (its drive) or an image of it first." => {
            "Wähle zuerst das Abbild der CD."
        }
        "The game's program is missing: {}" => "Das Programm des Spiels fehlt: {}",
        "Cannot start {}: {}" => "{} lässt sich nicht starten: {}",
        "The game is installed." => "Das Spiel ist installiert.",
        "Cannot save the launcher's settings: {}" => {
            "Die Einstellungen des Launchers lassen sich nicht speichern: {}"
        }
        "Problems" => "Probleme",
        "Detailed performance log" => "Ausführliches Leistungsprotokoll",
        "The game writes {} beside the launcher: the computer, the settings and the frame rate every 10 s; detailed, also where the time goes (a little slower). Send it with a report." => {
            "Das Spiel schreibt {} neben den Launcher: den Rechner, die Einstellungen und alle 10 s die Bildrate; ausführlich auch, wo die Zeit bleibt (etwas langsamer). Schicke die Datei mit, wenn du einen Fehler meldest."
        }
        "Open log folder" => "Ordner des Protokolls öffnen",
        "Game folder" => "Spielordner",
        "Open folder" => "Ordner öffnen",
        "Cannot open {}: {}" => "{} lässt sich nicht öffnen: {}",
        "Cannot make {}: {}" => "{} lässt sich nicht anlegen: {}",
        "Saved at once; the game uses them at its next start. Point at a name for what it does." => {
            "Sofort gespeichert; das Spiel nimmt sie beim nächsten Start. Zeige auf einen Namen, um zu sehen, was er tut."
        }
        "Backups" => "Sicherungen",
        "Saves and settings, kept in {} next to the launcher. Close the game first." => {
            "Spielstände und Einstellungen, abgelegt in {} neben dem Launcher. Schließe vorher das Spiel."
        }
        "The game is not installed yet." => "Das Spiel ist noch nicht installiert.",
        "Back up now" => "Jetzt sichern",
        "Backup made: {}" => "Gesichert: {}",
        "Backup failed: {}" => "Sichern fehlgeschlagen: {}",
        "No backups yet" => "Noch keine Sicherung",
        "Restore" => "Wiederherstellen",
        "Restored {} files (the ones replaced were backed up first). Start the launcher again to see the settings restored." => {
            "{} Dateien wiederhergestellt (die ersetzten wurden vorher gesichert). Starte den Launcher neu, um die wiederhergestellten Einstellungen zu sehen."
        }
        "Restore failed: {}" => "Wiederherstellen fehlgeschlagen: {}",
        "Please confirm" => "Bitte bestätigen",
        "Close the game first. Restore this backup? The files it replaces are backed up before." => {
            "Schließe vorher das Spiel. Diese Sicherung wiederherstellen? Die Dateien, die sie ersetzt, werden vorher gesichert."
        }
        "Please wait until this is done." => "Bitte warte, bis das fertig ist.",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    /// A sentence keeps its places to fill: the kit fills them in order.
    #[test]
    fn a_translation_keeps_the_places_to_fill() {
        let source = include_str!("german.rs");
        let mut checked = 0;
        for line in source.lines() {
            let Some((english, _)) = line.trim().split_once("\" =>") else {
                continue;
            };
            let english: &'static str = Box::leak(english.trim_start_matches('"').to_string().into());
            let german = super::text(english);
            assert_eq!(english.matches("{}").count(), german.matches("{}").count(), "{english}");
            checked += 1;
        }
        assert!(checked > 60, "{checked}");
    }
}
