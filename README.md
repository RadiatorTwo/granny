# Granny in Rust

Armed & Delirious (1997; in Germany "Granny - Die Oma im Schleudertrauma", elsewhere in
Europe "Dementia") recompiled to native code: your own copy of the game's EXE is translated to
the machine code of your computer when the program starts, and Windows and DirectX are
replaced by Rust code (OpenGL, winit, cpal, gilrs). Runs on 64-bit Windows and Linux.

Built with [recomp_kit](https://github.com/RadiatorTwo/recomp_kit).

## Playing

You need the game's five CDs as images (.iso, or .cue with its .bin): the German edition
"Granny" (1.10G) or the English one "Dementia" (1.11E). Download the release, unpack it and
start `granny-launcher.exe`. On its Game tab choose the image of CD 1; the other four are
found by their labels when they lie in the same folder or in folders beside it (each can
also be chosen by hand). Then Play.

Only the game's program and a few small files are installed, into `game_files`. The scenes
are read out of the images while you play, so the images have to stay where they are. One
edition is installed at a time: choose the other edition's CD 1 and the launcher changes
over, keeping each edition's saved games.

F10 in the game opens the port's settings.

## Building

```text
cargo build --release
cargo build --release --manifest-path launcher/Cargo.toml
```

## License

MIT (the code here). The game and its files belong to their owners and are not part of this
project.
