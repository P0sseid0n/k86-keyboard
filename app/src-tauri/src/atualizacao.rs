//! Update notice. The installer is not code-signed, so the app does not update itself:
//! it only asks GitHub for the latest release and, when it is newer, the window shows a link
//! to the release page. One request per launch; it can be turned off in Settings.

use serde_json::{json, Value};
use windows_sys::Win32::Networking::WinInet::{
    InternetCloseHandle, InternetOpenUrlW, InternetOpenW, InternetReadFile, INTERNET_FLAG_NO_CACHE_WRITE,
    INTERNET_FLAG_NO_COOKIES, INTERNET_FLAG_NO_UI, INTERNET_FLAG_RELOAD, INTERNET_FLAG_SECURE,
    INTERNET_OPEN_TYPE_PRECONFIG,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub const REPO: &str = "P0sseid0n/k86-studio";
/// Release pages that may be opened. The repository was called k86-keyboard before 1.0.1;
/// GitHub redirects the old name, so both prefixes are accepted.
const RELEASES: [&str; 2] = [
    "https://github.com/P0sseid0n/k86-studio/releases/",
    "https://github.com/P0sseid0n/k86-keyboard/releases/",
];

fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }

/// HTTPS GET through WinINet, which follows the system proxy settings.
fn baixar(url: &str) -> Option<String> {
    // GitHub's API rejects requests without a User-Agent
    let agente = w(concat!("K86-Studio/", env!("CARGO_PKG_VERSION")));
    let url = w(url);
    let cabecalho = w("Accept: application/vnd.github+json\r\n");
    unsafe {
        let net = InternetOpenW(agente.as_ptr(), INTERNET_OPEN_TYPE_PRECONFIG, std::ptr::null(), std::ptr::null(), 0);
        if net.is_null() { return None; }
        let flags = INTERNET_FLAG_SECURE | INTERNET_FLAG_RELOAD | INTERNET_FLAG_NO_CACHE_WRITE
            | INTERNET_FLAG_NO_COOKIES | INTERNET_FLAG_NO_UI;
        let req = InternetOpenUrlW(net, url.as_ptr(), cabecalho.as_ptr(), (cabecalho.len() - 1) as u32, flags, 0);
        if req.is_null() { InternetCloseHandle(net); return None; }
        let mut corpo = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut lidos = 0u32;
            if InternetReadFile(req, buf.as_mut_ptr() as _, buf.len() as u32, &mut lidos) == 0 || lidos == 0 { break; }
            corpo.extend_from_slice(&buf[..lidos as usize]);
            if corpo.len() > 1 << 20 { break; }
        }
        InternetCloseHandle(req);
        InternetCloseHandle(net);
        String::from_utf8(corpo).ok()
    }
}

/// "v1.2.3" or "1.2.3" → (1, 2, 3); a suffix such as "-beta" is ignored.
fn versao(s: &str) -> Option<(u32, u32, u32)> {
    let s = s.trim().trim_start_matches('v');
    let s = s.split(['-', '+']).next()?;
    let mut p = s.split('.').map(|n| n.parse::<u32>().ok());
    Some((p.next()??, p.next().flatten().unwrap_or(0), p.next().flatten().unwrap_or(0)))
}

/// `{ atual, nova: Option<{ versao, url }> }`. Network errors count as "no update".
pub fn verificar() -> Value {
    let atual = env!("CARGO_PKG_VERSION");
    let nova = baixar(&format!("https://api.github.com/repos/{REPO}/releases/latest"))
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|r| {
            let tag = r["tag_name"].as_str()?.to_string();
            (versao(&tag)? > versao(atual)?).then(|| json!({ "versao": tag.trim_start_matches('v'), "url": r["html_url"] }))
        });
    json!({ "atual": atual, "nova": nova })
}

fn pagina_permitida(url: &str) -> bool {
    RELEASES.iter().any(|p| url.starts_with(p)) && !url.contains(['"', ' ', '\n'])
}

/// Opens the release page in the default browser. Only this repository's release pages are accepted.
pub fn abrir(url: &str) -> bool {
    if !pagina_permitida(url) { return false; }
    let (verbo, alvo) = (w("open"), w(url));
    let r = unsafe { ShellExecuteW(std::ptr::null_mut(), verbo.as_ptr(), alvo.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
    r as isize > 32
}

#[cfg(test)]
mod testes {
    use super::{pagina_permitida, versao};

    #[test]
    fn compara_versoes() {
        assert_eq!(versao("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(versao("0.2"), Some((0, 2, 0)));
        assert_eq!(versao("v1.0.0-beta.1"), Some((1, 0, 0)));
        assert!(versao("v0.10.0") > versao("0.9.9"));
        assert_eq!(versao("latest"), None);
    }

    #[test]
    fn so_abre_paginas_de_release() {
        assert!(pagina_permitida("https://github.com/P0sseid0n/k86-studio/releases/tag/v1.0.1"));
        assert!(pagina_permitida("https://github.com/P0sseid0n/k86-keyboard/releases/tag/v1.0.0"));
        assert!(!pagina_permitida("https://github.com/P0sseid0n/k86-studio-evil/releases/tag/v1"));
        assert!(!pagina_permitida("https://example.com/P0sseid0n/k86-studio/releases/"));
        assert!(!pagina_permitida("https://github.com/P0sseid0n/k86-studio/releases/x\" --evil"));
    }
}
