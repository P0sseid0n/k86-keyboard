//! Only the `Trabalhador` (worker) thread talks to the keyboard; the interface and events put jobs in its queue. Protocol: PROTOCOL.md.

use crate::hid::{self, Dispositivo, ESCREVER, LER};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn ck7(m: &mut [u8; 64]) {
    let s: u32 = m[..7].iter().map(|&b| b as u32).sum();
    m[7] = (255 - (s & 255)) as u8;
}

fn msg(b: &[u8]) -> [u8; 64] {
    let mut m = [0u8; 64];
    m[..b.len()].copy_from_slice(b);
    ck7(&mut m);
    m
}

/// Main light (7) and side strip (8) use the checksum in byte 8 (BIT8).
fn msg8(b: &[u8]) -> [u8; 64] {
    let mut m = [0u8; 64];
    m[..b.len()].copy_from_slice(b);
    let s: u32 = m[..8].iter().map(|&b| b as u32).sum();
    m[8] = (255 - (s & 255)) as u8;
    m
}

/// Commands with data (9, 12, 16, 22): 8-byte header (BIT7) + 56 bytes of data.
fn pagina(cab: &[u8], dados: &[u8]) -> [u8; 64] {
    let mut m = msg(cab);
    m[8..8 + dados.len()].copy_from_slice(dados);
    m
}

fn dormir(ms: u64) {
    thread::sleep(Duration::from_millis(ms));
}

fn caps_ligado() -> bool {
    unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetKeyState(0x14) & 1 == 1 }
}

fn hid_para_codigo(u: u8) -> Option<String> {
    let s = match u {
        0x04..=0x1D => return Some(format!("Key{}", (b'A' + u - 0x04) as char)),
        0x1E..=0x27 => return Some(format!("Digit{}", (u - 0x1D) % 10)),
        0x3A..=0x45 => return Some(format!("F{}", u - 0x39)),
        0x28 => "Enter", 0x29 => "Escape", 0x2A => "Backspace", 0x2B => "Tab", 0x2C => "Space",
        0x2D => "Minus", 0x2E => "Equal", 0x2F => "BracketLeft", 0x30 => "BracketRight", 0x31 => "Backslash",
        0x33 => "Semicolon", 0x34 => "Quote", 0x35 => "Backquote", 0x36 => "Comma", 0x37 => "Period",
        0x38 => "Slash", 0x39 => "CapsLock", 0x46 => "PrintScreen", 0x47 => "ScrollLock", 0x48 => "Pause",
        0x49 => "Insert", 0x4A => "Home", 0x4B => "PageUp", 0x4C => "Delete", 0x4D => "End", 0x4E => "PageDown",
        0x4F => "ArrowRight", 0x50 => "ArrowLeft", 0x51 => "ArrowDown", 0x52 => "ArrowUp", 0x65 => "ContextMenu",
        0xE0 => "ControlLeft", 0xE1 => "ShiftLeft", 0xE2 => "AltLeft", 0xE3 => "MetaLeft",
        0xE4 => "ControlRight", 0xE5 => "ShiftRight", 0xE6 => "AltRight",
        _ => return None,
    };
    Some(s.to_string())
}

/// Matrix index → browser key code, from the factory map (backups/keymap/matriz_137.bin).
/// 384 bytes (128 keys × RGB, in matrix order) → { code: "rrggbb" }.
fn cores_por_codigo(d: &[u8]) -> Value {
    let m: serde_json::Map<String, Value> = (0..128).filter_map(|i| {
        Some((codigo_do_indice(i)?, json!(crate::backup::hex(d.get(3 * i..3 * i + 3)?))))
    }).collect();
    Value::Object(m)
}

/// Puts the colors { code: "rrggbb" } into the 384 bytes; codes the keyboard does not have are ignored.
fn aplicar_cores(d: &mut [u8], cores: &HashMap<String, String>) {
    for i in 0..128 {
        let Some(c) = codigo_do_indice(i) else { continue };
        let Some(rgb) = cores.get(&c).and_then(|h| crate::backup::de_hex(h)).filter(|v| v.len() == 3) else { continue };
        d[3 * i..3 * i + 3].copy_from_slice(&rgb);
    }
}

/// The firmware lowers gray/white (R = G = B) above B4 to `B4 B4 B4` (measured on 2026-12-03:
/// FF FF FF and C8 C8 C8 come back as B4 B4 B4; FF FF 00, FF FF 80 and 00 FF FF come back unchanged). When verifying, this is not a failure.
fn mesma_cor(mandada: &[u8], lida: &[u8]) -> bool {
    mandada == lida || (mandada.len() == 3 && lida.len() == 3
        && mandada[0] == mandada[1] && mandada[1] == mandada[2] && mandada[0] > 0xB4 && lida == [0xB4, 0xB4, 0xB4])
}

/// 384 drawing bytes (128 × RGB): equal, applying the white rule to each key.
fn mesmo_desenho(mandado: &[u8], lido: &[u8]) -> bool {
    mandado.len() >= 384 && lido.len() >= 384 && (0..128).all(|i| mesma_cor(&mandado[3 * i..3 * i + 3], &lido[3 * i..3 * i + 3]))
}

fn codigo_do_indice(i: usize) -> Option<String> {
    const FABRICA: &[u8] = include_bytes!("../dados/matriz_137.bin");
    let e = FABRICA.get(4 * i..4 * i + 4)?;
    if e[0] == 0 && e[1] == 0 {
        hid_para_codigo(e[2])
    } else if e[0] == 0x0A && e[1] == 0x01 {
        Some("_fn".into())
    } else {
        None
    }
}

#[derive(Clone, Serialize, serde::Deserialize, PartialEq)]
pub struct Luz {
    pub modo: u8,
    pub vel: u8,
    pub brilho: u8,
    pub opcao: u8,
    pub rgb: [u8; 3],
}

#[derive(Clone, Serialize, PartialEq)]
pub struct Estado {
    pub conn: String, // "cabo" (cable) | "24g" | "bt" | "off"
    pub sub: String,
    pub firmware: Option<String>,
    pub bateria: Option<u8>,
    pub perfil: u8, // 1..4
    pub win: bool,
    pub wasd: bool,
    pub ledoff: bool,
    pub eco: bool,
    pub caps: bool,
    pub luz: Luz,
    /// side strip (cmd 8 / read 136)
    pub lateral: Luz,
}

impl Estado {
    fn vazio(conn: &str, sub: &str) -> Self {
        Self {
            conn: conn.into(), sub: sub.into(), firmware: None, bateria: None, perfil: 1,
            win: false, wasd: false, ledoff: false, eco: false, caps: caps_ligado(),
            luz: Luz { modo: 1, vel: 4, brilho: 4, opcao: 7, rgb: [180, 180, 180] },
            lateral: Luz { modo: 1, vel: 4, brilho: 4, opcao: 7, rgb: [255, 255, 255] },
        }
    }
}

#[derive(Default)]
struct Caminhos {
    cabo: Option<String>,
    cabo_avisos: Option<String>,
    rx: Vec<String>,
    rx_avisos: Option<String>,
    bt: Option<String>,
}

fn caminhos() -> Caminhos {
    let mut c = Caminhos::default();
    for p in hid::caminhos() {
        let pl = p.to_lowercase();
        if pl.contains("vid&023151_pid&4013") {
            if pl.contains("col06") { c.bt = Some(p); }
            continue;
        }
        if !pl.contains("vid_3151") { continue; }
        if pl.contains("pid_4015&mi_02") { c.cabo = Some(p); }
        else if pl.contains("pid_4015&mi_01&col05") { c.cabo_avisos = Some(p); }
        else if pl.contains("pid_4011&mi_01&col05") { c.rx_avisos = Some(p); }
        else if pl.contains("pid_4011") { c.rx.push(p); }
    }
    c
}

