# CLAUDE.md — Granny in Rust

Hand-over for future sessions. What is done and what is open: **PLAN.md** (keep it current).

## Goal

A native port of Granny - Die Oma im Schleudertrauma (1997, a 2D adventure on five CDs) with recomp_kit: the player's own EXE recompiled to native
code (Cranelift), Windows and DirectX in Rust (`win32` crate), playable on Windows and Linux.
Only code is shared; players supply their own game files. **Never commit anything derived
from the EXE** (translated code, extracted data). `game_files/` is git-ignored. Function
boundaries (`data/functions.json`) and our notes by address (`data/symbols.txt`) are fine.

## Rules

- Confirm before anything outward-facing or destructive (pushing, deleting).
- Clean Rust first, performance later.
- The GPU is never the limit with this old game: a low frame rate is CPU side (game code,
  our code, draw calls, driver). Measure (recomp_kit GUIDE 8a).
- Better than the original: glitches are fixed whether or not the original has them.
- **No environment variables, ever** (also not for scripted tests). They stay set until
  deleted by hand and every shell writes them differently. Temporary things (file paths,
  screenshots, scripted input, debug and comparison switches) are command-line arguments of
  the EXE. Permanent settings that do not come from the game belong in the port's own menu
  (registry). Cheat keys: Cargo feature `cheats`, never in a release. Never add an `env()`
  switch and never tell anyone to set an environment variable (recomp_kit GUIDE section 0).
- **Do not be lazy. Finish what was reported.** Done means every part of the report is fixed
  and checked (screenshot or test), not the first cause found. Example: "the vehicle is
  blurry and flickers in motion" is not done when the wheels are fixed and the body is
  ignored. What turns up along the way and belongs to the problem is investigated now, not
  mentioned in passing (unrelated finds go into PLAN.md). If something stays open, say so
  plainly with the reason. Never call a partial fix done.
- Replay recordings with exactly the settings they were made with.

## How it works

- The framework, copied from recomp_kit into `crates/` (`recomp`: discovery, lifter, JIT,
  runtime; `win32`: the Windows layer; `tools`: `rtools`). This project's own copy: change it
  freely, with a test for the lifter (`crates/recomp/tests/`). recomp_kit's docs/GUIDE.md is
  the way through a new port, docs/LESSONS.md the known traps. A fix that other games need
  too: also into recomp_kit (ask the user).
- `src/lib.rs`: `Identity` (names, paths, registry key, CD) and `impl Game` (functions,
  self-modifying code, hooks, extensions), `GAME`; `src/main.rs` runs it.
- `launcher/`: the launcher (recomp_kit's `crates/launcher`, a workspace of its own:
  `cargo build --release --manifest-path launcher/Cargo.toml`); `launcher/src/look.rs` its
  look, in the style of the game's menus (GUIDE 8g).
- Added to the copied framework for this game (general, for recomp_kit later):
  `crates/win32/src/isz.rs` (InstallShield 3 archives and PKWARE DCL "implode";
  `rtools isz`), `Identity::z_archive` (`setup::from_z`: the game installed from such an
  archive, flat into the game folder), `Identity::discs` with `Iso::label`,
  `setup::{image_label, find_discs, saved_discs}` (a game's several CDs found by their
  labels), and the launcher's list of the CDs (`saves::Settings::discs`, lines `disc1=`...
  in `launcher.cfg`; `granny` alone installs from the saved image of CD 1).
