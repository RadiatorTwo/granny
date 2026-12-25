# PLAN — Granny

The way through: recomp_kit's docs/GUIDE.md. Tick off what is done, note what was learned.
Framework in `crates/`: copied from recomp_kit c426817 2026-12-24.

## Stages (each with its own design in docs/superpowers/specs)

1. The project, the launcher, installing from the image of CD 1. **Done** (2026-12-25).
2. The game starts up to its first picture: missing Windows functions, DirectDraw in 2D, the
   game's files read from the five images without a visible change of CDs. **Done**
   (2026-12-25): the logos, the intro and the title show; see "Stage 3 starts here".
3. Sound and speech. **Done** (2026-12-25) without a design: the framework's DirectSound
   plays the game's own mix; the user listened (logos, intro, opening scenes) and found it
   right.
4. Better than the original: sharp scaling to today's resolutions, frame rate, window and
   full screen, saved games, the launcher in German and in the game's look.

5. Other languages: the English edition "Dementia" (design
   `docs/superpowers/specs/2026-12-25-andere-sprachen-design.md`, plan
   `docs/superpowers/plans/2026-12-25-andere-sprachen.md`). **Done** (2026-12-25) but for what
   only a hand can try, see "Open".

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

Seen since (2026-12-25, before stage 3's design):

- The menu shows 72 s after the start (the logos and the intro cannot be clicked away) and
  answers: `--input="80000:click@227,180*400"` is "Neues Spiel". The opening scenes play
  (the kitchen, the letter) and end in the kitchen, waiting for the player (150 s).
  Three faults were in the way, see "Learned": input went to a hidden window,
  `GetDoubleClickTime` was missing, a switch of 709 cases was read to its 512th.
- Sound: `--audio-out=file.wav` holds sound through the logos, the intro and the scenes,
  speech included by its levels, without a gap, a click or a repeated block; in the menu and
  in the waiting kitchen it is silent. The user listened (2026-12-25): it sounds right. The game mixes itself (a thread of its own,
  `MIXER.cpp`) into DirectSound's primary buffer; `win32::platform::dsound` plays that.
- Clicks of `--input` need `*400`: the game takes its 9 pictures a second, a click of 100 ms
  can fall between two.

Not seen yet:

- A scene of another CD: whether the game shows its change-CD screen (`bunch_replace_disk`
  0x460bd0) for a moment in the hard-disk mode. If it does: a hook.
- The game's own mouse pointer in motion: it shows in the menu and follows the mouse (two
  screenshots, two poses); whether its animation runs smoothly is the user's to see.
- 9 pictures a second everywhere (logos, menu, scenes) are the game's own pace: `--prof`
  shows every thread waiting (`WaitForSingleObject`, `WaitForMultipleObjects` 18 times in
  2 s, `GetMessageA`), no time in our code or the game's. It is the pace of the animations
  and stays (the user, 2026-12-25); what follows the mouse does not wait for it, see
  "Frame rate" under "Open". The stops of 3 to 8 s when a scene loads (sound goes on)
  were not measured: reading 600 MB files out of raw images is the suspect.
- The kitchen played by hand: walking, the things to click, speech on a click.
- `DATA\*.$ST` (`MENU.$ST`, `VVI2.$ST`, `VVK2.$ST`...): opened for writing (disposition 2)
  when a scene is left: the scene's state, written by the game. Where they land was not
  looked at.