trait Link: Send {
    fn nome(&self) -> &'static str;
    fn enviar(&mut self, m: &[u8; 64]) -> Result<(), String>;
    fn pedir(&mut self, m: &[u8; 64]) -> Option<[u8; 64]>;
    /// Reads that return only data, without echoing the command in byte 0 (map 137, Fn layer 144, drawing 140).
    fn pedir_dados(&mut self, m: &[u8; 64]) -> Option<[u8; 64]>;
    /// Only 2.4G stays present without the keyboard (receiver plugged in, keyboard asleep or off).
    fn online(&mut self) -> bool { true }
}

struct LinkCabo { d: Dispositivo }

impl Link for LinkCabo {
    fn nome(&self) -> &'static str { "cabo" }
    fn enviar(&mut self, m: &[u8; 64]) -> Result<(), String> { self.d.set_feature(m).map_err(|e| e.to_string()) }
    fn pedir(&mut self, m: &[u8; 64]) -> Option<[u8; 64]> {
        for _ in 0..3 {
            if self.d.set_feature(m).is_err() { return None; }
            dormir(90);
            let r = self.d.get_feature().ok()?;
            if r[0] == m[0] { return Some(r); }
        }
        None
    }
    fn pedir_dados(&mut self, m: &[u8; 64]) -> Option<[u8; 64]> {
        for _ in 0..3 {
            if self.d.set_feature(m).is_err() { continue; }
            dormir(100); // like scripts/teclas.py
            if let Ok(r) = self.d.get_feature() { return Some(r); }
        }
        None
    }
}

/// Relay through the receiver: F7 (ready?) → F6 10 → command → F7 (reply?) → FC → read.
struct LinkReceptor { d: Dispositivo }

impl LinkReceptor {
    fn abrir(c: &Caminhos) -> Option<Self> {
        let p = c.rx.iter().find(|p| capacidades(p) == Some((0xFFFF, 65)))?;
        Some(Self { d: Dispositivo::abrir(p, LER | ESCREVER).ok()? })
    }
    fn q(&self, b: &[u8]) -> [u8; 64] {
        if self.d.set_feature(&msg(b)).is_err() { return [0; 64]; }
        dormir(20);
        self.d.get_feature().unwrap_or([0; 64])
    }
    fn pronto(&self, byte: usize) -> bool { (0..25).any(|_| self.q(&[0xF7])[byte] == 1) }
}

fn capacidades(p: &str) -> Option<(u16, u16)> { hid::capacidades(p) }

impl Link for LinkReceptor {
    fn nome(&self) -> &'static str { "24g" }
    fn online(&mut self) -> bool { self.q(&[0xF7])[3] == 0 }
    fn enviar(&mut self, m: &[u8; 64]) -> Result<(), String> {
        if !self.pronto(5) { return Err("the receiver wasn't ready".into()); }
        self.q(&[0xF6, 10]);
        self.d.set_feature(m).map_err(|e| e.to_string())?;
        dormir(20);
        Ok(())
    }
    fn pedir(&mut self, m: &[u8; 64]) -> Option<[u8; 64]> {
        for _ in 0..3 {
            if self.enviar(m).is_err() || !self.pronto(0) { continue; }
            let _ = self.d.set_feature(&msg(&[0xFC]));
            dormir(30);
            if let Ok(r) = self.d.get_feature() { if r[0] == m[0] { return Some(r); } }
        }
        None
    }
    fn pedir_dados(&mut self, m: &[u8; 64]) -> Option<[u8; 64]> {
        for _ in 0..3 {
            if self.enviar(m).is_err() || !self.pronto(0) { continue; }
            let _ = self.d.set_feature(&msg(&[0xFC]));
            dormir(30);
            if let Ok(r) = self.d.get_feature() { return Some(r); }
        }
        None
    }
}

/// Bluetooth: col06, report 6. Send = [06 55] + message; reply = [06 55] + reply; event = [06 66] + event.
struct LinkBT { w: Dispositivo, respostas: Arc<Mutex<Vec<[u8; 64]>>> }

impl LinkBT {
    fn abrir(p: &str, aviso: impl Fn(&[u8]) + Send + 'static) -> Option<Self> {
        let r = Dispositivo::abrir(p, LER).ok()?;
        let w = Dispositivo::abrir(p, ESCREVER).ok()?;
        let respostas = Arc::new(Mutex::new(Vec::new()));
        let rs = respostas.clone();
        thread::spawn(move || {
            let mut b = [0u8; 66];
            while let Ok(n) = r.ler(&mut b) {
                if n < 6 { continue; }
                if b[..2] == [0x06, 0x55] {
                    let mut x = [0u8; 64];
                    x.copy_from_slice(&b[2..66]);
                    rs.lock().unwrap().push(x);
                } else if b[..2] == [0x06, 0x66] {
                    aviso(&[0x05, b[2], b[3], b[4]]);
                }
            }
        });
        Some(Self { w, respostas })
    }
}

impl Link for LinkBT {
    fn nome(&self) -> &'static str { "bt" }
    fn enviar(&mut self, m: &[u8; 64]) -> Result<(), String> {
        self.respostas.lock().unwrap().clear();
        let mut b = [0u8; 66];
        b[0] = 0x06; b[1] = 0x55;
        b[2..].copy_from_slice(m);
        self.w.set_output(&b).map_err(|e| e.to_string())
    }
    fn pedir(&mut self, m: &[u8; 64]) -> Option<[u8; 64]> {
        for _ in 0..3 {
            if self.enviar(m).is_err() { continue; }
            let t = Instant::now();
            while t.elapsed() < Duration::from_millis(500) {
                if let Some(r) = self.respostas.lock().unwrap().iter().find(|r| r[0] == m[0]) { return Some(*r); }
                dormir(5);
            }
        }
        None
    }
    fn pedir_dados(&mut self, m: &[u8; 64]) -> Option<[u8; 64]> {
        // the queue is cleared on every send: the first reply that arrives is this request's
        for _ in 0..3 {
            if self.enviar(m).is_err() { continue; }
            let t = Instant::now();
            while t.elapsed() < Duration::from_millis(500) {
                if let Some(r) = self.respostas.lock().unwrap().first() { return Some(*r); }
                dormir(5);
            }
        }
        None
    }
}

type Trabalho = Box<dyn FnOnce(&mut Trabalhador) + Send>;
pub type Emissor = Arc<dyn Fn(Value) + Send + Sync>;

#[derive(Default)]
struct Flash { gravando: bool, viu_inicio: bool, fins: u64 }

struct Comum {
    estado: Mutex<Estado>,
    flash: Mutex<Flash>,
    cv: Condvar,
    geracao: AtomicU64,
    cabo: AtomicBool,
    barras_na_fila: AtomicBool,
    ultimo_aviso: Mutex<([u8; 4], Instant)>,
    ultimo_pacote: Mutex<Instant>,
    emitir: Emissor,
    fila: Mutex<mpsc::Sender<Trabalho>>,
}

