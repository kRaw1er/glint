//! Global shortcuts on macOS: chords that reach Glint while another app is in front.
//!
//! They go through Carbon's `RegisterEventHotKey`, which needs no Accessibility permission: the
//! system hands Glint only the chords it registered, never other typing. Registering, the presses
//! and unregistering all happen on the main thread, where the app's event loop runs.

use std::ffi::c_void;
use std::sync::Arc;

use rune::{Chord, ChordKey, ChordMod};

use super::Command;
use crate::keys::Act;

type OSStatus = i32;
type EventTargetRef = *mut c_void;
type EventHandlerRef = *mut c_void;
type EventHandlerCallRef = *mut c_void;
type EventRef = *mut c_void;
type EventHotKeyRef = *mut c_void;
type EventHandlerUPP = extern "C" fn(EventHandlerCallRef, EventRef, *mut c_void) -> OSStatus;

#[repr(C)]
struct EventTypeSpec {
    event_class: u32,
    event_kind: u32,
}

#[repr(C)]
#[derive(Default)]
struct EventHotKeyID {
    signature: u32,
    id: u32,
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> EventTargetRef;
    fn InstallEventHandler(
        target: EventTargetRef,
        handler: EventHandlerUPP,
        count: u32,
        types: *const EventTypeSpec,
        user_data: *mut c_void,
        out: *mut EventHandlerRef,
    ) -> OSStatus;
    fn RemoveEventHandler(handler: EventHandlerRef) -> OSStatus;
    fn RegisterEventHotKey(code: u32, modifiers: u32, id: EventHotKeyID, target: EventTargetRef, options: u32, out: *mut EventHotKeyRef) -> OSStatus;
    fn UnregisterEventHotKey(hotkey: EventHotKeyRef) -> OSStatus;
    fn GetEventParameter(event: EventRef, name: u32, kind: u32, actual_kind: *mut u32, size: usize, actual_size: *mut usize, data: *mut c_void) -> OSStatus;
}

const fn four(s: [u8; 4]) -> u32 {
    u32::from_be_bytes(s)
}

const K_EVENT_CLASS_KEYBOARD: u32 = four(*b"keyb");
const K_EVENT_HOT_KEY_PRESSED: u32 = 5;
const K_EVENT_PARAM_DIRECT_OBJECT: u32 = four(*b"----");
const TYPE_EVENT_HOT_KEY_ID: u32 = four(*b"hkid");
/// Marks the hot keys as Glint's.
const SIGNATURE: u32 = four(*b"GLNT");

const CMD_KEY: u32 = 1 << 8;
const SHIFT_KEY: u32 = 1 << 9;
const OPTION_KEY: u32 = 1 << 11;
const CONTROL_KEY: u32 = 1 << 12;

/// What the press handler needs: where to send the action.
struct Target {
    on_command: Arc<dyn Fn(Command) + Send + Sync>,
}

pub struct Hotkeys {
    target: *mut Target,
    handler: EventHandlerRef,
    registered: Vec<EventHotKeyRef>,
    /// What is registered now, to skip the work when nothing changed.
    applied: Vec<(Act, Chord)>,
}

// SAFETY: registered and changed on the main thread; only dropped elsewhere when the app quits,
// by `Desktop::shutdown`, while the main thread waits for it.
unsafe impl Send for Hotkeys {}

impl Hotkeys {
    pub fn start(on_command: Arc<dyn Fn(Command) + Send + Sync>) -> Option<Hotkeys> {
        let target = Box::into_raw(Box::new(Target { on_command }));
        let spec = EventTypeSpec { event_class: K_EVENT_CLASS_KEYBOARD, event_kind: K_EVENT_HOT_KEY_PRESSED };
        let mut handler: EventHandlerRef = std::ptr::null_mut();
        // SAFETY: `target` stays alive until the handler is removed in `drop`.
        let err = unsafe { InstallEventHandler(GetApplicationEventTarget(), on_hotkey, 1, &spec, target.cast(), &mut handler) };
        if err != 0 {
            dlog!("global shortcuts: InstallEventHandler failed ({err})");
            // SAFETY: made by `Box::into_raw` above and not handed to anyone.
            drop(unsafe { Box::from_raw(target) });
            return None;
        }
        Some(Hotkeys { target, handler, registered: Vec::new(), applied: Vec::new() })
    }