Reading the game's code: `rtools dis <exe> all` into a file, then search it for the address of
a string (the EXE holds its functions' names and source file names as text).
`rtools iso <image> --cat <path>` prints one file of an image.

10 imports are not implemented yet (the start names them): COMCTL32 `CreateToolbarEx`,
`ImageList_Create`, `ImageList_Remove`, `ImageList_ReplaceIcon`; KERNEL32 `FatalAppExitA`,
`GetNumberOfConsoleInputEvents`, `GetThreadTimes`, `PeekConsoleInputA`; comdlg32
`FindTextA`, `ReplaceTextA`.

## Open

- Other languages (stage 5, 2026-12-25). Seen in scripted runs with the English images: the
  change from German (saves into `aside-German`), the menu "Dementia", a new game up to the
  kitchen, the inventory, saving as "Oma" (our dialog in English), the line of a drag (the
  hook, through the address map), F10 in English, the launcher "Dementia" in English; then
  back to German: `test.SAV` and the scene states back, the English ones in `aside-English`.
  **Not tried:** choosing an image of the other edition in the launcher by hand (the code path
  `choose_disc`; the scripted runs wrote `launcher.cfg`), loading a save in English, a scene of
  another CD, and whether a save of one edition loads in the other (they are kept apart).
  - The folder for the edition set aside holds all its files, not the saves alone (the design
    said `saves-<Sprache>`): so nothing is deleted and no file of the other edition stays.
  - 60 of 3933 paired functions differ between 1.10G and 1.11E; none is hooked. `symbols.txt`
    is by German addresses (`Us`).
  - recomp_kit has the framework changes (2026-12-25, local commit, not pushed): `Edition`,
    `setup` (editions, the change), `vfs::on_disc`, the launcher, `rtools vermatch --pairs`
    seeding the other EXE; GUIDE section 9, LESSONS, the template's `editions: &[]` (the
    template was not built: it builds only as a project of its own).

- Frame rate (stage 4, 2026-12-25; the user: the animations must not run faster, only the
  mouse is to be smooth, above all the line of a drag). The game's clock (0x42a9f0) is 9
  pictures a second; a picture is composed right after the one before was shown, then waits.
  - The pointer was smooth already: the game draws it at every WM_MOUSEMOVE (0x419130) and
    we show that at the next `GetMessageA` (scripted moves 10 ms apart in the menu: 108
    pictures a second).
  - The line of a drag (hold the button on a thing, the chair on the right in the save
    "test": `click@590,400*13500` with `move@` items) was drawn once per picture, from where
    the mouse was a picture ago, with the pointer hidden. `src/hooks.rs` now runs the game's
    own function (0x433370) again whenever the mouse moved, on the picture that is on the
    screen, and once more just before a picture is shown. Measured with moves 10 ms apart:
    94 pictures a second during the drag (9 before), the line drawn ~116 times a second, the
    game's own pictures still 9 a second (0x403540 counted with `--count`). Screenshots: one
    line, no trace of older ones, the pointer back after the button is up. **The user's to
    see with a real mouse.**
  - The game's loops that wait for a picture spin (0x412be0 on 0x412ac0: 3.4 million calls a
    second during a drag, a core busy). During a drag they now rest a millisecond a round
    (`win32::platform::pause`, new: sleeps with the turn given away; in recomp_kit too, local). Other
    such waits (scripts, 585 000 calls in the second a save loads) still spin: not looked at.
  - Not done: anything else that follows the mouse only once per picture (none known; the
    text under the mouse, if there is one, was not looked at).