impl Comum {
    fn estado(&self) -> Value { serde_json::to_value(self.estado.lock().unwrap().clone()).unwrap() }
    fn pacote(&self) {
        let mut u = self.ultimo_pacote.lock().unwrap();
        if u.elapsed() > Duration::from_millis(60) {
            *u = Instant::now();
            (self.emitir)(json!({ "t": "pacote" }));
        }
    }
    fn por_na_fila(&self, t: Trabalho) { let _ = self.fila.lock().unwrap().send(t); }
    fn avisar(&self, o: &str, teclas: &[&str], extra: Value) {
        let mut v = json!({ "t": "aviso", "o": o, "estado": self.estado(), "teclas": teclas });
        if let (Some(m), Value::Object(x)) = (v.as_object_mut(), extra) { m.extend(x); }
        (self.emitir)(v);
    }

    /// Keyboard events: PROTOCOL.md §14.
    fn aviso(self: &Arc<Self>, a: &[u8], geracao: u64) {
        if geracao != self.geracao.load(Ordering::SeqCst) || a.len() < 4 || a[0] != 5 { return; }
        let a4 = [a[0], a[1], a[2], a[3]];
        // knob over the cable: two identical events in a row are two turn clicks, not one repeated
        let repetido_vale = a[1] == 0x80 && self.cabo.load(Ordering::SeqCst);
        if !repetido_vale {
            let mut u = self.ultimo_aviso.lock().unwrap();
            if u.0 == a4 && u.1.elapsed() < Duration::from_millis(50) { return; } // wireless: every event arrives twice
            *u = (a4, Instant::now());
        }
        let (tipo, v, w) = (a[1], a[2], a[3]);
        self.pacote();
        match tipo {
            0x0F => {
                let mut f = self.flash.lock().unwrap();
                f.gravando = v == 1;
                if v == 1 { f.viu_inicio = true; } else { f.fins += 1; }
                self.cv.notify_all();
            }
            0x03 if w == 0x09 => {
                { let mut e = self.estado.lock().unwrap(); e.ledoff = v != 0; e.eco = v != 0; }
                self.avisar("ledoff", &["_fn", "BracketRight"], json!({}));
            }
            0x03 if w == 0x01 => {
                let o = {
                    let mut e = self.estado.lock().unwrap();
                    let (win, wasd) = (e.win, e.wasd);
                    e.win = v & 1 != 0; e.wasd = v & 8 != 0; e.ledoff = v & 16 != 0;
                    if win != e.win { "win" } else if wasd != e.wasd { "wasd" } else { "opcoes" }
                };
                self.avisar(o, if o == "win" { &["_fn", "MetaLeft"] } else { &[] }, json!({}));
            }
            0x04 => {
                self.estado.lock().unwrap().luz.modo = v;
                self.avisar("modo", &["_fn", "Backslash"], json!({}));
            }
            0x05 => {
                self.estado.lock().unwrap().luz.vel = v;
                self.avisar("vel", &[], json!({}));
            }
            0x06 => {
                let sobe = { let mut e = self.estado.lock().unwrap(); let s = v > e.luz.brilho; e.luz.brilho = v; s };
                self.avisar("brilho", &["_fn", if sobe { "ArrowUp" } else { "ArrowDown" }], json!({ "sobe": sobe }));
            }
            0x07 => {
                // the event does not say whether it was the main light or the side strip: reread
                self.por_na_fila(Box::new(|t| { t.ler_luz(); t.c.avisar("cor", &[], json!({})); }));
            }
            0x01 if v < 4 => {
                let novo = v + 1;
                let antes = std::mem::replace(&mut self.estado.lock().unwrap().perfil, novo);
                self.por_na_fila(Box::new(move |t| {
                    // keys locked: Fn + 1..4 does not count; the keyboard goes back to the previous profile
                    if crate::bloqueio::ligado() && antes != novo {
                        let r = t.trocar_perfil(antes);
                        (t.c.emitir)(json!({ "t": "estado", "estado": r["estado"] }));
                        return;
                    }
                    let d = if antes != novo { t.diferenca(antes - 1, novo - 1) } else { json!({ "n": 0, "teclas": [] }) };
                    t.c.avisar("perfil", &[], json!({ "mudou": d }));
                }));
            }
            0x80 => {
                let p = self.estado.lock().unwrap().perfil;
                (self.emitir)(json!({ "t": "knob", "n": w, "perfil": p }));
            }
            0x2C => crate::tela::limpeza_concluida(),
            0x0D => {
                // factory reset done on the keyboard (Fn + Esc held): the Backup screen offers to restore
                (self.emitir)(json!({ "t": "reset" }));
                self.por_na_fila(Box::new(|t| {
                    t.ler_tudo(); t.mapas.clear();
                    (t.c.emitir)(json!({ "t": "estado", "estado": t.c.estado() }));
                }));
            }
            _ => {}
        }
    }
}

pub struct Trabalhador {
    c: Arc<Comum>,
    link: Option<Box<dyn Link>>,
    mapas: HashMap<u8, Vec<u8>>,
    prox_busca: Instant,
    prox_bateria: Instant,
    prox_sinc: Instant,
    caps: Option<bool>,
}

impl Trabalhador {
    fn laco(mut self, rx: mpsc::Receiver<Trabalho>) {
        loop {
            if let Ok(t) = rx.recv_timeout(Duration::from_millis(250)) { t(&mut self); }
            if Instant::now() >= self.prox_busca {
                self.prox_busca = Instant::now() + Duration::from_secs(1);
                self.vigiar();
            }
            let caps = caps_ligado();
            if self.caps != Some(caps) {
                let primeira = self.caps.is_none();
                self.caps = Some(caps);
                self.c.estado.lock().unwrap().caps = caps;
                if !primeira { (self.c.emitir)(json!({ "t": "caps", "caps": caps })); }
            }
        }
    }

    fn vigiar(&mut self) {
        let c = caminhos();
        let mut modo = if c.cabo.is_some() { "cabo" } else if c.bt.is_some() { "bt" } else if !c.rx.is_empty() { "24g" } else { "off" };
        if let Some(l) = self.link.as_mut() {
            if l.nome() == modo {
                if modo == "24g" && !l.online() { modo = "off"; } else { self.manter(); return; }
            }
        }
        // releases the old link without touching the state: clearing it here and marking "receiver, no keyboard" right after
        // made the footer flip every second while the 2.4G receiver was plugged in without a keyboard
        if self.link.take().is_some() { self.c.geracao.fetch_add(1, Ordering::SeqCst); }
        if modo == "off" { self.desligar(""); return; }
        let g = self.c.geracao.fetch_add(1, Ordering::SeqCst) + 1;
        let link: Option<Box<dyn Link>> = match modo {
            "cabo" => Dispositivo::abrir(c.cabo.as_ref().unwrap(), LER | ESCREVER).ok().map(|d| Box::new(LinkCabo { d }) as Box<dyn Link>),
            "bt" => {
                let cc = self.c.clone();
                LinkBT::abrir(c.bt.as_ref().unwrap(), move |a| cc.aviso(a, g)).map(|l| Box::new(l) as Box<dyn Link>)
            }
            _ => match LinkReceptor::abrir(&c) {
                Some(mut l) => {
                    if !l.online() { self.desligar("2.4G receiver, no keyboard"); return; }
                    Some(Box::new(l) as Box<dyn Link>)
                }
                None => None,
            },
        };
        let Some(link) = link else { self.desligar(""); return };
        self.link = Some(link);
        self.c.cabo.store(modo == "cabo", Ordering::SeqCst);
        let avisos = match modo { "cabo" => c.cabo_avisos, "24g" => c.rx_avisos, _ => None };
        if let Some(p) = avisos { self.escutar(p, g); }
        self.ler_tudo();
        (self.c.emitir)(json!({ "t": "estado", "estado": self.c.estado(), "boot": true }));
        self.mapas.clear();
        let p = self.c.estado.lock().unwrap().perfil - 1;
        self.c.por_na_fila(Box::new(move |t| { t.mapa(p, false); }));
    }

