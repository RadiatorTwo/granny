//! Granny recompiled to native code with recomp_kit: who the game is and where it goes beyond
//! plain Windows. The program (main.rs) runs it; the launcher (launcher/) shows its settings.

pub mod german;
pub mod hooks;
pub mod ini;

use recomp::smc::SmcSpec;
use recomp::ver::Version;
use win32::platform::options::{self, Page};
use win32::platform::vfs::{Mount, Target};
use win32::game::Palette;
use win32::game::Edition;
use win32::{Game, Identity};

/// The versions of the game's EXE this port knows; the first is the reference version: every
/// address in this crate (hooks, symbols.txt) is one of its addresses (`Us(0x...)`).
static VERSIONS: [Version; 2] = [
    Version {
        // CRUX.EXE of the German release, version 1.10G (VERSION.INF), 1 036 288 bytes
        sha256: "4dd7e01d4751060a938278b5f517b118a34825877aae1e991389a2907a0be5cd",
        name: "DE 1.10G",
        map: None,
    },
    Version {
        // CRUX.EXE of the English release "Dementia", version 1.11E, 1 040 896 bytes. The map:
        // `rtools vermatch <DE> <EN> --seeds <the addresses of hooks.rs> --pairs
        // data/pairs-en111.txt`
        sha256: "f4e2b66cd2ac09b55c22a80ec4af3bc7e3766004430ea4e4c7c12d75f8cc2c33",
        name: "EN 1.11E",
        map: Some(include_str!("../data/map-en111.txt")),
    },
];

/// The game's editions: each with five CDs of its own, the game's files in a folder named
/// after the language (the CD's `<LANGUAGE>.ID` names it).
static EDITIONS: [Edition; 2] = [
    Edition {
        name: "German",
        title: "Granny",
        versions: &["DE 1.10G"],
        discs: &["GRANNY1", "GRANNY2", "GRANNY3", "GRANNY4", "GRANNY5"],
        cd_dir: "GERMAN",
    },
    Edition {
        name: "English",
        title: "Dementia",
        versions: &["EN 1.11E"],
        discs: &["DEMENTIA1", "DEMENTIA2", "DEMENTIA3", "DEMENTIA4", "DEMENTIA5"],
        cd_dir: "ENGLISH",
    },
];

static ID: Identity = Identity {
    title: "Granny",
    version: env!("CARGO_PKG_VERSION"),
    exe: "CRUX.EXE",
    versions: &VERSIONS,
    // where the original installer put the EXE (GetModuleFileName answers with it): SETUP.INS
    // names "Program Files" and "Granny", the archive the folders "program" and "data". The
    // game takes its second folder from the first (`get_working_dirs`: the last part replaced
    // by DATA); it is a mount point (`mounts`), our game folder holds the files of both
    install_dir: r"C:\Program Files\Granny\program",
    // the game folder's name in game_files (and on the CD, if the CD has one)
    folder: "Granny",
    cd_folder: None,
    // the CD's volume label and serial (GetVolumeInformationA): the first of the five CDs; the serial number is not known yet (PLAN.md)
    cd: Some(("GRANNY1", 0)),
    editions: &EDITIONS,
    computer_name: "PC",
    // not known yet: the EXE holds no key's name as plain text (PLAN.md)
    registry_key: r"HKEY_LOCAL_MACHINE\Software\Granny",
    registry_seed: &[],
    // files and folders next to the EXE without which the game cannot start
    required: &[],
    // other files kept in the game folder (saves, the game's own settings)
    // saves under the names the player gives them (RESCUE.SAV too), and each scene's state
    game_files: &["*.SAV", "*.$ST"],
    // a file in the CD's video folder, if the game has videos there
    video_marker: None,
    // the game is on its CD only inside InstallShield cabinets (data1.cab): the file groups
    // not installed from them, e.g. Some(&["Uninstal Files", "AVI Files"]); None: the files
    // lie on the CD as they are
    cab_left_out: None,
    // the game is on CD 1 only inside the installer's archive (InstallShield 3), in the
    // edition's folder
    z_archive: Some("DATA.Z"),
    // network discovery (DirectPlay over UDP): 8 bytes of the game's own, question and answer
    net_magic: (b"GAMENET?", b"GAMENET!"),
    log_file: "granny.log",
};

pub struct MyGame;

