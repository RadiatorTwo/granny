# PLAN — Granny

The way through: recomp_kit's docs/GUIDE.md. Tick off what is done, note what was learned.
Framework in `crates/`: copied from recomp_kit c426817 2026-12-24.

## Stages (each with its own design in docs/superpowers/specs)

1. The project, the launcher, installing from the image of CD 1. **Done** (2026-12-25).
2. The game starts up to its first picture: missing Windows functions, DirectDraw in 2D, the
   game's files read from the five images without a visible change of CDs. **Done**
   (2026-12-25): the logos, the intro and the title show; see "Stage 3 starts here".
3. Sound and speech.
4. Better than the original: sharp scaling to today's resolutions, frame rate, window and
   full screen, saved games, the launcher in German and in the game's look.

## Stage 3 starts here

Stage 2 (design `docs/superpowers/specs/2026-12-25-erstes-bild-design.md`, plan
`docs/superpowers/plans/2026-12-25-erstes-bild.md`; the user approved the design, the plan
was written and built without a second approval) brought the game from its start to its
pictures: `granny.exe "--shot=shots/s{n}.png"` shows the MAD Engine and Giant Steps logos,
"made with CRUX", the intro and the title "Granny", in the game's colours.

What it took (each with a test):

- The game's folders (`Granny::mounts`, `win32::platform::vfs`): the files stay flat in the
  game folder, the game sees `C:\Program Files\Granny\program` (itself), `...\DATA`
  (`DISK.n`) and `...\RES` (`ADVENT.cd<n>.RES/.IDX`, each read out of the image of CD n:
  `iso::IsoFile`). `ADVENT.000`, `ADVENT.RTS`, `SENTENCE.BIN` come from CD 1 (the same on
  every CD).
- `ADVENT.INI` (`src/ini.rs`): written at each start from the CD's, plus `[Dev] MultiRes=1`
  and `ResPath1..5` (the game's hard-disk mode: no CD is asked for).
- A screen of 256 colours: `GetDeviceCaps` by the mode the game set; the colours are GDI's
  (`CreatePalette`, `SelectPalette`, `RealizePalette` on the window's DC), the drawing is
  DirectDraw's: a primary surface without a DirectDraw palette shows GDI's system palette.
- C++ exceptions (`win32::platform::cxx_eh`, `recomp::rt::rt_catch`): the game throws and
  catches in normal flow (a scene's missing optional part). See "Learned".
- Imports: `CreateRectRgn(Indirect)`, `SelectClipRgn`, `SetSystemPaletteUse`,
  `GetSystemPaletteEntries`, `CreateBitmap(Indirect)`, `CreateIconIndirect`, `DestroyIcon`,
  `SetCursor` with the game's own pointers (`platform/cursor.rs`), `GetWindowPlacement`,
  `SetWindowPlacement`; `mmioOpenA` and `CreateFileA` on files in an image.

Not seen yet, to look at first:

- The menu and a scene: the run was only watched to the title (a click at 30 s and Enter at
  45 s were sent blind). `--input` to get through the intro, then the menu.
- A scene of another CD: whether the game shows its change-CD screen (`bunch_replace_disk`
  0x460bd0) for a moment in the hard-disk mode. If it does: a hook.
- The game's own mouse pointer was built but not seen (a screenshot does not hold the
  system's pointer).
- 9 pictures a second in the logos: the game's own pace or ours? (`--prof`, GUIDE 8a)
- Sound: the game writes DirectSound's primary buffer (22050 Hz, stereo, 16 bits); nothing
  was listened to.
- `DATA\*.$ST`, `ENTRY.$ST`, `MENU.$ST`, `DATA\SENTENCE.BIN` are looked for and not found:
  apparently normal (state files the game writes itself), not checked.

Reading the game's code: `rtools dis <exe> all` into a file, then search it for the address of
a string (the EXE holds its functions' names and source file names as text).
`rtools iso <image> --cat <path>` prints one file of an image.

15 imports are not implemented yet (the start names them): COMCTL32 `CreateToolbarEx`,
`ImageList_Create`, `ImageList_Remove`, `ImageList_ReplaceIcon`; KERNEL32 `FatalAppExitA`,
`GetNumberOfConsoleInputEvents`, `GetThreadTimes`, `PeekConsoleInputA`; USER32 `CloseWindow`,
`GetDoubleClickTime`, `RedrawWindow`; comdlg32 `CommDlgExtendedError`, `FindTextA`,
`GetSaveFileNameA`, `ReplaceTextA`.

## Open

- Next: stage 3 (sound and speech): its design first (German, for the user's approval), then
  its plan. Before it, the list "Not seen yet" above.
- For recomp_kit too (ask the user; the kit is not changed from here): C++ exceptions
  (`cxx_eh.rs`, `rt_catch`, the lifter's call), files out of images (`vfs.rs`,
  `iso::IsoFile`, `Game::mounts`), the 8-bit screen by GDI palettes, `cursor.rs`,
  `GetWindowPlacement`, `CreateMutexA`'s last error.
- A `throw` passes exception handlers that are not C++'s (`__try`/`__except` of the C
  runtime) without running them (a warning names the first). `__CxxFrameHandler` itself, the
  game's own copy, is never called.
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

- [x] the game opens its window (missing imports implemented in win32, or in this crate);
      logos, intro and title show (`--shot`)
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

- The game uses C++ exceptions where nothing is wrong: loading the scene MENU throws its
  error class {code 1, "MENU", 8} (0x40bb20), a `catch (...)` logs the function's name and
  throws again (0x401384, `throw;` is 0x489090 with 0, 0), the caller's `catch` takes code 1
  and goes on (0x40b022). Ending the game at `RaiseException` (as the framework did) can
  never get it to a picture.
- How a caught exception gets back into recompiled code without unwinding the host's stack:
  a guest call is a native call, so the catch block is run from the import (below
  everything, as Windows does), then `Cpu::stop = STOP_CATCH` makes every recompiled frame
  return, and the first caller above the catching frame calls the code the catch block
  returned and goes on as after its call. A function with an exception registration
  (anything with `fs:`) is therefore never inlined. Test: `crates/recomp/tests/catch.rs`.
- The game's colours never come through DirectDraw: no `IDirectDraw::CreatePalette`, no
  `SetPalette`. Black pictures were the sign.
- `ADVENT.INI` must hold `[Status] Inifile` (not 0), or the game throws at its start
  (0x483f66); the program folder is asked before the data path.
- `[Dev] MultiRes=1` is the developers' hard-disk mode and is what makes five CDs one: with
  it the game takes scene files `ADVENT.cd<n>.RES` from `ResPath<n>` and never asks a drive.
- The list folder is the program folder with its last part replaced by `DATA`
  (`replace_path` 0x482e30): the program must lie in a folder of its own for that, so the
  game is shown `...\Granny\program`.
