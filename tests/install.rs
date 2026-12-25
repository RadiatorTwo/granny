//! Setting the game up from the player's CD images, checked with the real ones: they are
//! looked for in `game_images/CD1` ... `CD5` of the checkout (never in the repository). Without
//! them each test says so and passes.

use std::path::{Path, PathBuf};
use std::sync::Once;
use std::sync::atomic::{AtomicU32, Ordering};

fn game() {
    static SET: Once = Once::new();
    SET.call_once(|| win32::game::set(&granny::GAME));
}

/// The .cue of CD `n` in the checkout's `game_images`, if it is there.
fn cd(n: u32) -> Option<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("game_images")
        .join(format!("CD{n}"));
    let cue = std::fs::read_dir(&dir).ok().and_then(|d| {
        d.flatten()
            .map(|e| e.path())
            .find(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("cue")))
    });
    if cue.is_none() {
        eprintln!("no image of CD {n} in {}: not tested", dir.display());
    }
    cue
}

/// A new empty folder for one test.
fn temp(name: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let dir = std::env::temp_dir().join(format!(
        "granny-test-{}-{}-{name}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The image file a .cue names: beside it, with its name.
fn bin(cue: &Path) -> PathBuf {
    cue.with_extension("bin")
}

const FILES: [&str; 9] = [
    "CRUX.EXE",
    "ERRORS.TXT",
    "LANGUAGE.ID",
    "VERSION.INF",
    "DISK.1",
    "DISK.2",
    "DISK.3",
    "DISK.4",
    "DISK.5",
];

#[test]
fn installs_from_cd1() {
    game();
    let Some(cue) = cd(1) else { return };
    let before = std::fs::metadata(bin(&cue)).unwrap();
    let root = temp("install");
    let exe = win32::setup::install_image(&cue, &root).unwrap();
    let folder = root.join("Granny");
    assert_eq!(exe, folder.join("CRUX.EXE"));
    for n in FILES {
        assert!(folder.join(n).is_file(), "{n}");
    }
    assert_eq!(std::fs::metadata(&exe).unwrap().len(), 1_036_288);
    assert!(win32::setup::check(&exe).is_ok());
    for e in std::fs::read_dir(&folder).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        assert!(!name.ends_with(".part"), "{name}");
        assert!(e.file_type().unwrap().is_file(), "{name}: the archive's folders are not kept");
    }
    // the image is as it was
    let after = std::fs::metadata(bin(&cue)).unwrap();
    assert_eq!(after.len(), before.len());
    assert_eq!(after.modified().unwrap(), before.modified().unwrap());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn interrupted_install_goes_on() {
    game();
    let Some(cue) = cd(1) else { return };
    let root = temp("again");
    win32::setup::install_image(&cue, &root).unwrap();
    let folder = root.join("Granny");
    std::fs::remove_file(folder.join("CRUX.EXE")).unwrap();
    std::fs::remove_file(folder.join("DISK.3")).unwrap();
    std::fs::write(folder.join("ERRORS.TXT"), "x").unwrap();
    let exe = win32::setup::install_image(&cue, &root).unwrap();
    assert!(win32::setup::check(&exe).is_ok());
    assert_eq!(std::fs::metadata(folder.join("DISK.3")).unwrap().len(), 219);
    // a file that is there is kept
    assert_eq!(std::fs::read(folder.join("ERRORS.TXT")).unwrap(), b"x");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn cd2_is_not_the_install_disc() {
    game();
    let Some(cue) = cd(2) else { return };
    let root = temp("cd2");
    let e = win32::setup::install_image(&cue, &root).unwrap_err();
    assert!(e.contains("CRUX.EXE"), "{e}");
    assert!(!root.join("Granny").join("CRUX.EXE").exists());
    let _ = std::fs::remove_dir_all(&root);
}