    fn desligar(&mut self, sub: &str) {
        if self.link.take().is_some() { self.c.geracao.fetch_add(1, Ordering::SeqCst); }
        let mudou = {
            let mut e = self.c.estado.lock().unwrap();
            if e.conn != "off" || e.sub != sub { *e = Estado::vazio("off", sub); true } else { false }
        };
        if mudou { (self.c.emitir)(json!({ "t": "estado", "estado": self.c.estado() })); }
    }

    fn manter(&mut self) {
        let agora = Instant::now();
        let sem_fio = self.link.as_ref().map(|l| l.nome() != "cabo").unwrap_or(false);
        if sem_fio && agora >= self.prox_bateria {
            self.prox_bateria = agora + Duration::from_secs(60);
            if let Some(b) = self.ler(&[131]) {
                let mudou = { let mut e = self.c.estado.lock().unwrap(); let m = b[1] != 0 && e.bateria != Some(b[1]); if m { e.bateria = Some(b[1]); } m };
                if mudou { (self.c.emitir)(json!({ "t": "estado", "estado": self.c.estado() })); }
            }
        }
        // an event can get lost: reread from time to time
        if agora >= self.prox_sinc && !self.c.flash.lock().unwrap().gravando {
            self.prox_sinc = agora + Duration::from_secs(20);
            let antes = self.c.estado.lock().unwrap().clone();
            self.ler_opcoes(); self.ler_luz(); self.ler_perfil();
            if *self.c.estado.lock().unwrap() != antes { (self.c.emitir)(json!({ "t": "estado", "estado": self.c.estado() })); }
        }
    }

    fn esperar_gravacao(&self) {
        let f = self.c.flash.lock().unwrap();
        let _ = self.c.cv.wait_timeout_while(f, Duration::from_secs(3), |f| f.gravando);
    }

    fn ler(&mut self, b: &[u8]) -> Option<[u8; 64]> {
        self.esperar_gravacao();
        let r = self.link.as_mut()?.pedir(&msg(b));
        if r.is_some() { self.c.pacote(); }
        r
    }

    fn ler_dados(&mut self, b: &[u8]) -> Option<[u8; 64]> {
        self.esperar_gravacao();
        let r = self.link.as_mut()?.pedir_dados(&msg(b));
        if r.is_some() { self.c.pacote(); }
        r
    }

    fn ler_opcoes(&mut self) -> Option<[u8; 64]> {
        let r = self.ler(&[134])?;
        let mut e = self.c.estado.lock().unwrap();
        e.win = r[2] & 1 != 0; e.wasd = r[2] & 8 != 0; e.ledoff = r[2] & 16 != 0; e.eco = r[4] != 0;
        Some(r)
    }

    fn ler_luz(&mut self) {
        let luz = |r: [u8; 64]| Luz { modo: r[1], vel: r[2], brilho: r[3], opcao: r[4], rgb: [r[5], r[6], r[7]] };
        if let Some(r) = self.ler(&[135]) { self.c.estado.lock().unwrap().luz = luz(r); }
        if let Some(r) = self.ler(&[136]) { self.c.estado.lock().unwrap().lateral = luz(r); }
    }

    /// Main light (`cmd` 7) or side strip (8): writes and rereads to verify (PROTOCOL.md §4 and §5).
    /// `ler_desenho`: in mode 13, reads the drawing on display (8 reads, ~1 s, the keyboard freezes) for the thumbnail.
    /// Only when the app does not know that drawing yet.
    fn mudar_luz(&mut self, cmd: u8, l: &Luz, ler_desenho: bool) -> Value {
        if self.link.is_none() || !(cmd == 7 || cmd == 8) { return json!({ "ok": false, "estado": self.c.estado() }); }
        let b = [cmd, l.modo, l.vel, l.brilho, l.opcao, l.rgb[0], l.rgb[1], l.rgb[2]];
        self.gravar(msg8(&b));
        let lido = self.ler(&[cmd + 128]);
        self.ler_luz();
        let ok = lido.is_some_and(|r| r[1..5] == b[1..5] && mesma_cor(&b[5..8], &r[5..8]));
        // per-key color: 140 returns the drawing on display, which is now the chosen one (thumbnail in the app)
        let desenho = if ok && cmd == 7 && l.modo == 13 && ler_desenho {
            // by browser key code, as the app's drawing uses
            self.ler_paginas(140, 0, 8).map(|d| cores_por_codigo(&d[..384]))
        } else { None };
        json!({ "ok": ok, "estado": self.c.estado(), "desenho": desenho })
    }

    /// Drawing `n` (0..2) by key code: shows the drawing on the light (blinks) and reads 140.
    fn ler_desenho(&mut self, n: u8) -> Option<Vec<u8>> {
        if self.link.is_none() || n > 2 || !self.exibir_desenho(n) { return None; }
        let d = self.ler_paginas(140, 0, 8);
        self.ler_luz();
        d.map(|d| d[..384].to_vec())
    }

    fn desenho_json(&mut self, n: u8) -> Value {
        match self.ler_desenho(n) {
            Some(d) => json!({ "ok": true, "desenho": cores_por_codigo(&d), "estado": self.c.estado() }),
            None => json!({ "ok": false, "estado": self.c.estado() }),
        }
    }

    /// Writes drawing `n`: keys the app does not know (no code) stay as they were.
    fn gravar_desenho_codigos(&mut self, n: u8, cores: &HashMap<String, String>) -> Value {
        let Some(mut d) = self.ler_desenho(n) else { return json!({ "ok": false, "estado": self.c.estado() }) };
        aplicar_cores(&mut d, cores);
        let ok = self.gravar_desenho(n, &d);
        self.ler_luz();
        json!({ "ok": ok, "estado": self.c.estado() })
    }

    /// Per-key animated light (PROTOCOL.md §9, scripts/luzgif.py): mode 66, [24] and 7 pages of [25] per frame.
    fn gravar_animacao(&mut self, quadros: &[HashMap<String, String>], pausa: u8, brilho: u8) -> Value {
        if self.link.is_none() || quadros.is_empty() || quadros.len() > 255 { return json!({ "ok": false, "estado": self.c.estado() }); }
        // the keyboard stops answering during the send: the screen shows the progress (frame by frame)
        let total_q = quadros.len();
        let prog = |c: &Comum, feito: usize| (c.emitir)(json!({ "t": "anim", "feito": feito, "total": total_q }));
        prog(&self.c, 0);
        self.gravar(msg8(&[7, 66, 4, brilho.min(4), 0, 0, 0, 0]));
        self.esperar_gravacao();
        let Some(l) = self.link.as_mut() else { return json!({ "ok": false }) };
        if l.enviar(&msg(&[24])).is_err() { return json!({ "ok": false, "estado": self.c.estado() }); }
        dormir(500);
        let total = quadros.len() as u8;
        for (q, cores) in quadros.iter().enumerate() {
            prog(&self.c, q);
            let mut d = vec![0u8; 392];
            aplicar_cores(&mut d, cores);
            for p in 0..7u8 {
                let m = pagina(&[25, p, q as u8, total, pausa.max(1)], &d[56 * p as usize..56 * p as usize + 56]);
                let Some(l) = self.link.as_mut() else { return json!({ "ok": false }) };
                if l.enviar(&m).is_err() { return json!({ "ok": false, "estado": self.c.estado() }); }
                self.c.pacote();
                dormir(20);
            }
        }
        prog(&self.c, total_q);
        self.esperar_gravacao();
        dormir(300);
        self.ler_luz();
        let ok = self.c.estado.lock().unwrap().luz.modo == 66;
        json!({ "ok": ok, "estado": self.c.estado() })
    }

