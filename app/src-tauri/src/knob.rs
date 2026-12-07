//! Botão giratório: o que cada gesto faz.
//! As ações de fábrica (volume e mudo do Windows, play/pausa) ficam gravadas no mapa de teclas e
//! funcionam sem o app. As ações do app gravam o código `06 80 00 n`: o teclado manda o aviso
//! `05 80 00 n` e o app faz a ação (PROTOCOLO.md §10 e §14). Elas só funcionam com o app aberto.

use crate::audio::Audio;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Mutex;

/// Índices do botão no mapa de teclas.
pub const ESQ: u8 = 96;
pub const DIR: u8 = 97;
pub const APERTO: u8 = 78;

pub const VOL_MENOS: [u8; 4] = [0x03, 0x00, 0xEA, 0x00];
pub const VOL_MAIS: [u8; 4] = [0x03, 0x00, 0xE9, 0x00];
pub const MUDO: [u8; 4] = [0x03, 0x00, 0xE2, 0x00];
pub const PLAY: [u8; 4] = [0x03, 0x00, 0xCD, 0x00];
/// Avisos do app: n = 0 girar à esquerda, 1 à direita, 2 apertar.
pub fn aviso(n: u8) -> [u8; 4] { [0x06, 0x80, 0x00, n] }

/// Giros que o próprio teclado faz: (nome, código à esquerda, código à direita).
/// Rolagem: girar para a direita desce a página. Zoom: Ctrl − / Ctrl + (= na tecla do +).
pub const GIROS_KB: [(&str, [u8; 4], [u8; 4]); 3] = [
    ("windows", VOL_MENOS, VOL_MAIS),
    ("scroll", [0x01, 0x00, 0xF5, 0x01], [0x01, 0x00, 0xF5, 0xFF]),
    ("zoom", [0x00, 0x01, 0x2D, 0x00], [0x00, 0x01, 0x2E, 0x00]),
];
/// Apertos que o próprio teclado faz.
pub const APERTOS_KB: [(&str, [u8; 4]); 4] = [
    ("windowsMute", MUDO),
    ("play", PLAY),
    ("next", [0x03, 0x00, 0xB5, 0x00]),
    ("lightEffect", [0x0D, 0x01, 0x00, 0x00]),
];

pub const GIROS_APP: [&str; 3] = ["linked", "focus", "app"];
pub const APERTOS_APP: [&str; 4] = ["linkedMute", "focusMute", "mic", "nextOutput"];

#[derive(Clone, Serialize, Deserialize)]
pub struct PerfilKnob {
    pub giro: String,
    pub aperto: String,
    pub passo: u8,
    /// "App volume": o executável escolhido (ex.: Discord.exe)
    #[serde(default)]
    pub app: Option<String>,
}

impl Default for PerfilKnob {
    fn default() -> Self { Self { giro: "linked".into(), aperto: "linkedMute".into(), passo: 2, app: None } }
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub perfis: [PerfilKnob; 4],
    #[serde(default)]
    pub ligadas: Vec<String>,
}

pub struct Knob {
    arquivo: PathBuf,
    pub cfg: Mutex<Config>,
}

impl Knob {
    pub fn abrir(arquivo: PathBuf) -> Self {
        let cfg = std::fs::read(&arquivo).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Self { arquivo, cfg: Mutex::new(cfg) }
    }

    pub fn salvar(&self) {
        let cfg = self.cfg.lock().unwrap().clone();
        if let Some(p) = self.arquivo.parent() { let _ = std::fs::create_dir_all(p); }
        if let Ok(b) = serde_json::to_vec_pretty(&cfg) { let _ = std::fs::write(&self.arquivo, b); }
    }

    /// O que os códigos gravados no teclado querem dizer, para o perfil `p` (1..4).
    pub fn ler(&self, p: u8, codigos: Option<[[u8; 4]; 3]>) -> Value {
        let cfg = self.cfg.lock().unwrap();
        let pk = &cfg.perfis[(p.clamp(1, 4) - 1) as usize];
        let Some([e, d, a]) = codigos else { return json!({ "ok": false }) };
        let giro = if e == aviso(0) && d == aviso(1) { pk.giro.clone() }
            else { GIROS_KB.iter().find(|g| g.1 == e && g.2 == d).map_or("other", |g| g.0).to_string() };
        let aperto = if a == aviso(2) { pk.aperto.clone() }
            else { APERTOS_KB.iter().find(|g| g.1 == a).map_or("other", |g| g.0).to_string() };
        let hex = |c: [u8; 4]| c.iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ");
        json!({
            "ok": true, "perfil": p, "giro": giro, "aperto": aperto, "passo": pk.passo, "app": pk.app,
            "ligadas": cfg.ligadas, "codigos": { "esq": hex(e), "dir": hex(d), "aperto": hex(a) },
        })
    }

    /// Aviso `05 80 00 n` do teclado no perfil `p`.
    pub fn gesto(&self, audio: &Audio, p: u8, n: u8) {
        let (pk, ligadas) = {
            let c = self.cfg.lock().unwrap();
            (c.perfis[(p.clamp(1, 4) - 1) as usize].clone(), c.ligadas.clone())
        };
        match n {
            0 | 1 => self.acao(audio, &pk.giro, if n == 1 { 1 } else { -1 } * pk.passo as i32, ligadas, pk.app),
            2 => self.acao(audio, &pk.aperto, 0, ligadas, pk.app),
            _ => {}
        }
    }

    /// Faz a ação no PC. `passo` = 0 para as ações de apertar.
    pub fn acao(&self, audio: &Audio, acao: &str, passo: i32, ligadas: Vec<String>, app: Option<String>) {
        let acao = acao.to_string();
        audio.fazer(move |c| match acao.as_str() {
            "windows" => c.girar_padrao(passo),
            "linked" => c.girar_saidas(&ligadas, passo),
            "focus" => c.girar_foco(passo),
            "app" => { if let Some(a) = &app { c.girar_app(a, passo) } }
            "nextOutput" => c.proxima_saida(&ligadas),
            "windowsMute" => c.mudo_padrao(),
            "linkedMute" => c.mudo_saidas(&ligadas),
            "focusMute" => c.mudo_foco(),
            "mic" => c.mudo_mic(),
            _ => {}
        });
    }
}

/// Códigos a gravar para uma escolha. None = não muda o teclado.
pub fn codigos_giro(giro: &str) -> Option<[(u8, [u8; 4]); 2]> {
    if GIROS_APP.contains(&giro) { return Some([(ESQ, aviso(0)), (DIR, aviso(1))]); }
    GIROS_KB.iter().find(|g| g.0 == giro).map(|g| [(ESQ, g.1), (DIR, g.2)])
}

pub fn codigo_aperto(aperto: &str) -> Option<[u8; 4]> {
    if APERTOS_APP.contains(&aperto) { return Some(aviso(2)); }
    APERTOS_KB.iter().find(|g| g.0 == aperto).map(|g| g.1)
}
