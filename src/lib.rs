//! Granny recompiled to native code with recomp_kit: who the game is and where it goes beyond
//! plain Windows. The program (main.rs) runs it; the launcher (launcher/) shows its settings.

pub mod hooks;

use recomp::smc::SmcSpec;
use recomp::ver::Version;
use win32::{Game, Identity};

/// The versions of the game's EXE this port knows; the first is the reference version: every
/// address in this crate (hooks, symbols.txt) is one of its addresses (`Us(0x...)`).
static VERSIONS: [Version; 1] = [Version {
    // CRUX.EXE of the German release, version 1.10G (VERSION.INF), 1 036 288 bytes
    sha256: "4dd7e01d4751060a938278b5f517b118a34825877aae1e991389a2907a0be5cd",
    name: "DE 1.10G",
    map: None,
}];

static ID: Identity = Identity {
    title: "Granny",
    version: env!("CARGO_PKG_VERSION"),
    exe: "CRUX.EXE",
    versions: &VERSIONS,
    // where the original installer put the game (GetModuleFileName answers with it):
    // SETUP.INS names "Program Files" and "Granny"
    install_dir: r"C:\Program Files\Granny",
    // the game folder's name in game_files (and on the CD, if the CD has one)
    folder: "Granny",
    cd_folder: None,
    // the CD's volume label and serial (GetVolumeInformationA): the first of the five CDs; the serial number is not known yet (PLAN.md)
    cd: Some(("GRANNY1", 0)),
    discs: &["GRANNY1", "GRANNY2", "GRANNY3", "GRANNY4", "GRANNY5"],
    computer_name: "PC",
    // not known yet: the EXE holds no key's name as plain text (PLAN.md)
    registry_key: r"HKEY_LOCAL_MACHINE\Software\Granny",
    registry_seed: &[],
    // files and folders next to the EXE without which the game cannot start
    required: &[],
    // other files kept in the game folder (saves, the game's own settings)
    game_files: &[],
    // a file in the CD's video folder, if the game has videos there
    video_marker: None,
    // the game is on its CD only inside InstallShield cabinets (data1.cab): the file groups
    // not installed from them, e.g. Some(&["Uninstal Files", "AVI Files"]); None: the files
    // lie on the CD as they are
    cab_left_out: None,
    // the game is on CD 1 only inside the installer's archive (InstallShield 3)
    z_archive: Some("GERMAN/DATA.Z"),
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

    fn hooks(&self) -> Vec<(u32, recomp::rt::Hook)> {
        hooks::all()
    }

    fn on_start(&self) {
        recomp::image::set_symbols(include_str!("../data/symbols.txt"));
    }
}

/// The game, for the program (main.rs) and the launcher (launcher/).
pub static GAME: MyGame = MyGame;