- The inventory (2026-12-25; the user's report: a click on the picture that shows with the
  mouse in the top left corner crashed, `ImageList_Create` was missing). `Graninv.cpp` makes a
  window of its own (class "GVClass", 168x160 at 462,310) with a SysListView32 of the things
  carried and a toolbar of five buttons, the first "Spiel speichern": that is where saving
  is. `win32::platform::comctl` (new, general) keeps image lists, the list and the toolbar and
  draws the window as a panel over the picture (`window::set_panel`, under the overlays);
  clicks go to the game as NM_CLICK / NM_RCLICK / WM_COMMAND, a button's name is asked with
  TTN_NEEDTEXT. Seen in a scripted run: the panel with its five buttons, the name "Spiel
  speichern" under the mouse, the save dialog from the first button, the close box, the
  list's two notifications arriving. **Not seen: a thing in the list** (the inventory is
  empty at the start and the script's clicks in the kitchen picked nothing up): pictures,
  names, taking (left click) and looking (right click) are the user's to try. The caption
  is empty (the game's text "INVNAME" is). The other four buttons are untried. Saving a
  game with a typed name and loading it again: untried.
- recomp_kit has the whole of `crates/win32` as of 2026-12-25 (its a581186, local): `comctl`,
  the panel, the German letters, and with them the file dialogs and the two pointer fixes
  (the same files). Later framework changes: ask the user again.
- Scripted runs skip the logos and the intro with `char@1b` (the game reads Escape as
  WM_CHAR, a scripted `Escape` is the key alone): six of them from 3 s on, two seconds
  apart, bring the menu after 15 s instead of 72; seven more after "Neues Spiel" (16 s)
  bring the kitchen by 44 s. The inventory: `move@3,3`, then `click@50,35`.
- Stage 4 (better than the original): design
  `docs/superpowers/specs/2026-12-25-besser-als-das-original-design.md` (approved by the
  user 2026-12-25: quality before speed, no gamepad), plan
  `docs/superpowers/plans/2026-12-25-besser-als-das-original.md` (tick off there). The list
  "Not seen yet" above is its point 6.
  - Step 1 done: scaling (`display::Scaling`: Sharp by default, Whole, Smooth; the blit
    shader's `sharp`, `window::fit`) and the settings menu on F10 (page "Anzeige":
    fullscreen, window size, scaling), its words through `Game::text` (`options::word`), the
    overlay's pixel letters enlarged as the frame. Seen at 1920x1080 (three values) and
    1280x960 (Sharp and Whole the same pixels). No VSync row: `frame_limit::vsync` only acts
    through `pace`, which this game (9 pictures a second) does not call. Whether the game
    uses F10 itself was not looked up (it never sees the key now).
  - Step 2 done but for RESCUE.SAV: `Identity::game_files` takes `*.SAV` and `*.$ST`
    (`setup::matching`), so the launcher's backup holds the saves. Scripted: the inventory's
    second button (`click@497,335`) saves, `text@Oma`, `Enter`; again: "Diesen Spielstand
    gibt es schon. Ersetzen?", `Enter` is Ja; the first button (`click@476,335`) loads. The
    inventory closes after either. When the game writes `RESCUE.SAV` was not seen. (The note
    above that the first button saves is wrong: it loads.)
  - Step 3 done, the look waiting for the user's word: the launcher's words go through
    `Game::text` (`t`, `fill`), Granny's German is `src/german.rs`; the start window's fixed
    lines too. `launcher/src/look.rs`: the menu's violet wall, leaning lilac capitals, orange
    hearts, blossoms, an icon. The Game tab scrolls and cuts long paths; `--tab=N` shows a
    tab at the start (GUI clicks do not reach the launcher). Still English: `win32::setup`'s
    error messages (about 60, with values in them) and progress lines Granny never shows.
    No font of its own (egui's): a free hand-lettered one would need a file and its licence.
  - Step 4: there is no loading pause. The "stops of 3 to 8 s" are staging with the sound
    going on (measured: `--prof` shows every thread waiting and no reading, `--audio-out`
    sound throughout): a fade to black and 10.6 s of black before the kitchen (the user,
    2026-12-25: intended), the letter as a still for 8.4 s. `perf`'s "longest" counts the time
    between two pictures shown, and an unchanged picture is not shown again. The settings
    menu's pause shows there too. The inventory's buttons: 1 Spiel laden, 2 Spiel speichern,
    3 Optionsbildschirm (opens the game's option screen), 4 Abspann, 5 Spiel beenden (4 and
    5 not clicked). Left for playing by hand: a scene of another CD, a thing in the
    inventory, the look of the launcher and the drag's line with a real mouse.
  - recomp_kit has all of it (2026-12-25, pushed): the nine changed files of `crates/win32`
    and `crates/launcher`, GUIDE 8f and 8g. Later framework changes: ask the user again.
- recomp_kit has everything of the framework up to here (2026-12-25: stages 1 and 2 taken
  over whole, then the main window, the three USER32 imports and the big jump tables, with
  two entries in its LESSONS.md). `WM_SETCURSOR` before each mouse message
  (`user32::set_cursor_lparam`) followed with the inventory's commit.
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
- [x] the main menu shows (`--shot`)
- [x] the menu answers to the mouse (`--input`); keys not tried

## 3. Playing

- [x] the first scene starts (the opening plays by itself up to the kitchen)
- [ ] the first scene played by hand
- [x] sound, music, speech (heard by the user in the opening)
- [x] saving and loading (scripted: a name of one's own, replacing, loading)
- [ ] the whole game played through

## 4. Port

- [x] setup from the image of CD 1 (`z_archive`: the nine files of `GERMAN/DATA.Z`); the
      five images found by their labels (`discs`), kept by the launcher
- [x] sharp scaling to any window, settings (F10); no widescreen (fixed 640x480 pictures)
- [x] launcher in German and in the game's look (`launcher/src/look.rs`; the user's to judge)
- gamepad: dropped (a mouse adventure; the user, 2026-12-25)
- [x] release (tag `v*`): v0.1.0 on 2026-12-25, built by `build.yml` (Windows and Linux; the
      Linux build is unplayed)

## Learned

(what was found out and why, dead ends included)

- Loading and saving are Windows' own file dialogs (the user's find: "the dialogs do not
  open"): script commands of the game (0x46825a save, 0x4682b3 load) call 0x428e30 and
  0x428c80, which fill an OPENFILENAME (filter `*.sav`, folder `...\DATA`, extension `sav`, a
  hook 0x4289f0 that only centres the window) for `GetSaveFileNameA` / `GetOpenFileNameA`. The
  kit answered the second with "cancelled" and had no first. Now `win32::platform::dialog::file`:
  a dialog of ours (the saves, a name, two buttons), its words by `Game::text` (German here),
  its colours by `Game::palette` (the menu's violet).
- The game calls them from the thread its scenes run in, not the window's (which goes on
  taking messages): a dialog opened there was neither drawn (`window::set_overlay` did
  nothing off the window's thread) nor given any input (the game took it). Now the overlay is
  handed over at the next pump, and while such a dialog is open the window thread passes keys
  and the mouse on to it (`user32::dialog_off_thread`). The system's pointer shows while a
  dialog is open: the game, which draws its own, stands still.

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
- The game's first window is a disabled popup of no size with `DefWindowProc` as its
  procedure (0x484edb, style 0x88000000: the owner of the real one, 0x484ca0). Taken as the
  main window it swallowed every click and key: the menu never answered. The main window is
  the first top-level one that is not disabled.
- "call to unknown address 0x46728d", 30 s into the kitchen: case 0x203 of the script
  interpreter's switch (0x46282f, 709 cases, table 0x468f27). Jump tables were read for 512
  entries at most; a case only the entries behind name was never decoded.
- The game's pointer (a small figure) is drawn by the game into its picture, not by Windows:
  on `WM_SETCURSOR` over the client area the window procedure (0x4869bc) calls 0x41a0e0,
  which hides Windows' pointer (`ShowCursor(0)`) and switches its own on. Windows sends
  `WM_SETCURSOR` before every mouse message; we sent none, so there was no pointer at all
  in the game (the user's find). Now sent when a mouse message is taken from the queue.
- With the focus the game's pointer stood still (the user's find): a pointer the game hides
  is caught by the window while it has the focus, and winit holds a caught hidden pointer in
  the window's centre on Windows. Granny draws its own pointer everywhere, so `on_start`
  says `window::cursor_drawn(true)`: hidden, never caught. A scripted run (`--input`) never
  catches the pointer and so never showed this.
