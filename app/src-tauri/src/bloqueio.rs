//! Key lock: the app discards every key on the PC until it is unlocked (with the mouse).
//!
//! A Windows keyboard hook (WH_KEYBOARD_LL) discards each key before it reaches
//! any program. The hook only exists while the lock is on (otherwise it costs nothing)
//! and goes away by itself if the app closes or crashes. It applies to every keyboard on the PC, on any connection.
//! It does not block: Ctrl+Alt+Del (Windows does not allow it), Fn shortcuts handled by the keyboard itself
//! and keys sent to administrator windows (Windows does not pass those through the hook).

use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, PeekMessageW, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, HC_ACTION,
    KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED, MSG, PM_NOREMOVE, WH_KEYBOARD_LL, WM_KEYDOWN, WM_QUIT, WM_SYSKEYDOWN,
};

static LIGADO: AtomicBool = AtomicBool::new(false);
static FIO: AtomicU32 = AtomicU32::new(0);
static SAIDA: Mutex<Option<mpsc::Sender<(&'static str, bool)>>> = Mutex::new(None);

pub type Emitir = Arc<dyn Fn(Value) + Send + Sync>;

pub fn ligado() -> bool { LIGADO.load(Ordering::SeqCst) }

pub fn estado() -> Value {
    json!({ "t": "bloqueio", "on": ligado() })
}

/// Turns the lock on. `emitir` receives the pressed keys, for the drawing to show.
pub fn ligar(emitir: Emitir) -> Value {
    if ligado() { return estado(); }
    // keys leave the hook through a channel: the hook has to answer Windows quickly
    let (tx, rx) = mpsc::channel::<(&'static str, bool)>();
    *SAIDA.lock().unwrap() = Some(tx);
    std::thread::spawn(move || {
        for (code, down) in rx { emitir(json!({ "t": "tecla", "code": code, "down": down })); }
    });

    let (pronto_tx, pronto_rx) = mpsc::channel::<bool>();
    std::thread::spawn(move || unsafe {
        let mut msg: MSG = std::mem::zeroed();
        // creates this thread's message queue before publishing the id (PostThreadMessage needs it)
        PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
        FIO.store(GetCurrentThreadId(), Ordering::SeqCst);
        let gancho = SetWindowsHookExW(WH_KEYBOARD_LL, Some(gancho), GetModuleHandleW(std::ptr::null()), 0);
        if gancho.is_null() {
            FIO.store(0, Ordering::SeqCst);
            *SAIDA.lock().unwrap() = None;
            let _ = pronto_tx.send(false);
            return;
        }
        LIGADO.store(true, Ordering::SeqCst);
        let _ = pronto_tx.send(true);
        let eu = GetCurrentThreadId();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {}
        UnhookWindowsHookEx(gancho);
        // exited without desligar() (error in the loop): clears the state, without touching a new lock that may have started
        if FIO.compare_exchange(eu, 0, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            LIGADO.store(false, Ordering::SeqCst);
            *SAIDA.lock().unwrap() = None;
        }
    });
    if pronto_rx.recv_timeout(Duration::from_secs(2)) != Ok(true) {
        return json!({ "t": "bloqueio", "on": false, "erro": "Windows didn’t allow the app to lock the keys." });
    }
    estado()
}

pub fn desligar() -> Value {
    LIGADO.store(false, Ordering::SeqCst);
    *SAIDA.lock().unwrap() = None;
    let fio = FIO.swap(0, Ordering::SeqCst);
    if fio != 0 { unsafe { PostThreadMessageW(fio, WM_QUIT, 0, 0); } }
    json!({ "t": "bloqueio", "on": false })
}

unsafe extern "system" fn gancho(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && LIGADO.load(Ordering::SeqCst) {
        let k = &*(l as *const KBDLLHOOKSTRUCT);
        // keys injected by programs (shortcuts, screen readers) pass; only physical keys are blocked
        if k.flags & LLKHF_INJECTED == 0 {
            // 0x200 in the code: the fake Ctrl Windows sends together with AltGr
            if k.scanCode & 0x200 == 0 {
                if let Some(c) = codigo(k.scanCode & 0xFF, k.flags & LLKHF_EXTENDED != 0) {
                    let down = w as u32 == WM_KEYDOWN || w as u32 == WM_SYSKEYDOWN;
                    if let Ok(s) = SAIDA.try_lock() { if let Some(tx) = s.as_ref() { let _ = tx.send((c, down)); } }
                }
            }
            return 1;
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, w, l)
}

/// Scan code (set 1) → key name as the browser uses it (KeyboardEvent.code).
/// Does not depend on the Windows layout (ABNT2, US…), same as the drawing.
fn codigo(sc: u32, ext: bool) -> Option<&'static str> {
    const LINHA: [&str; 0x59] = [
        "", "Escape", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9", "Digit0", "Minus", "Equal", "Backspace", "Tab",
        "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyY", "KeyU", "KeyI", "KeyO", "KeyP", "BracketLeft", "BracketRight", "Enter", "ControlLeft", "KeyA", "KeyS",
        "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK", "KeyL", "Semicolon", "Quote", "Backquote", "ShiftLeft", "Backslash", "KeyZ", "KeyX", "KeyC", "KeyV",
        "KeyB", "KeyN", "KeyM", "Comma", "Period", "Slash", "ShiftRight", "", "AltLeft", "Space", "CapsLock", "F1", "F2", "F3", "F4", "F5",
        "F6", "F7", "F8", "F9", "F10", "Pause", "ScrollLock", "", "", "", "", "", "", "", "", "",
        "", "", "", "", "", "", "", "F11", "F12",
    ];
    let c = if ext {
        match sc {
            0x1C => "Enter", 0x1D => "ControlRight", 0x37 => "PrintScreen", 0x38 => "AltRight",
            0x47 => "Home", 0x48 => "ArrowUp", 0x49 => "PageUp", 0x4B => "ArrowLeft", 0x4D => "ArrowRight",
            0x4F => "End", 0x50 => "ArrowDown", 0x51 => "PageDown", 0x52 => "Insert", 0x53 => "Delete",
            0x5B => "MetaLeft", 0x5C => "MetaRight", 0x5D => "ContextMenu",
            _ => "",
        }
    } else if sc == 0x56 {
        "IntlBackslash"
    } else {
        LINHA.get(sc as usize).copied().unwrap_or("")
    };
    if c.is_empty() { None } else { Some(c) }
}