    /// Music (cmd 13): 32 bars from 0 to 6, without writing to flash (PROTOCOL.md §6).
    fn barras(&mut self, b: &[u8; 32]) {
        if self.c.flash.lock().unwrap().gravando { return; }
        let Some(l) = self.link.as_mut() else { return };
        let mut m = msg(&[13]);
        m[8..40].copy_from_slice(b);
        if l.enviar(&m).is_ok() { self.c.pacote(); }
    }

    fn ler_perfil(&mut self) {
        if let Some(r) = self.ler(&[133]) { if r[1] < 4 { self.c.estado.lock().unwrap().perfil = r[1] + 1; } }
    }

    fn ler_tudo(&mut self) {
        let nome = self.link.as_ref().map(|l| l.nome()).unwrap_or("off");
        *self.c.estado.lock().unwrap() = Estado::vazio(nome, "");
        if let Some(v) = self.ler(&[128]) {
            self.c.estado.lock().unwrap().firmware = Some(format!("V{:X}", v[1] as u16 | (v[2] as u16) << 8));
        }
        if nome != "cabo" {
            if let Some(b) = self.ler(&[131]) { if b[1] != 0 { self.c.estado.lock().unwrap().bateria = Some(b[1]); } }
            self.prox_bateria = Instant::now() + Duration::from_secs(60);
        }
        self.ler_opcoes(); self.ler_luz(); self.ler_perfil();
        self.prox_sinc = Instant::now() + Duration::from_secs(20);
    }

    fn mapa(&mut self, perfil: u8, novo: bool) -> Option<Vec<u8>> {
        if !novo { if let Some(m) = self.mapas.get(&perfil) { return Some(m.clone()); } }
        let mut out = Vec::with_capacity(512);
        for pg in 0..8 { out.extend_from_slice(&self.ler_dados(&[137, perfil, pg])?); }
        self.mapas.insert(perfil, out.clone());
        Some(out)
    }

    fn diferenca(&mut self, p_antes: u8, p_novo: u8) -> Value {
        let (Some(a), Some(b)) = (self.mapa(p_antes, false), self.mapa(p_novo, true)) else { return Value::Null };
        let idx: Vec<usize> = (0..a.len().min(b.len()) / 4).filter(|&i| a[4 * i..4 * i + 4] != b[4 * i..4 * i + 4]).collect();
        let teclas: Vec<String> = idx.iter().filter_map(|&i| codigo_do_indice(i)).collect();
        json!({ "n": idx.len(), "teclas": teclas })
    }

    /// Waits for the flash write to finish (0F 01 … 0F 00) before the next command.
    fn gravar(&mut self, m: [u8; 64]) -> bool {
        self.esperar_gravacao();
        let fins = { let mut f = self.c.flash.lock().unwrap(); f.viu_inicio = false; f.fins };
        let Some(l) = self.link.as_mut() else { return false };
        if l.enviar(&m).is_err() { return false; }
        self.c.pacote();
        let f = self.c.flash.lock().unwrap();
        let (f, _) = self.c.cv.wait_timeout_while(f, Duration::from_millis(800), |f| !f.viu_inicio && f.fins == fins).unwrap();
        if f.viu_inicio || f.fins != fins {
            let _ = self.c.cv.wait_timeout_while(f, Duration::from_secs(3), |f| f.fins == fins);
        } else {
            drop(f);
            dormir(200); // no event channel: fixed wait
        }
        true
    }

    /// Knob codes (turn ←, turn →, press) on profile `p` (1..4).
    fn ler_knob(&mut self, p: u8, novo: bool) -> Option<[[u8; 4]; 3]> {
        let m = self.mapa(p.checked_sub(1)?, novo)?;
        let c = |i: u8| -> Option<[u8; 4]> { m.get(4 * i as usize..4 * i as usize + 4)?.try_into().ok() };
        Some([c(crate::knob::ESQ)?, c(crate::knob::DIR)?, c(crate::knob::APERTO)?])
    }

    /// Writes keys one by one (cmd 19) on profile `p` (1..4) and rereads the map to verify.
    fn gravar_teclas(&mut self, p: u8, teclas: &[(u8, [u8; 4])]) -> (bool, Option<[[u8; 4]; 3]>) {
        if self.link.is_none() || !(1..=4).contains(&p) { return (false, None); }
        let atual = self.ler_knob(p, false);
        let mut gravou = false;
        for &(i, cod) in teclas {
            let ja = atual.map(|a| {
                let k = if i == crate::knob::ESQ { 0 } else if i == crate::knob::DIR { 1 } else { 2 };
                a[k] == cod
            }).unwrap_or(false);
            if ja { continue; }
            // SAFETY.md: ~0.5 s between key writes, otherwise the first ones get lost
            if gravou { dormir(500); }
            let mut m = msg(&[19, p - 1, i, 0, 0, 0, 0]);
            m[8..12].copy_from_slice(&cod);
            if !self.gravar(m) { return (false, atual); }
            gravou = true;
        }
        let novo = self.ler_knob(p, gravou);
        let ok = novo.map(|n| teclas.iter().all(|&(i, cod)| {
            let k = if i == crate::knob::ESQ { 0 } else if i == crate::knob::DIR { 1 } else { 2 };
            n[k] == cod
        })).unwrap_or(false);
        (ok, novo)
    }

    fn trocar_perfil(&mut self, n: u8) -> Value {
        if self.link.is_none() || !(1..=4).contains(&n) { return json!({ "ok": false, "estado": self.c.estado() }); }
        let antes = self.c.estado.lock().unwrap().perfil;
        self.gravar(msg(&[5, n - 1]));
        self.ler_perfil();
        let ok = self.c.estado.lock().unwrap().perfil == n;
        let mudou = if ok && antes != n { self.diferenca(antes - 1, n - 1) } else { Value::Null };
        json!({ "ok": ok, "estado": self.c.estado(), "mudou": mudou })
    }

    fn mudar_opcao(&mut self, k: &str, v: bool) -> Value {
        let bit = match k { "win" => 1u8, "wasd" => 8, "ledoff" => 16, _ => 0 };
        if self.link.is_none() || bit == 0 { return json!({ "ok": false, "estado": self.c.estado() }); }
        let Some(atual) = self.ler_opcoes() else { return json!({ "ok": false, "estado": self.c.estado() }) };
        let b2 = if v { atual[2] | bit } else { atual[2] & !bit };
        // ledOff and power saving go together, as with Fn + ]
        let b4 = if k == "ledoff" { v as u8 } else { atual[4] };
        let m6 = msg(&[6, atual[1], b2, atual[3], b4]);
        if k == "ledoff" {
            // like Fn + ]: options and lights back to back, without waiting for the flash between them (~0.1 s)
            let mut ms = vec![m6];
            ms.extend(self.msgs_luz_atual());
            self.gravar_seguidos(&ms);
        } else {
            self.gravar(m6);
        }
        self.ler_opcoes();
        let e = self.c.estado.lock().unwrap().clone();
        let ok = match k { "win" => e.win, "wasd" => e.wasd, _ => e.ledoff } == v;
        json!({ "ok": ok, "estado": self.c.estado() })
    }

