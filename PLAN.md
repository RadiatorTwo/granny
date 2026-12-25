# PLAN — Granny

The way through: recomp_kit's docs/GUIDE.md. Tick off what is done, note what was learned.
Framework in `crates/`: copied from recomp_kit c426817 2026-12-24.

## Stages (each with its own design in docs/superpowers/specs)

1. The project, the launcher, installing from the image of CD 1. **Done** (2026-12-25).
2. The game starts up to its first picture: missing Windows functions, DirectDraw in 2D, the
   game's files read from the five images without a visible change of CDs.
3. Sound and speech.
4. Better than the original: sharp scaling to today's resolutions, frame rate, window and
   full screen, saved games, the launcher in German and in the game's look.

## Stage 2 starts here

The design: `docs/superpowers/specs/2026-12-25-erstes-bild-design.md` (2026-12-25, waiting
for the user's approval; then its plan in `docs/superpowers/plans`). It holds what was read
from the game's code: its folders, `ADVENT.INI`, the hard-disk mode `[Dev] MultiRes=1` with
`ResPath<n>` and `ADVENT.cd<n>.RES`, the command-line switches.

Where the game stops (`granny.exe --trace-api`, 2026-12-25):

1. Fixed: `CreateMutexA` ("CRUX_MUTEX") left an older error code, the game took itself for
   running already (0x484093: `GetLastError` must be 0) and ended.
2. No `ADVENT.INI` with `[Status] Inifile=1` in the program folder or the data path: a C++
   exception (0x483f66). Tried by hand: the CD's `GERMAN/ADVENT.INI` plus `[Dev] MultiRes=1`
   in `target/release/game_files/Granny` (still lying there; the design makes it at start).
3. With it the game opens its window, `DirectDrawCreate`, `SetDisplayMode`, primary surface,
   clipper, then an exception (0x484331): `GetDeviceCaps(SIZEPALETTE)` must be 256.

Reading the game's code: `rtools dis <exe> all` into a file, then search it for the address of
a string (the EXE holds its functions' names and source file names as text).
`rtools iso <image> --cat <path>` prints one file of an image.

24 imports are not implemented yet (the start names them): COMCTL32 `CreateToolbarEx`,
`ImageList_Create`, `ImageList_Remove`, `ImageList_ReplaceIcon`; GDI32 `CreateBitmap`,
`CreateBitmapIndirect`, `CreateRectRgnIndirect`, `SelectClipRgn`, `SetSystemPaletteUse`;
KERNEL32 `FatalAppExitA`, `GetNumberOfConsoleInputEvents`, `GetThreadTimes`,
`PeekConsoleInputA`; USER32 `CloseWindow`, `CreateIconIndirect`, `DestroyIcon`,
`GetDoubleClickTime`, `GetWindowPlacement`, `RedrawWindow`, `SetWindowPlacement`; comdlg32
`CommDlgExtendedError`, `FindTextA`, `GetSaveFileNameA`, `ReplaceTextA`.

The five images' paths for the game's file layer: `win32::setup::saved_discs(dir)` (the
launcher's `launcher.cfg`).

## Open

- Next: the user's approval of stage 2's design, then its plan (German, for the user; stage
  1's plan is the pattern), then building it.
- The game expects the installer's layout (`program\CRUX.EXE`, `DATA\DISK.n`); the files are
  installed flat. The design keeps them flat and shows the game the two folders.
- Left from stage 1's review (small, not fixed):
  - a crafted archive can make `isz::Archive::parse` allocate much before it fails (the count
    of files is checked after the entries are read);
  - `setup::install` takes an image lying in game_files or next to the program before the
    saved image of CD 1: with CD 2 there it fails with "holds no CRUX.EXE";
  - an image chosen by hand as .bin is kept as the .bin, the search keeps the .cue;
  - an image on a drive that is not plugged in is dropped from the launcher's list for good;
  - a .cue in an old Windows encoding with an umlaut in the file name: a misleading message
    (`data_track` reads it as UTF-8).

- The launcher's page for the CDs was checked by screenshot only (the five images found from
  CD 1 and shown); Play and a wrong image chosen by hand were not clicked through.

- The game's registry key (`Identity::registry_key` is a guess: the EXE holds no key's name as
  plain text; `--trace-api` will show what it opens).
- `Identity::install_dir` ("C:\Program Files\Granny", from SETUP.INS) and whether the game
  wants its files flat in one folder, as they are installed now.
- The serial number of CD 1 (`Identity::cd`), if the game asks for it.

## 1. Start

- [x] EXE's SHA-256 in `VERSIONS`, `Identity` filled in (title, exe, folder; the registry key is a guess, see Open)
- [x] functions found (`rtools missing <exe>` runs: 4988, without a list)
- [x] every instruction supported (`rtools missing` lists none)
- [x] imports listed (`rtools imports <exe>`: 215); the 24 missing ones above

## 2. Window and menu

- [ ] the game opens its window (missing imports implemented in win32, or in this crate)
- [ ] the main menu shows (`--shot`)
- [ ] the menu answers to mouse and keys (`--input`)

## 3. Playing

- [ ] the first level starts and plays
- [ ] sound, music, videos
- [ ] saving and loading
- [ ] the whole game played through

## 4. Port

- [x] setup from the image of CD 1 (`z_archive`: the nine files of `GERMAN/DATA.Z`); the
      five images found by their labels (`discs`), kept by the launcher
- [ ] high resolution, widescreen, settings
- [ ] launcher in the game's look (`launcher/src/look.rs`)
- [ ] gamepad
- [ ] release (tag `v*`)

## Learned

(what was found out and why, dead ends included)