- Editions (languages; one installed at a time, the user's choice 2026-12-25):
  `Identity::editions` (`win32::game::Edition`: name, title, EXE versions, CD labels, the
  folder on the CDs). `setup::edition()` is the one the launcher's saved images are, else the
  installed one. `Identity::z_archive` and `Target::Disc` paths are below the edition's folder.
  When the image of CD 1 is another edition's than the installed EXE, `setup::change_edition`
  (at every start, `game_exe`) moves the installed edition's files into
  `game_files/Granny/aside-<name>` (saves never over one another, nothing deleted but
  `compiled.bin`), installs the other and brings its saves back. `Game::text` is German only
  for the German edition; the launcher shows the edition's title.
- A new edition: its EXE into `VERSIONS` with a map (`rtools vermatch <DE> <new> --seeds
  <the addresses of hooks.rs> --pairs data/pairs-<name>.txt`; hooked functions are reached
  only through pointers, so they are paired by hand in the pairs file), an `Edition`, its
  words if the port is to speak the language.
- `tests/install.rs`: setup checked with the real images in `game_images/German/CD1..5`
  (.cue + .bin) and `game_images/English/DEMENTIA1..5.iso` (each test passes with a note when
  they are not there).
- Trying it out: both programs side by side, e.g. the launcher copied into `target/release`
  (`game_files/` and `launcher.cfg` appear there, outside the repository).
- `src/hooks.rs`: game functions replaced by Rust (`call_original` runs the game's own). Now:
  the line of a drag follows the mouse between the game's 9 pictures a second (the pace of
  the animations, which stays).
- `data/symbols.txt`: what we know about the game's functions and data, by address.
- Switches are command-line options of the EXE (`recomp::config::env` reads `--name=value`,
  or `--name` alone for 1; no environment variable is read): `--trace-api` every import call,
  `--trace-msg` window messages, `--watch` where the game is every 2 s, `--shot=file.png`
  screenshots, `--input="5000:click@320,240 8000:Enter"` scripted input, `--record=file.txt`
  records input, `--no-video`, `--window=1280x960`, `--count=file` calls per function. The
  EXE's path, if given, is the first argument that is not an option.

## Known facts about the game

- The English edition "Dementia": `CRUX.EXE` 1.11E (1 040 896 bytes), labels `DEMENTIA1` to
  `DEMENTIA5`, the folder `ENGLISH`, `DATA.Z` with `CHANGECD.PAL` and `CHANGECD.SMA` more. Its
  EXE writes a debug log `ADVENT.OUT` (four functions the German one has not): switched off
  with `code_patches` (`src/lib.rs`). What follows is the German edition.

- The game: `CRUX.EXE` (German release 1.10G, 1 036 288 bytes), a 32-bit Windows program
  built with Visual C++ ("C:\DevStudio\Projects\Crux\*.cpp" in its strings). Imports:
  KERNEL32, USER32, GDI32, comdlg32, ADVAPI32, WINMM, COMCTL32, DDRAW (`DirectDrawCreate`
  only), DSOUND (`DirectSoundCreate` only). 2D only: DirectDraw with a palette, no Direct3D.
  `rtools missing`: 4988 functions, every instruction supported.
- Five CDs, volume labels `GRANNY1` to `GRANNY5`, no audio tracks. The images are raw
  (.cue + .bin, 2352 bytes a sector, mode 2 on four of them); the file names are in the
  Joliet descriptor. Each CD: `AUTORUN.*`, `GERMAN.ID`, `GRANNY.ICO` and the folder `GERMAN`
  with `ADVENT.RES` (550 to 630 MB: the scenes of that CD), `ADVENT.IDX`, `ADVENT.RTS`,
  `ADVENT.INI`, `ADVENT.000`, `SENTENCE.BIN`, `DISK.n` (the scenes on CD n, a name a line),
  `VERSION.INF`.
- Only CD 1 has the installer, InstallShield 3: `GERMAN/DATA.Z` holds `VERSION.INF`,
  `data/DISK.1` to `DISK.5` and `program/CRUX.EXE`, `ERRORS.TXT`, `LANGUAGE.ID`, each packed
  with PKWARE DCL "implode". The installer's target: "Program Files\Granny".
- The big data stay in the images (the user's choice): nothing but the nine files of
  `DATA.Z` is installed; the launcher keeps the five images' paths.
- File names in the EXE: `%sADVENT.CD%d.RES`, `%s%s.cd%d.IDX`, `%s%s.RES`, `ResPath%d`,
  `%sDISK.%d`, `%sBUNCH.INI`, `%sRESCUE.SAV`, `*.sav`, `SENTENCE.BIN`; "CD changed in open
  file", `CNGCD1%d`, `changecd`. It asks `GetLogicalDrives` and `GetDriveTypeA` for its CD.
- No CD is ever asked for: `ADVENT.INI` (written at each start, `src/ini.rs`) switches on the
  game's hard-disk mode (`[Dev] MultiRes=1`, `ResPath<n>`), and `Granny::mounts` shows it the
  installer's folders: `program` and `DATA` are the flat game folder, `RES\ADVENT.cd<n>.RES`
  and `.IDX` are read out of the image of CD n (`win32::platform::vfs`, `iso::IsoFile`).
- The game throws and catches C++ exceptions in normal flow: `win32::platform::cxx_eh` reads
  Visual C++'s tables and runs the catch block, `recomp::rt::rt_catch` goes on in the
  catching function (PLAN.md, "Learned").
- 640x480 at 8 bits; the colours are set with GDI palettes (`RealizePalette`), the pictures
  drawn through DirectDraw surfaces.

## Next steps

See PLAN.md.