    /// Cmds 7 and 8 with the values just read from 135 and 136.
    /// Cmd 6 only writes ledOff; the firmware applies it (turns off or on) when the light is rewritten (tested on 2026-12-03).
    fn msgs_luz_atual(&mut self) -> Vec<[u8; 64]> {
        let mut ms = vec![];
        if let Some(r) = self.ler(&[135]) { ms.push(msg8(&[&[7u8][..], &r[1..8]].concat())); }
        if let Some(r) = self.ler(&[136]) { ms.push(msg8(&[&[8u8][..], &r[1..8]].concat())); }
        ms
    }

    /// Sends several commands 50 ms apart and only then waits for the flash to finish.
    /// Tested on 2026-12-03 with 6 + 7 + 8: the keyboard accepts all three and applies everything.
    fn gravar_seguidos(&mut self, ms: &[[u8; 64]]) -> bool {
        self.esperar_gravacao();
        { self.c.flash.lock().unwrap().viu_inicio = false; }
        for (i, m) in ms.iter().enumerate() {
            if i > 0 { dormir(50); }
            let Some(l) = self.link.as_mut() else { return false };
            if l.enviar(m).is_err() { return false; }
            self.c.pacote();
        }
        let f = self.c.flash.lock().unwrap();
        let (f, _) = self.c.cv.wait_timeout_while(f, Duration::from_millis(800), |f| !f.viu_inicio).unwrap();
        if f.viu_inicio {
            let _ = self.c.cv.wait_timeout_while(f, Duration::from_secs(3), |f| f.gravando);
        } else {
            drop(f);
            dormir(200); // no event channel: fixed wait
        }
        true
    }

    // ---------- backup and restore (PROTOCOL.md §4–§13) ----------

    fn progresso(&self, acao: &str, feito: usize, total: usize) {
        (self.c.emitir)(json!({ "t": "backup", "acao": acao, "p": feito as f64 / total.max(1) as f64 }));
    }

    fn ler_paginas(&mut self, cmd: u8, a: u8, n: u8) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(64 * n as usize);
        for pg in 0..n { out.extend_from_slice(&self.ler_dados(&[cmd, a, pg])?); }
        Some(out)
    }

    /// Shows drawing k (0..2) on the main light: 140 and 12 only talk to the drawing on display.
    fn exibir_desenho(&mut self, k: u8) -> bool {
        let ok = self.gravar(msg8(&[7, 13, 0, 4, k << 4, 0, 0xC8, 0xC8]));
        dormir(600);
        ok
    }

    fn retrato(&mut self, desenhos: bool, acao: &str) -> Option<crate::backup::Retrato> {
        use crate::backup::hex;
        if self.link.is_none() { return None; }
        let total = 6 + 4 + 1 + 50 + if desenhos { 4 } else { 0 };
        let mut feito = 0;
        let mut passo = |t: &Self| { feito += 1; t.progresso(acao, feito, total); };

        let luz = self.ler(&[135])?; passo(self);
        let lateral = self.ler(&[136])?; passo(self);
        let opcoes = self.ler(&[134])?; passo(self);
        let debounce = self.ler(&[145])?; passo(self);
        let sono = self.ler(&[146])?; passo(self);
        let autoos = self.ler(&[151])?; passo(self);
        let mut mapas = vec![];
        for p in 0..4 { mapas.push(hex(&self.mapa(p, true)?)); passo(self); }
        let camada_fn = hex(&self.ler_paginas(144, 0, 8)?); passo(self);
        let mut macros = std::collections::BTreeMap::new();
        for i in 0..50u8 {
            let p0 = self.ler_dados(&[139, i, 0])?;
            // empty: no event after the repeats
            if p0[2..6].iter().any(|&b| b != 0) {
                let mut m = p0.to_vec();
                m.extend(self.ler_paginas(139, i, 4)?.into_iter().skip(64));
                while m.last() == Some(&0) { m.pop(); }
                macros.insert(i, hex(&m));
            }
            passo(self);
        }
        let desenhos = if desenhos {
            let mut v = vec![];
            for k in 0..3 {
                let d = if self.exibir_desenho(k) { self.ler_paginas(140, 0, 8) } else { None };
                let Some(d) = d else { break };
                v.push(hex(&d[..384]));
                passo(self);
            }
            // restores the previous light, even if a read failed
            self.gravar(msg8(&[&[7u8][..], &luz[1..8]].concat()));
            passo(self);
            if v.len() < 3 { return None; }
            Some(v)
        } else { None };

        Some(crate::backup::Retrato {
            luz: hex(&luz[1..8]), lateral: hex(&lateral[1..8]), opcoes: hex(&opcoes[1..5]),
            debounce: debounce[2],
            sono: [0, 1, 2, 3].map(|i| u16::from_le_bytes([sono[1 + 2 * i], sono[2 + 2 * i]])),
            autoos: autoos[1], mapas, camada_fn, macros, desenhos,
        })
    }

    /// Sends the pages and waits for the write to finish (0F) after the last one.
    fn gravar_paginas(&mut self, pags: Vec<[u8; 64]>, pausa: u64) -> bool {
        self.esperar_gravacao();
        let n = pags.len();
        for (i, m) in pags.into_iter().enumerate() {
            if i + 1 == n { return self.gravar(m); }
            let Some(l) = self.link.as_mut() else { return false };
            if l.enviar(&m).is_err() { return false; }
            self.c.pacote();
            dormir(pausa);
        }
        false
    }

    /// Whole map (cmd 9, per profile) or Fn layer (cmd 16): 9 pages = 504 bytes.
    fn gravar_matriz(&mut self, cmd: u8, a: u8, dados: &[u8]) -> bool {
        let mut d = dados[..504.min(dados.len())].to_vec();
        d.resize(504, 0);
        let pags = (0..9u8).map(|p| pagina(&[cmd, a, 0xF8, 0x01, p], &d[56 * p as usize..56 * p as usize + 56])).collect();
        let ok = self.gravar_paginas(pags, 30);
        dormir(700);
        ok
    }

    fn gravar_macro(&mut self, i: u8, dados: &[u8]) -> bool {
        let mut d = dados.to_vec();
        while d.last() == Some(&0) { d.pop(); }
        let len = d.len();
        let n = len.div_ceil(56).max(1);
        d.resize(56 * n, 0);
        let pags = (0..n).map(|p| pagina(&[22, i, p as u8, (len & 255) as u8, (p + 1 == n) as u8], &d[56 * p..56 * p + 56])).collect();
        let ok = self.gravar_paginas(pags, 50);
        dormir(300);
        ok
    }

    fn gravar_desenho(&mut self, k: u8, dados: &[u8]) -> bool {
        if !self.exibir_desenho(k) { return false; }
        let mut d = dados[..384.min(dados.len())].to_vec();
        d.resize(392, 0);
        let pags = (0..7u8).map(|p| pagina(&[12, 0, 0x80, 0x01, p], &d[56 * p as usize..56 * p as usize + 56])).collect();
        self.gravar_paginas(pags, 30);
        dormir(1500);
        self.ler_paginas(140, 0, 8).is_some_and(|l| mesmo_desenho(&dados[..384], &l[..384]))
    }

    /// Writes only what differs from `atual` and rereads to verify. Returns the parts that failed.
    fn restaurar(&mut self, b: &crate::backup::Retrato, atual: &crate::backup::Retrato, partes: &Partes) -> Vec<&'static str> {
        use crate::backup::de_hex;
        let h = |s: &str| de_hex(s).unwrap_or_default();
        let mut falhas = vec![];
        let acao = "restore";
        let total = [partes.luz, partes.teclas, partes.macros, partes.opcoes].iter().filter(|&&x| x).count();
        let mut feito = 0;

        if partes.luz {
            let mut ok = true;
            let desenhos_mudam = b.desenhos.as_ref().is_some_and(|d| Some(d) != atual.desenhos.as_ref());
            if let Some(d) = b.desenhos.as_ref().filter(|_| desenhos_mudam) {
                for k in 0..3u8 { ok &= self.gravar_desenho(k, &h(&d[k as usize])); }
            }
            // main light and side strip back to back, with a single wait for the flash
            let mut ms = vec![];
            if desenhos_mudam || b.luz != atual.luz { ms.push(msg8(&[&[7u8][..], &h(&b.luz)].concat())); }
            if b.lateral != atual.lateral { ms.push(msg8(&[&[8u8][..], &h(&b.lateral)].concat())); }
            if !ms.is_empty() { self.gravar_seguidos(&ms); }
            ok &= self.ler(&[135]).is_some_and(|r| r[1..8] == h(&b.luz)[..]);
            ok &= self.ler(&[136]).is_some_and(|r| r[1..8] == h(&b.lateral)[..]);
            self.ler_luz();
            if !ok { falhas.push("luz"); }
            feito += 1; self.progresso(acao, feito, total);
        }

        if partes.teclas {
            let mut ok = true;
            for p in 0..4u8 {
                let alvo = h(&b.mapas[p as usize]);
                if b.mapas[p as usize] != atual.mapas[p as usize] {
                    self.gravar_matriz(9, p, &alvo);
                }
                ok &= self.mapa(p, true).is_some_and(|m| m[..504] == alvo[..504]);
            }
            let alvo = h(&b.camada_fn);
            if b.camada_fn != atual.camada_fn { self.gravar_matriz(16, 0, &alvo); }
            ok &= self.ler_paginas(144, 0, 8).is_some_and(|m| m[..504] == alvo[..504]);
            if !ok { falhas.push("teclas"); }
            feito += 1; self.progresso(acao, feito, total);
        }

        if partes.macros {
            let mut ok = true;
            for i in 0..50u8 {
                let alvo = b.macros.get(&i);
                if alvo == atual.macros.get(&i) { continue; }
                // delete = write 2 zero bytes
                let d = alvo.map(|m| h(m)).unwrap_or_else(|| vec![0, 0]);
                self.gravar_macro(i, &d);
                let lido = self.ler_paginas(139, i, 4);
                ok &= lido.is_some_and(|l| {
                    let n = d.len().max(6);
                    l[..n.min(256)] == { let mut x = d.clone(); x.resize(n.min(256), 0); x }[..]
                });
            }
            if !ok { falhas.push("macros"); }
            feito += 1; self.progresso(acao, feito, total);
        }

        if partes.opcoes {
            let o = h(&b.opcoes);
            if b.opcoes != atual.opcoes {
                let mut ms = vec![msg(&[6, o[0], o[1], o[2], o[3]])];
                // ledOff changed: rewrite the light so the firmware applies it (back to back, as with the button)
                if (o[1] ^ h(&atual.opcoes)[1]) & 16 != 0 { ms.extend(self.msgs_luz_atual()); }
                self.gravar_seguidos(&ms);
            }
            if b.debounce != atual.debounce { self.gravar(msg(&[17, 0, b.debounce])); }
            if b.sono != atual.sono {
                let mut m = msg(&[18]);
                for (i, s) in b.sono.iter().enumerate() { m[8 + 2 * i..10 + 2 * i].copy_from_slice(&s.to_le_bytes()); }
                self.gravar(m);
            }
            if b.autoos != atual.autoos { self.gravar(msg(&[23, b.autoos])); }
            let ok = self.ler_opcoes().is_some_and(|r| r[1..5] == o[..])
                && self.ler(&[145]).is_some_and(|r| r[2] == b.debounce);
            if !ok { falhas.push("opcoes"); }
            feito += 1; self.progresso(acao, feito, total);
        }

        self.mapas.clear();
        // maps: the key map may have changed (Knob rereads what the knob does)
        (self.c.emitir)(json!({ "t": "estado", "estado": self.c.estado(), "mapas": partes.teclas }));
        falhas
    }

    // cable and 2.4G events: col05, 4-byte report
    fn escutar(&self, caminho: String, g: u64) {
        let c = self.c.clone();
        thread::spawn(move || {
            let Ok(d) = Dispositivo::abrir(&caminho, LER) else { return };
            let mut b = [0u8; 4];
            while c.geracao.load(Ordering::SeqCst) == g {
                match d.ler(&mut b) { Ok(n) => c.aviso(&b[..n], g), Err(_) => break }
            }
        });
    }
}

