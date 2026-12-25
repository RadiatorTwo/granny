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

/// A CD image of 18 sectors with the label `label` and an empty top folder.
fn built_image(path: &Path, label: &str) {
    let mut d = vec![0u8; 18 * 2048];
    let pvd = &mut d[16 * 2048..17 * 2048];
    pvd[..7].copy_from_slice(b"\x01CD001\x01");
    pvd[40..72].fill(b' ');
    pvd[40..40 + label.len()].copy_from_slice(label.as_bytes());
    // the top folder's record: 34 bytes, a folder, its name the byte 0
    pvd[156] = 34;
    pvd[156 + 2] = 18;
    pvd[156 + 10..156 + 14].copy_from_slice(&2048u32.to_le_bytes());
    pvd[156 + 25] = 2;
    pvd[156 + 32] = 1;
    d[17 * 2048..17 * 2048 + 7].copy_from_slice(b"\xffCD001\x01");
    std::fs::write(path, d).unwrap();
}

#[test]
fn label_of_a_built_image() {
    let dir = temp("label");
    let image = dir.join("test.iso");
    built_image(&image, "TESTDISC");
    assert_eq!(win32::iso::Iso::open(&image).unwrap().label(), "TESTDISC");
    assert_eq!(win32::setup::image_label(&image).unwrap(), "TESTDISC");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn finds_all_five_from_the_first() {
    game();
    let Some(first) = cd(1) else { return };
    let found = win32::setup::find_discs(&first);
    assert_eq!(found.len(), 5);
    for (n, p) in found.iter().enumerate() {
        let p = p.as_ref().unwrap_or_else(|| panic!("CD {} not found", n + 1));
        assert!(p.extension().unwrap().eq_ignore_ascii_case("cue"), "{}", p.display());
        assert_eq!(
            win32::setup::image_label(p).unwrap(),
            format!("GRANNY{}", n + 1)
        );
    }
    assert_eq!(found[0].as_deref(), Some(first.as_path()));
}

#[test]
fn finds_them_from_the_bin_too() {
    game();
    let Some(first) = cd(1) else { return };
    let found = win32::setup::find_discs(&bin(&first));
    // the .cue that names the .bin stands for it
    assert_eq!(found[0].as_deref(), Some(first.as_path()));
    assert!(found.iter().all(Option::is_some));
}

#[test]
fn cue_without_its_bin() {
    let dir = temp("cue");
    let cue = dir.join("a.cue");
    std::fs::write(&cue, "FILE \"gone.bin\" BINARY\n  TRACK 01 MODE1/2352\n").unwrap();
    let e = win32::setup::image_label(&cue).unwrap_err();
    assert!(e.contains("gone.bin") && e.contains("missing"), "{e}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn strangers_are_passed_over() {
    game();
    let dir = temp("strangers");
    let image = dir.join("testdisc.iso");
    built_image(&image, "TESTDISC");
    std::fs::write(dir.join("x.iso"), "no image").unwrap();
    std::fs::write(dir.join("b.cue"), "FILE \"gone.bin\" BINARY\n").unwrap();
    assert_eq!(win32::setup::find_discs(&image), vec![None; 5]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_first_of_two_copies() {
    game();
    let dir = temp("copies");
    std::fs::create_dir_all(dir.join("a")).unwrap();
    std::fs::create_dir_all(dir.join("b")).unwrap();
    // the label in another case, as a tool may write it
    built_image(&dir.join("b").join("two.iso"), "granny2");
    built_image(&dir.join("a").join("two.iso"), "GRANNY2");
    built_image(&dir.join("a").join("one.iso"), "GRANNY1");
    let found = win32::setup::find_discs(&dir.join("a").join("one.iso"));
    assert_eq!(found[0], Some(dir.join("a").join("one.iso")));
    assert_eq!(found[1], Some(dir.join("a").join("two.iso")));
    assert_eq!(found[2], None);
    // the image chosen keeps its place over a copy found first
    let found = win32::setup::find_discs(&dir.join("b").join("two.iso"));
    assert_eq!(found[1], Some(dir.join("b").join("two.iso")));
    assert_eq!(found[0], Some(dir.join("a").join("one.iso")));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn saved_discs_reads_the_launchers_file() {
    game();
    let dir = temp("saved");
    let image = dir.join("Granny (Disc 1)!.iso");
    built_image(&image, "GRANNY1");
    std::fs::write(
        dir.join(win32::setup::DISCS_FILE),
        format!(
            "image=x\r\ndisc1={}\r\ndisc2=\ndisc3=C:\\gone (1)!.cue\ndisc9=x\n",
            image.display()
        ),
    )
    .unwrap();
    assert_eq!(
        win32::setup::saved_discs(&dir),
        vec![Some(image), None, None, None, None]
    );
    assert_eq!(win32::setup::saved_discs(&dir.join("none")), vec![None; 5]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_saved_image_must_be_that_cd() {
    game();
    let dir = temp("usable");
    let one = dir.join("one.iso");
    built_image(&one, "GRANNY1");
    // a .cue whose .bin is gone, and the image of another CD
    let cue = dir.join("three.cue");
    std::fs::write(&cue, "FILE \"gone.bin\" BINARY\n").unwrap();
    assert!(win32::setup::is_disc(&one, "granny1"));
    assert!(!win32::setup::is_disc(&one, "GRANNY2"));
    assert!(!win32::setup::is_disc(&cue, "GRANNY3"));
    assert!(!win32::setup::is_disc(&dir.join("none.iso"), "GRANNY1"));
    std::fs::write(
        dir.join(win32::setup::DISCS_FILE),
        format!(
            "disc1={0}\ndisc2={0}\ndisc3={1}\n",
            one.display(),
            cue.display()
        ),
    )
    .unwrap();
    assert_eq!(
        win32::setup::saved_discs(&dir),
        vec![Some(one), None, None, None, None]
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// `path` of the image of CD `n` whole, and opened as a file.
fn in_image(cue: &Path, path: &str) -> (Vec<u8>, win32::iso::IsoFile) {
    let mut iso = win32::iso::Iso::open(&bin(cue)).expect("the image");
    let mut e = iso.root();
    for part in path.split('/') {
        e = iso.get(&e, part).unwrap_or_else(|| panic!("{part} of {path}"));
    }
    let mut whole = Vec::new();
    iso.read(&e, &mut whole).unwrap();
    (whole, iso.open_file(&e).unwrap())
}

/// The game reads its scenes out of the images: a file of an image read at any place is the
/// file (raw sectors of 2352 bytes, mode 2 on four of the CDs).
#[test]
fn a_file_of_an_image_is_read_in_pieces() {
    use std::io::{Read, Seek, SeekFrom};
    for n in [1, 2] {
        let Some(cue) = cd(n) else { return };
        let (whole, mut f) = in_image(&cue, "GERMAN/ADVENT.IDX");
        assert!(whole.len() > 4096, "CD {n}");
        assert_eq!(f.len(), whole.len() as u64);
        // across sector borders, at the end, and back
        for (at, len) in [(0, 100), (2000, 100), (2047, 2), (4090, 3000), (whole.len() - 10, 10), (5, 1)] {
            let mut got = vec![0; len];
            f.seek(SeekFrom::Start(at as u64)).unwrap();
            f.read_exact(&mut got).unwrap();
            assert_eq!(got, whole[at..at + len], "CD {n} at {at}");
        }
        // past the end: nothing
        f.seek(SeekFrom::End(0)).unwrap();
        assert_eq!(f.read(&mut [0; 16]).unwrap(), 0);
    }
}

/// What the game looks for beside its program is taken from CD 1 (`Granny::mounts`): the
/// other CDs hold the same files, only the scenes (`ADVENT.IDX`, `ADVENT.RES`) are each CD's.
#[test]
fn the_cds_share_everything_but_their_scenes() {
    let (Some(one), Some(two)) = (cd(1), cd(2)) else { return };
    for name in ["ADVENT.000", "ADVENT.RTS", "SENTENCE.BIN", "ADVENT.INI"] {
        let path = format!("GERMAN/{name}");
        assert!(in_image(&one, &path).0 == in_image(&two, &path).0, "{name}");
    }
    assert!(in_image(&one, "GERMAN/ADVENT.IDX").0 != in_image(&two, "GERMAN/ADVENT.IDX").0);
}
