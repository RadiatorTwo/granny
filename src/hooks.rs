//! Game functions replaced by Rust functions. A hook gets the guest's registers (`Cpu`); its
//! arguments are on the guest stack above the return address (`win32::platform::arg(c, k)`).
//! `call_original(c, address)` runs the game's own function (it pops the return address
//! itself); a hook that does not call it must pop the return address (and, for stdcall, the
//! arguments) and set eax itself.
//!
//! Addresses are the reference version's (`Us(0x...)`), `.at()` gives their place in the
//! version that runs. Write what you learn about each function into data/symbols.txt.

use recomp::rt::{Cpu, EAX, ECX, ESP, Hook, call_original};
use recomp::ver::Us;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use win32::platform::{guest_call, mem};

/// Every hook: (address in the version that runs, function).
pub fn all() -> Vec<(u32, Hook)> {
    let table: &[(Us, Hook)] = &[
        (DRAG_LINE, drag_line),
        (FRAME_SHOW, frame_show),
        (FRAME_STEP, frame_step),
    ];
    table.iter().map(|&(a, h)| (a.at(), h)).collect()
}

// ---- the line of a drag follows the mouse -------------------------------------------------------
//
// The game shows 9 pictures a second (its clock, 0x42a9f0), and that is the pace of its
// animations: it stays. A picture is composed right after the one before it was shown and
// then waits for the clock. The pointer does not wait: the game draws it at every mouse
// message. But while something is dragged the pointer is hidden, and the line from the thing
// to the mouse with its two end marks is drawn by a function that runs once per picture
// (DRAG_LINE): the line followed the mouse at 9 pictures a second, one picture late.
//
// Here the line alone is drawn again whenever the mouse has moved: onto the picture that is
// on the screen (kept without its line), by the game's own function, and shown at once. The
// picture being composed is put back afterwards, and gets its line anew just before it is
// shown, so the line is never where the mouse was a picture ago.

/// Draws the line of a drag and its end marks into the picture being composed, from the mouse's
/// place now; registered while the button is held (0x434190), run once per picture.
const DRAG_LINE: Us = Us(0x433370);
/// The composed picture is shown and the next one begun (the frame object's, ecx; only called
/// when the clock says so).
const FRAME_SHOW: Us = Us(0x403540);
/// One step of composing the picture, or showing it if it is ready and the clock says so.
/// Callers that wait for a picture call this in a loop.
const FRAME_STEP: Us = Us(0x412ac0);
/// (surface, x, y, w, h, &pitch, &height) -> the pixels
const SURF_LOCK: Us = Us(0x41cdd0);
/// (surface, pixels)
const SURF_UNLOCK: Us = Us(0x41d1a0);
/// (to, from, x, y, w, h, from x, from y, transparent)
const SURF_BLIT: Us = Us(0x41c5a0);

/// The frame object (0 before it is made); its dword 4 is the step of composing, 12: ready.
const FRAME: Us = Us(0x5f3378);
const READY: u32 = 12;
/// The two pictures the game composes in (surfaces), and which one was shown last (0 or 1): the
/// other one is composed and shown next.
const PICTURES: Us = Us(0x6b8ee8);
const PICTURE_SHOWN: Us = Us(0x6b8f04);
/// The screen's surface and where the picture lies on it.
const SCREEN: Us = Us(0x6b8f00);
const SCREEN_X: Us = Us(0x6b8f18);
const SCREEN_Y: Us = Us(0x6b8f1c);
/// The mouse as the window procedure last saw it: x, y and the buttons held (1: left).
const MOUSE_X: Us = Us(0x6dc4e0);
const MOUSE_Y: Us = Us(0x6dc4e4);
const MOUSE_HELD: Us = Us(0x6dc518);
/// Whether the game draws its pointer (it is hidden during a drag).
const POINTER_ON: Us = Us(0x4c8774);

const W: usize = 640;
const H: usize = 480;

struct Drag {
    /// The picture being composed, before and after the game drew the line into it (None: it
    /// has no line).
    line: Option<(Vec<u8>, Vec<u8>)>,
    /// The picture on the screen without its line.
    shown: Option<Vec<u8>>,
    /// Where the mouse was when the line on the screen was drawn.
    at: (u32, u32),
}

static DRAG: Mutex<Drag> = Mutex::new(Drag {
    line: None,
    shown: None,
    at: (0, 0),
});

/// Set while the game's function is run from here: the hook only passes it on.
static AGAIN: AtomicBool = AtomicBool::new(false);

fn mouse() -> (u32, u32) {
    (mem().rd32(MOUSE_X.at()), mem().rd32(MOUSE_Y.at()))
}

/// A drag goes on: the button is held and the pointer hidden.
fn dragging() -> bool {
    mem().rd32(MOUSE_HELD.at()) & 1 != 0 && mem().rd32(POINTER_ON.at()) == 0
}

