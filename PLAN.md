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

`granny.exe --trace-api` (2026-12-25): the game is installed from the image of CD 1, 4988
functions compiled in 1.6 s, the EXE runs its C start-up and then ends on its own:

```text
api GetStartupInfoA from 0x48bd5b
api GetModuleHandleA from 0x48bd7c
api CreateMutexA from 0x48407f
api GetLastError from 0x484093
... (critical sections: the C library closing down)
api ExitProcess from 0x48b9ee
ExitProcess(0)
```

Most likely its "am I running already?" check: `CreateMutexA`, then `GetLastError` must not
be ERROR_ALREADY_EXISTS (183). Look at what `GetLastError` answers after `CreateMutexA` here
(a value left from an earlier call?) and at the code after 0x484093. Not looked into in stage 1.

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

- Next: the design for stage 2 (docs/superpowers/specs), then its plan. Stage 1's design and
  plan are there as the pattern (German, for the user).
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
