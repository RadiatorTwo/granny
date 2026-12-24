# PLAN — Granny

The way through: recomp_kit's docs/GUIDE.md. Tick off what is done, note what was learned.
Framework in `crates/`: copied from recomp_kit c426817 2026-12-24.

## Stages (each with its own design in docs/superpowers/specs)

1. The project, the launcher, installing from the image of CD 1 (this stage).
2. The game starts up to its first picture: missing Windows functions, DirectDraw in 2D, the
   game's files read from the five images without a visible change of CDs.
3. Sound and speech.
4. Better than the original: sharp scaling to today's resolutions, frame rate, window and
   full screen, saved games, the launcher in German and in the game's look.

## Open

- The game's registry key (`Identity::registry_key` is a guess: the EXE holds no key's name as
  plain text; `--trace-api` will show what it opens).
- `Identity::install_dir` ("C:\Program Files\Granny", from SETUP.INS) and whether the game
  wants its files flat in one folder, as they are installed now.
- The serial number of CD 1 (`Identity::cd`), if the game asks for it.

## 1. Start

- [ ] EXE's SHA-256 in `VERSIONS`, `Identity` filled in (title, exe, folder, registry key)
- [ ] functions found (`rtools missing <exe>` runs; or a Ghidra export in data/functions.json)
- [ ] every instruction supported (`rtools missing` lists none; new ones go into recomp with a test)
- [ ] imports listed (`rtools imports <exe>`); the missing ones noted at start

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

- [ ] setup from the CD or a CD image (`required`, `video_marker`)
- [ ] high resolution, widescreen, settings
- [ ] launcher in the game's look (`launcher/src/look.rs`)
- [ ] gamepad
- [ ] release (tag `v*`)

## Learned

(what was found out and why, dead ends included)