#[derive(serde::Deserialize, Clone, Copy)]
pub struct Partes { pub luz: bool, pub teclas: bool, pub macros: bool, pub opcoes: bool }

pub struct K86 { c: Arc<Comum> }

impl K86 {
    pub fn iniciar(emitir: Emissor) -> Self {
        let (tx, rx) = mpsc::channel::<Trabalho>();
        let c = Arc::new(Comum {
            estado: Mutex::new(Estado::vazio("off", "")),
            flash: Mutex::new(Flash::default()),
            cv: Condvar::new(),
            geracao: AtomicU64::new(0),
            cabo: AtomicBool::new(false),
            barras_na_fila: AtomicBool::new(false),
            ultimo_aviso: Mutex::new(([0; 4], Instant::now())),
            ultimo_pacote: Mutex::new(Instant::now()),
            emitir,
            fila: Mutex::new(tx),
        });
        let t = Trabalhador {
            c: c.clone(), link: None, mapas: HashMap::new(),
            prox_busca: Instant::now(), prox_bateria: Instant::now(), prox_sinc: Instant::now(), caps: None,
        };
        thread::Builder::new().name("k86".into()).spawn(move || t.laco(rx)).unwrap();
        Self { c }
    }

    pub fn estado(&self) -> Value { self.c.estado() }

    fn pedir(&self, f: impl FnOnce(&mut Trabalhador) -> Value + Send + 'static) -> Value {
        let (tx, rx) = mpsc::channel();
        self.c.por_na_fila(Box::new(move |t| { let _ = tx.send(f(t)); }));
        rx.recv_timeout(Duration::from_secs(15))
            .unwrap_or_else(|_| json!({ "ok": false, "erro": "the keyboard didn't respond in time", "estado": self.c.estado() }))
    }

    pub fn trocar_perfil(&self, n: u8) -> Value { self.pedir(move |t| t.trocar_perfil(n)) }
    pub fn mudar_opcao(&self, k: String, v: bool) -> Value { self.pedir(move |t| t.mudar_opcao(&k, v)) }

