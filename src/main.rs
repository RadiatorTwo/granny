//! Granny recompiled to native code with recomp_kit.
//!
//! ```text
//! granny [path to the EXE]     the game (default: game_files next to the program)
//! ```

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    win32::run(&granny::GAME)
}