    /// Registers exactly `wanted`. Returns the actions whose chord another app already holds.
    pub fn set(&mut self, wanted: Vec<(Act, Chord)>) -> Vec<Act> {
        if wanted == self.applied {
            return Vec::new();
        }
        self.unregister_all();
        let mut busy = Vec::new();
        for (act, chord) in &wanted {
            let Some((code, mods)) = carbon_key(chord) else {
                busy.push(*act);
                continue;
            };
            let Some(index) = Act::ALL.iter().position(|a| a == act) else { continue };
            let id = EventHotKeyID { signature: SIGNATURE, id: index as u32 };
            let mut hotkey: EventHotKeyRef = std::ptr::null_mut();
            // SAFETY: plain Carbon call; the reference is kept to unregister it.
            let err = unsafe { RegisterEventHotKey(code, mods, id, GetApplicationEventTarget(), 0, &mut hotkey) };
            if err == 0 {
                self.registered.push(hotkey);
            } else {
                dlog!("global shortcut {chord} for {} not registered ({err})", act.id());
                busy.push(*act);
            }
        }
        self.applied = wanted;
        busy
    }

    fn unregister_all(&mut self) {
        for hotkey in self.registered.drain(..) {
            // SAFETY: each was returned by `RegisterEventHotKey` and is unregistered once.
            unsafe { UnregisterEventHotKey(hotkey) };
        }
    }
}

impl Drop for Hotkeys {
    fn drop(&mut self) {
        self.unregister_all();
        // SAFETY: the handler was installed in `start` with `target`, which is freed only after
        // the handler is gone.
        unsafe {
            RemoveEventHandler(self.handler);
            drop(Box::from_raw(self.target));
        }
    }
}

extern "C" fn on_hotkey(_call: EventHandlerCallRef, event: EventRef, user_data: *mut c_void) -> OSStatus {
    let mut id = EventHotKeyID::default();
    // SAFETY: reads the hot key id of a hot key event into a value of its type.
    let err = unsafe {
        GetEventParameter(event, K_EVENT_PARAM_DIRECT_OBJECT, TYPE_EVENT_HOT_KEY_ID, std::ptr::null_mut(), size_of::<EventHotKeyID>(), std::ptr::null_mut(), (&raw mut id).cast())
    };
    if err != 0 || id.signature != SIGNATURE {
        return err;
    }
    if let Some(act) = Act::ALL.get(id.id as usize) {
        // SAFETY: `user_data` is the `Target` given in `start`, alive while the handler is.
        let target = unsafe { &*user_data.cast::<Target>() };
        (target.on_command)(Command::Key(*act));
    }
    0
}

/// The Carbon key code and modifiers of `chord`, by the key's place on a US keyboard.
fn carbon_key(chord: &Chord) -> Option<(u32, u32)> {
    let code = match chord.key() {
        ChordKey::Char(c) => char_code(c)?,
        ChordKey::Left => 123,
        ChordKey::Right => 124,
        ChordKey::Down => 125,
        ChordKey::Up => 126,
        ChordKey::Home => 115,
        ChordKey::End => 119,
        ChordKey::PageUp => 116,
        ChordKey::PageDown => 121,
        ChordKey::Delete => 117,
        ChordKey::Function(n) => function_code(n)?,
        _ => return None,
    };
    let mut mods = 0;
    if chord.has(ChordMod::Primary) || chord.has(ChordMod::Super) {
        mods |= CMD_KEY;
    }
    if chord.has(ChordMod::Ctrl) {
        mods |= CONTROL_KEY;
    }
    if chord.has(ChordMod::Alt) {
        mods |= OPTION_KEY;
    }
    if chord.has(ChordMod::Shift) {
        mods |= SHIFT_KEY;
    }
    Some((code, mods))
}

fn char_code(c: char) -> Option<u32> {
    Some(match c.to_ascii_lowercase() {
        'a' => 0,
        's' => 1,
        'd' => 2,
        'f' => 3,
        'h' => 4,
        'g' => 5,
        'z' => 6,
        'x' => 7,
        'c' => 8,
        'v' => 9,
        'b' => 11,
        'q' => 12,
        'w' => 13,
        'e' => 14,
        'r' => 15,
        'y' => 16,
        't' => 17,
        '1' => 18,
        '2' => 19,
        '3' => 20,
        '4' => 21,
        '6' => 22,
        '5' => 23,
        '=' => 24,
        '9' => 25,
        '7' => 26,
        '-' => 27,
        '8' => 28,
        '0' => 29,
        ']' => 30,
        'o' => 31,
        'u' => 32,
        '[' => 33,
        'i' => 34,
        'p' => 35,
        'l' => 37,
        'j' => 38,
        '\'' => 39,
        'k' => 40,
        ';' => 41,
        '\\' => 42,
        ',' => 43,
        '/' => 44,
        'n' => 45,
        'm' => 46,
        '.' => 47,
        ' ' => 49,
        '`' => 50,
        _ => return None,
    })
}

fn function_code(n: u8) -> Option<u32> {
    const CODES: [u32; 20] = [122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111, 105, 107, 113, 106, 64, 79, 80, 90];
    CODES.get(usize::from(n).checked_sub(1)?).copied()
}