    /// Long job (backup, restore): waits up to 5 min.
    fn pedir_longo<T: Send + 'static>(&self, f: impl FnOnce(&mut Trabalhador) -> T + Send + 'static) -> Option<T> {
        let (tx, rx) = mpsc::channel();
        self.c.por_na_fila(Box::new(move |t| { let _ = tx.send(f(t)); }));
        rx.recv_timeout(Duration::from_secs(300)).ok()
    }

    pub fn retrato(&self, desenhos: bool) -> Option<crate::backup::Retrato> {
        self.pedir_longo(move |t| t.retrato(desenhos, "backup")).flatten()
    }

    /// Snapshot of the current state (becomes the "before") and restore, in the same queue job.
    pub fn restaurar(&self, b: crate::backup::Retrato, partes: Partes, guardar_antes: impl FnOnce(&crate::backup::Retrato) -> Option<String> + Send + 'static)
        -> Result<(Option<String>, Vec<&'static str>), &'static str> {
        self.pedir_longo(move |t| {
            let desenhos = partes.luz && b.desenhos.is_some();
            let atual = t.retrato(desenhos, "before").ok_or("Couldn’t read the keyboard, so nothing was changed.")?;
            let antes = guardar_antes(&atual);
            Ok((antes, t.restaurar(&b, &atual, &partes)))
        }).unwrap_or(Err("The keyboard didn’t respond in time."))
    }

    pub fn mudar_luz(&self, cmd: u8, l: Luz, ler_desenho: bool) -> Value { self.pedir(move |t| t.mudar_luz(cmd, &l, ler_desenho)) }
    pub fn ler_desenho(&self, n: u8) -> Value { self.pedir_longo(move |t| t.desenho_json(n)).unwrap_or(Value::Null) }
    pub fn gravar_desenho(&self, n: u8, cores: HashMap<String, String>) -> Value {
        self.pedir_longo(move |t| t.gravar_desenho_codigos(n, &cores)).unwrap_or(Value::Null)
    }
    pub fn gravar_animacao(&self, quadros: Vec<HashMap<String, String>>, pausa: u8, brilho: u8) -> Value {
        self.pedir_longo(move |t| t.gravar_animacao(&quadros, pausa, brilho)).unwrap_or(Value::Null)
    }

    /// Does not wait: if the previous frame is still in the queue, this one is dropped.
    pub fn barras(&self, b: [u8; 32]) {
        if self.c.barras_na_fila.swap(true, Ordering::SeqCst) { return; }
        let c = self.c.clone();
        self.c.por_na_fila(Box::new(move |t| { c.barras_na_fila.store(false, Ordering::SeqCst); t.barras(&b); }));
    }

    pub fn ler_knob(&self, p: u8) -> Option<[[u8; 4]; 3]> {
        let (tx, rx) = mpsc::channel();
        self.c.por_na_fila(Box::new(move |t| { let _ = tx.send(t.ler_knob(p, false)); }));
        rx.recv_timeout(Duration::from_secs(15)).ok().flatten()
    }

    pub fn gravar_teclas(&self, p: u8, teclas: Vec<(u8, [u8; 4])>) -> (bool, Option<[[u8; 4]; 3]>) {
        let (tx, rx) = mpsc::channel();
        self.c.por_na_fila(Box::new(move |t| { let _ = tx.send(t.gravar_teclas(p, &teclas)); }));
        rx.recv_timeout(Duration::from_secs(15)).unwrap_or((false, None))
    }
}

// ---------- 240×135 screen (PROTOCOL.md §12): cable only ----------

const SO_CABO: &str = "Connect the USB cable to send to the screen.";
const CABO_CAIU: &str = "The cable connection dropped. Send again.";

impl Trabalhador {
    /// A handle of its own for the fast send; the link's handle keeps the rest.
    fn tela_dispositivo(&self) -> Option<Dispositivo> {
        if self.link.as_ref()?.nome() != "cabo" { return None; }
        Dispositivo::abrir(caminhos().cabo.as_ref()?, LER | ESCREVER).ok()
    }

    fn progresso_tela(&self, feito: usize, total: usize) {
        (self.c.emitir)(json!({ "t": "tela", "feito": feito, "total": total }));
    }

    /// Measured safe pace (SAFETY.md): ≥0.5 s before the announcement, 0.32 ms per packet, 0.3 s between frames.
    fn enviar_tela(&mut self, e: crate::tela::Envio) -> Result<(), &'static str> {
        let d = self.tela_dispositivo().ok_or(SO_CABO)?;
        self.esperar_gravacao();
        let total = e.quadros.len();
        let (b1, n_total) = match e.espaco { Some(s) => (s, 1u8), None => (0u8, total as u8) };
        let [l, t, r, b] = e.rect;
        let tam = (e.quadros[0].len() as u32).to_le_bytes();
        let mut n = [0u8; 64];
        n[..4].copy_from_slice(&[165, b1, n_total, e.atraso]);
        n[4] = tam[0]; n[5] = tam[1]; n[16] = tam[2]; n[17] = tam[3];
        n[8] = l as u8; n[9] = t as u8; n[10] = r as u8; n[11] = b as u8;
        n[12] = (l >> 8) as u8; n[13] = (t >> 8) as u8; n[14] = (r >> 8) as u8; n[15] = (b >> 8) as u8;
        ck7(&mut n);
        self.progresso_tela(0, total);
        dormir(500);
        // the keyboard refuses (0) while it is still writing the previous one: resend until accepted
        let t0 = Instant::now();
        loop {
            if t0.elapsed() > Duration::from_secs(90) { return Err("The keyboard didn’t accept the image. Wait a moment and send again."); }
            d.set_feature(&n).map_err(|_| CABO_CAIU)?;
            dormir(10 + total as u64);
            if let Ok(a) = d.get_feature() { if a[0] == 165 && a[1] == 1 { break; } }
            dormir(100);
        }
        self.c.pacote();
        let mut m = [0u8; 64];
        for (q, dados) in e.quadros.iter().enumerate() {
            if q > 0 { dormir(300); self.progresso_tela(q, total); self.c.pacote(); }
            let np = (dados.len() + 55) / 56;
            let mut prox = Instant::now();
            for c in 0..np {
                let ped = &dados[56 * c..(56 * c + 56).min(dados.len())];
                m.fill(0);
                m[..7].copy_from_slice(&[37, if e.espaco.is_some() { b1 } else { q as u8 }, n_total, e.atraso, (c & 255) as u8, (c >> 8) as u8, ped.len() as u8]);
                m[8..8 + ped.len()].copy_from_slice(ped);
                ck7(&mut m);
                while Instant::now() < prox { std::hint::spin_loop(); }
                d.set_feature(&m).map_err(|_| CABO_CAIU)?;
                prox = Instant::now() + Duration::from_micros(320);
            }
        }
        self.progresso_tela(total, total);
        dormir(500); // the last frame is still going to flash
        Ok(())
    }

    /// Cmd 172: wipes all pages; the end arrives as event 05 2C (~15 s).
    fn limpar_tela(&mut self) -> Result<(), &'static str> {
        let d = self.tela_dispositivo().ok_or(SO_CABO)?;
        self.esperar_gravacao();
        let antes = crate::tela::limpezas();
        d.set_feature(&msg(&[172])).map_err(|_| CABO_CAIU)?;
        self.c.pacote();
        if crate::tela::esperar_limpeza(antes, Duration::from_secs(40)) { Ok(()) }
        else { Err("The keyboard didn’t confirm. Its screen may be partly cleared.") }
    }
}

impl K86 {
    pub fn enviar_tela(&self, e: crate::tela::Envio) -> Result<(), &'static str> {
        self.pedir_longo(move |t| t.enviar_tela(e)).unwrap_or(Err("The keyboard didn’t respond in time."))
    }

    pub fn limpar_tela(&self) -> Result<(), &'static str> {
        self.pedir_longo(|t| t.limpar_tela()).unwrap_or(Err("The keyboard didn’t respond in time."))
    }
}