impl Game for MyGame {
    fn identity(&self) -> &'static Identity {
        &ID
    }

    fn functions(&self, img: &recomp::image::Image) -> Vec<(u32, u32, String)> {
        // a Ghidra export, when there is one (only function boundaries: fine to commit):
        // recomp::image::load_functions(include_str!("../data/functions.json"))
        // or read at run time from a command-line option (`config::env("FUNCTIONS")` is
        // `--functions=<file>`):
        // let path = recomp::config::env("FUNCTIONS").unwrap_or_else(|| "data/functions.json".into());
        // recomp::image::load_functions(&std::fs::read_to_string(&path).unwrap())
        let mut code = recomp::discover::Code::new(img);
        let mut seeds = vec![(img.entry, "entry".into())];
        // the DllMain and exports of the game's DLLs (`dlls`), else they are never compiled
        seeds.extend(win32::platform::module::seeds());
        // every hooked function (some are called only through a pointer)
        seeds.extend(hooks::all().into_iter().map(|(a, _)| (a, format!("hook_{a:x}"))));
        recomp::discover::find_functions(&mut code, &seeds)
    }

    fn smc(&self) -> SmcSpec {
        // self-modifying code beyond `mov [code], x` (see `rtools smc`). A game that copies
        // code variants from a table over its own code (a software renderer for the 555 and
        // 565 pixel formats) names the table, an address of the reference version:
        // SmcSpec {
        //     patch_tables: vec![recomp::smc::PatchTable { at: recomp::ver::Us(0x48ea20).at(), variants: 2 }],
        //     imm_fields: Vec::new(),
        // }
        SmcSpec::default()
    }

    fn code_patches(&self) -> Vec<(u32, &'static [u8], &'static [u8])> {
        // The English EXE writes a debug log, `ADVENT.OUT` beside the program: a line for
        // about every step, the file opened and closed for each (120 KB a minute, without an
        // end). The German one has these four functions no more. They return at once (cdecl:
        // `push ebp` becomes `ret`). Addresses of EN 1.11E, not of the reference version.
        match recomp::ver::name() {
            "EN 1.11E" => [0x41a740, 0x41a8b0, 0x41aa80, 0x41ac20]
                .into_iter()
                .map(|a| (a, &[0x55u8][..], &[0xc3u8][..]))
                .collect(),
            _ => Vec::new(),
        }
    }

    fn hooks(&self) -> Vec<(u32, recomp::rt::Hook)> {
        hooks::all()
    }

    fn text(&self, english: &'static str) -> &'static str {
        // the port speaks the language of the edition
        match win32::setup::edition().name {
            "German" => german::text(english),
            _ => english,
        }
    }

    fn options(&self) -> Vec<Page> {
        // a picture of 640x480 in 256 colours: what there is to choose is the window
        vec![Page {
            title: "Display",
            rows: vec![options::fullscreen(), options::window_size(), options::scaling()],
        }]
    }

    fn palette(&self) -> Palette {
        // the game's menu: slate violet with grey-violet letters, the flowers' orange hearts
        Palette {
            dim: 0x8000_0000,
            panel: 0xf02a_2848,
            caption: 0xff4a_4674,
            edge: 0xff6c_688e,
            edge_hi: 0xffa9_a5c8,
            face: 0xff3a_3760,
            face_hot: 0xff55_5180,
            face_down: 0xff6c_688e,
            well: 0xff1a_1930,
            text: 0xffe6_e3f4,
            text_off: 0xff8a_87a8,
            mark: 0xffe8_9a3c,
            select: 0xff5e_5a8c,
            focus: 0xffe8_9a3c,
            shadow: 0xff10_0f20,
        }
    }

    fn mounts(&self) -> Vec<Mount> {
        // DISK.1 to DISK.5, the scenes on each CD: installed into the game folder
        let mut v = vec![Mount {
            guest: r"C:\Program Files\Granny\DATA".into(),
            to: Target::GameDir,
        }];
        // the scenes themselves stay in the CD images (`ini`)
        for n in 0..ini::DISCS {
            for (ext, file) in [("RES", "ADVENT.RES"), ("IDX", "ADVENT.IDX")] {
                v.push(Mount {
                    guest: format!("{}\\ADVENT.cd{}.{ext}", ini::RES_DIR, n + 1),
                    to: Target::Disc(n, file),
                });
            }
        }
        // files the game looks for in its data path (the folder it is started in: the program
        // folder) and the installer leaves on the CDs; they are the same on all five
        for (file, on_cd) in [
            ("ADVENT.000", "ADVENT.000"),
            ("ADVENT.RTS", "ADVENT.RTS"),
            ("SENTENCE.BIN", "SENTENCE.BIN"),
        ] {
            v.push(Mount {
                guest: format!("{}\\{file}", ID.install_dir),
                to: Target::Disc(0, on_cd),
            });
        }
        v
    }

    fn on_start(&self) {
        recomp::image::set_symbols(include_str!("../data/symbols.txt"));
        // the game hides Windows' pointer and draws its own where the mouse is, everywhere:
        // the hidden pointer must stay free (a caught one is held in the window's centre)
        win32::platform::window::cursor_drawn(true);
        let from_cd = || {
            use std::io::Read;
            let mut data = Vec::new();
            let dir = win32::setup::edition().cd_dir;
            win32::platform::vfs::open(0, &format!("{dir}/ADVENT.INI"))?
                .read_to_end(&mut data)
                .ok()?;
            Some(data)
        };
        if let Err(e) = ini::prepare(win32::platform::game_dir(), from_cd) {
            eprintln!("{e}");
        }
    }
}

/// The game, for the program (main.rs) and the launcher (launcher/).
pub static GAME: MyGame = MyGame;
