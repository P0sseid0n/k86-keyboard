//! "Start with Windows": a value in the user's Run key (no administrator prompt).
//! The registry itself is the source of truth, not app.json: if the user turns K86 off
//! in Settings › Apps › Startup, the app's switch shows it as off too.

use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::{
    RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_BINARY, RRF_RT_REG_SZ,
};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
/// Where Task Manager / Settings stores the "disabled" flag of each Run item.
const APROVADO: &str = r"Software\Microsoft\Explorer\StartupApproved\Run";
const NOME: &str = "K86";
/// Command-line argument: open only in the tray, without showing the window.
pub const OCULTO: &str = "--bandeja";

fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

fn comando() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    Some(format!("\"{}\" {OCULTO}", exe.display()))
}

fn ler_run() -> Option<String> {
    let (chave, nome) = (w(RUN), w(NOME));
    let mut buf = vec![0u16; 1024];
    let mut tam = (buf.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, chave.as_ptr(), nome.as_ptr(), RRF_RT_REG_SZ,
            std::ptr::null_mut(), buf.as_mut_ptr() as _, &mut tam)
    };
    if r != ERROR_SUCCESS { return None; }
    let n = (tam as usize / 2).saturating_sub(1);
    Some(String::from_utf16_lossy(&buf[..n]))
}

/// Windows marks a disabled item with an odd first byte (0x03); enabled is 0x02 or missing.
fn desligado_pelo_windows() -> bool {
    let (chave, nome) = (w(APROVADO), w(NOME));
    let mut buf = [0u8; 12];
    let mut tam = buf.len() as u32;
    let r = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, chave.as_ptr(), nome.as_ptr(), RRF_RT_REG_BINARY,
            std::ptr::null_mut(), buf.as_mut_ptr() as _, &mut tam)
    };
    r == ERROR_SUCCESS && tam > 0 && buf[0] & 1 == 1
}

pub fn ligado() -> bool {
    ler_run().is_some() && !desligado_pelo_windows()
}

fn gravar() -> bool {
    let Some(cmd) = comando() else { return false };
    let (chave, nome, valor) = (w(RUN), w(NOME), w(&cmd));
    unsafe {
        RegSetKeyValueW(HKEY_CURRENT_USER, chave.as_ptr(), nome.as_ptr(), REG_SZ,
            valor.as_ptr() as _, (valor.len() * 2) as u32) == ERROR_SUCCESS
    }
}

fn apagar(sub: &str) {
    let (chave, nome) = (w(sub), w(NOME));
    unsafe { RegDeleteKeyValueW(HKEY_CURRENT_USER, chave.as_ptr(), nome.as_ptr()); }
}

/// Returns the real state after the change.
pub fn mudar(valor: bool) -> bool {
    if valor {
        // removes an old "disabled" flag from Windows, otherwise the item would still not run
        apagar(APROVADO);
        gravar();
    } else {
        apagar(RUN);
        apagar(APROVADO);
    }
    ligado()
}

/// On launch: if the option is on but the app moved folders (reinstall, new version), fixes the path.
pub fn conferir_caminho() {
    if let (Some(atual), Some(certo)) = (ler_run(), comando()) {
        if !atual.eq_ignore_ascii_case(&certo) { gravar(); }
    }
}

pub fn aberto_oculto() -> bool {
    std::env::args().any(|a| a == OCULTO)
}