/// The surface the next picture is composed in.
fn picture() -> u32 {
    let m = mem();
    m.rd32(PICTURES.at() + 4 * (m.rd32(PICTURE_SHOWN.at()) ^ 1))
}

/// Run `f` on a surface's pixels (their address and pitch), locked by the game's own functions.
fn locked(c: &mut Cpu, surface: u32, f: impl FnOnce(u32, u32)) {
    c.r[ESP] -= 8;
    let out = c.r[ESP];
    let args = [surface, 0, 0, W as u32, H as u32, out, out + 4];
    let pixels = guest_call(c, SURF_LOCK.at(), &args);
    if pixels != 0 {
        f(pixels, mem().rd32(out));
        guest_call(c, SURF_UNLOCK.at(), &[surface, pixels]);
    }
    c.r[ESP] += 8;
}

fn read(c: &mut Cpu, surface: u32) -> Vec<u8> {
    let mut v = vec![0; W * H];
    locked(c, surface, |p, pitch| {
        for (y, row) in v.chunks_exact_mut(W).enumerate() {
            row.copy_from_slice(mem().slice(p + y as u32 * pitch, W));
        }
    });
    v
}

fn write(c: &mut Cpu, surface: u32, v: &[u8]) {
    locked(c, surface, |p, pitch| {
        for (y, row) in v.chunks_exact(W).enumerate() {
            mem().slice(p + y as u32 * pitch, W).copy_from_slice(row);
        }
    });
}

/// The game's function draws the line, from the mouse's place now.
fn draw_line(c: &mut Cpu) {
    AGAIN.store(true, Ordering::Relaxed);
    guest_call(c, DRAG_LINE.at(), &[]);
    AGAIN.store(false, Ordering::Relaxed);
    DRAG.lock().unwrap().at = mouse();
}

/// A whole picture onto the screen, at once. (The game shows only the part of a picture that
/// changed since the last one, which does not know of the lines drawn in between.)
fn show(c: &mut Cpu, surface: u32) {
    let m = mem();
    let (x, y) = (m.rd32(SCREEN_X.at()), m.rd32(SCREEN_Y.at()));
    let args = [m.rd32(SCREEN.at()), surface, x, y, W as u32, H as u32, 0, 0, 0];
    guest_call(c, SURF_BLIT.at(), &args);
    win32::platform::ddraw::show_pending();
}

/// The picture being composed gets its line: kept with and without it.
fn drag_line(c: &mut Cpu) {
    if AGAIN.load(Ordering::Relaxed) {
        return call_original(c, DRAG_LINE.at());
    }
    let surface = picture();
    let before = read(c, surface);
    call_original(c, DRAG_LINE.at());
    let eax = c.r[EAX];
    let after = read(c, surface);
    c.r[EAX] = eax;
    DRAG.lock().unwrap().line = (before != after).then_some((before, after));
}

/// The composed picture is shown: its line is drawn anew first, from where the mouse is now.
fn frame_show(c: &mut Cpu) {
    let this = c.r[ECX];
    let line = DRAG.lock().unwrap().line.take();
    let mut redrawn = None;
    match line {
        Some((before, after)) if dragging() => {
            let surface = picture();
            // without the line: what the game's function changed, as it was before
            let mut plain = read(c, surface);
            for (p, (b, a)) in plain.iter_mut().zip(before.iter().zip(&after)) {
                if b != a {
                    *p = *b;
                }
            }
            write(c, surface, &plain);
            DRAG.lock().unwrap().shown = Some(plain);
            draw_line(c);
            redrawn = Some(surface);
        }
        _ => DRAG.lock().unwrap().shown = None,
    }
    c.r[ECX] = this;
    call_original(c, FRAME_SHOW.at());
    if let Some(surface) = redrawn {
        let eax = c.r[EAX];
        show(c, surface);
        c.r[EAX] = eax;
    }
}

/// While the composed picture waits for the clock: the line of the picture on the screen
/// follows the mouse. (The game's loops that wait for a picture spin; during a drag they rest
/// a millisecond here instead.)
fn frame_step(c: &mut Cpu) {
    call_original(c, FRAME_STEP.at());
    let m = mem();
    let frame = m.rd32(FRAME.at());
    if frame == 0 || m.rd32(frame + 4) != READY {
        return;
    }
    let shown = {
        let mut d = DRAG.lock().unwrap();
        if d.line.is_none() {
            return;
        }
        if dragging() && d.at != mouse() {
            d.shown.take()
        } else {
            None
        }
    };
    let eax = c.r[EAX];
    match shown {
        Some(plain) => {
            let surface = picture();
            let composed = read(c, surface);
            write(c, surface, &plain);
            draw_line(c);
            show(c, surface);
            write(c, surface, &composed);
            DRAG.lock().unwrap().shown = Some(plain);
        }
        None => win32::platform::pause(Duration::from_millis(1)),
    }
    c.r[EAX] = eax;
}
