//! The game's ADVENT.INI. The installer leaves it on the CDs; the game wants it in its program
//! folder (`[Status] Inifile=1`, else it ends at once) and writes its settings there. Ours is
//! the one of CD 1 plus the section that switches the game to its hard-disk mode, where it
//! reads the scenes of CD n from `ADVENT.cd<n>.RES` in the folder `ResPath<n>` and never asks
//! for another CD (`bunch_open`, `bunch_replace_disk`): those files are mount points into the
//! CD images (`MyGame::mounts`).

/// The folder the game is told its scene files are in. It exists only as a name.
pub const RES_DIR: &str = r"C:\Program Files\Granny\RES";

/// The CDs the game has.
pub const DISCS: usize = 5;

/// The lines of `[Dev]` that are ours, in their order.
fn ours() -> Vec<(String, String)> {
    let mut v = vec![("MultiRes".to_string(), "1".to_string())];
    v.extend((1..=DISCS).map(|n| (format!("ResPath{n}"), format!("{RES_DIR}\\"))));
    v
}

/// The ADVENT.INI the game is to find: `existing` (the one in the game folder, with the
/// player's settings) or else `from_cd`, with our lines in `[Dev]` and everything else as it
/// was. Lines end with CR LF.
pub fn advent_ini(existing: Option<&str>, from_cd: &str) -> String {
    let ours = ours();
    let is_ours = |line: &str| {
        line.split_once('=')
            .is_some_and(|(k, _)| ours.iter().any(|(o, _)| o.eq_ignore_ascii_case(k.trim())))
    };
    let header = |line: &str| {
        let t = line.trim();
        (t.starts_with('[') && t.ends_with(']')).then(|| t[1..t.len() - 1].trim().to_string())
    };
    let mut out: Vec<String> = Vec::new();
    let mut in_dev = false;
    let mut found = false;
    for line in existing.unwrap_or(from_cd).lines() {
        if let Some(name) = header(line) {
            in_dev = name.eq_ignore_ascii_case("Dev");
            out.push(line.to_string());
            // our lines first in the section (a second [Dev] is not read by Windows)
            if in_dev && !found {
                found = true;
                out.extend(ours.iter().map(|(k, v)| format!("{k}={v}")));
            }
        } else if !(in_dev && is_ours(line)) {
            out.push(line.to_string());
        }
    }
    if !found {
        if out.last().is_some_and(|l| !l.trim().is_empty()) {
            out.push(String::new());
        }
        out.push("[Dev]".to_string());
        out.extend(ours.iter().map(|(k, v)| format!("{k}={v}")));
    }
    let mut text = out.join("\r\n");
    text.push_str("\r\n");
    text
}

/// An .ini file's bytes as text and back: one character a byte (Windows-1252 names of fonts
/// stay what they are).
fn text(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

fn bytes(text: &str) -> Vec<u8> {
    text.chars().map(|c| c as u8).collect()
}

/// Put ADVENT.INI into the game folder `dir`, or bring the one there up to date. `from_cd`
/// reads the one of CD 1 and is asked only when there is none yet.
pub fn prepare(
    dir: &std::path::Path,
    from_cd: impl FnOnce() -> Option<Vec<u8>>,
) -> Result<(), String> {
    let path = dir.join("ADVENT.INI");
    let existing = std::fs::read(&path).ok();
    let cd = match existing {
        Some(_) => Vec::new(),
        None => from_cd().ok_or(
            "no ADVENT.INI: it is read from the image of CD 1, which is not known \
             (choose it in the launcher)",
        )?,
    };
    let new = bytes(&advent_ini(existing.as_deref().map(text).as_deref(), &text(&cd)));
    if existing.as_deref() != Some(&new[..]) {
        std::fs::write(&path, new).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CD: &str = "[Status]\r\nInifile=1\r\n\r\n[Sound]\r\nFreq=22050\r\n";

    fn dev() -> String {
        let mut s = "[Dev]\r\nMultiRes=1\r\n".to_string();
        for n in 1..=5 {
            s.push_str(&format!("ResPath{n}=C:\\Program Files\\Granny\\RES\\\r\n"));
        }
        s
    }

    #[test]
    fn a_new_one_is_the_cds_with_our_section() {
        assert_eq!(advent_ini(None, CD), format!("{CD}\r\n{}", dev()));
    }

    #[test]
    fn the_players_settings_stay() {
        let mine = format!("[Status]\r\nInifile=1\r\n\r\n[Sound]\r\nFreq=11025\r\n\r\n{}", dev());
        assert_eq!(advent_ini(Some(&mine), CD), mine);
    }

    #[test]
    fn a_wrong_section_is_put_right_and_its_other_lines_stay() {
        let mine = "[dev]\nmultires = 0\nResPath2=D:\\\nOther=7\n[Sound]\nFreq=11025\nMultiRes=5\n";
        let want = format!("[dev]\r\n{}Other=7\r\n[Sound]\r\nFreq=11025\r\nMultiRes=5\r\n", &dev()[7..]);
        assert_eq!(advent_ini(Some(mine), CD), want);
        // and that is stable
        assert_eq!(advent_ini(Some(&want), CD), want);
    }

    #[test]
    fn the_file_is_written_once_and_bytes_above_127_survive() {
        let dir = std::env::temp_dir().join(format!("granny-ini-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        assert!(prepare(&dir, || None).is_err());
        assert!(!dir.join("ADVENT.INI").exists());
        prepare(&dir, || Some(b"[Text]\r\nFontFace=Gr\xf6\xdfe\r\n".to_vec())).unwrap();
        let first = std::fs::read(dir.join("ADVENT.INI")).unwrap();
        assert!(first.starts_with(b"[Text]\r\nFontFace=Gr\xf6\xdfe\r\n\r\n[Dev]\r\nMultiRes=1\r\n"));
        // there now: the CD is not asked again and nothing changes
        prepare(&dir, || panic!("the CD is not read again")).unwrap();
        assert_eq!(std::fs::read(dir.join("ADVENT.INI")).unwrap(), first);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
