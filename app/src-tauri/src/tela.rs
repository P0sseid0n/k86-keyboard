//! 240×135 screen (PROTOCOL.md §12): the app's gallery, a record of what was sent to each slot
//! and what sending needs. The keyboard does not return the images, so the app remembers what it sent.
//! The sending itself runs on the keyboard thread (`teclado.rs`, "screen" block).

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Slots: 0 = GIF; 1..5 = still images (keyboard spaces 0..4).
pub const LUGARES: usize = 6;
pub const MAX_QUADROS: usize = 122;

pub struct Envio {
    /// None = GIF; Some(space 0..4) = still image
    pub espaco: Option<u8>,
    pub atraso: u8,
    pub rect: [u16; 4],
    pub quadros: Vec<Vec<u8>>,
}

impl Envio {
    /// Raw body from the interface: 16-byte header
    /// [slot, delay, 0, 0, left u16, top u16, right u16, bottom u16, 4 × 0] + RGB565 frames (column by column) of the same size.
    pub fn ler(b: &[u8]) -> Result<(usize, Envio), &'static str> {
        if b.len() < 16 { return Err("The image data didn’t arrive complete."); }
        let lugar = b[0] as usize;
        let u = |i: usize| u16::from_le_bytes([b[i], b[i + 1]]);
        let rect = [u(4), u(6), u(8), u(10)];
        let [l, t, r, bb] = rect;
        if lugar >= LUGARES || l >= r || t >= bb || r > 240 || bb > 135 { return Err("The image area is outside the 240 × 135 screen."); }
        let tam = (r - l) as usize * (bb - t) as usize * 2;
        let dados = &b[16..];
        if dados.is_empty() || dados.len() % tam != 0 { return Err("The image data didn’t arrive complete."); }
        let n = dados.len() / tam;
        if lugar == 0 && !(2..=MAX_QUADROS).contains(&n) { return Err("A GIF needs between 2 and 122 frames."); }
        if lugar > 0 && n != 1 { return Err("A still image has exactly one frame."); }
        let quadros = dados.chunks(tam).map(|c| c.to_vec()).collect();
        let espaco = if lugar == 0 { None } else { Some(lugar as u8 - 1) };
        Ok((lugar, Envio { espaco, atraso: b[1], rect, quadros }))
    }
}

// ---------- wipe (cmd 172): the keyboard sends 05 2C when it finishes ----------

static LIMPEZAS: Mutex<u64> = Mutex::new(0);
static LIMPOU: Condvar = Condvar::new();

pub fn limpeza_concluida() {
    *LIMPEZAS.lock().unwrap() += 1;
    LIMPOU.notify_all();
}
pub fn limpezas() -> u64 { *LIMPEZAS.lock().unwrap() }
pub fn esperar_limpeza(antes: u64, ate: Duration) -> bool {
    let g = LIMPEZAS.lock().unwrap();
    let (g, _) = LIMPOU.wait_timeout_while(g, ate, |n| *n == antes).unwrap();
    *g != antes
}

// ---------- gallery and record ----------

fn agora() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Item {
    pub id: String,
    pub nome: String,
    /// "gif" (2 frames or more) | "imagem" (still image)
    pub tipo: String,
    pub ext: String,
    pub quadros: u32,
    pub criado: u64,
    /// framing, rotation, frame trimming and speed, as the interface left them
    #[serde(default)] pub ajuste: Value,
    /// 240×135 preview already adjusted (data URL)
    #[serde(default)] pub miniatura: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Lugar {
    /// "?" = unknown (sent outside the app) | "vazio" (empty) | "cheio" (filled)
    pub estado: String,
    #[serde(default)] pub item: Option<String>,
    #[serde(default)] pub nome: Option<String>,
    #[serde(default)] pub quadros: u32,
    #[serde(default)] pub miniatura: String,
    #[serde(default)] pub quando: u64,
    /// framing and range used when sending (the GIF thumbnail animates with them)
    #[serde(default)] pub ajuste: Value,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Registro {
    pub lugares: Vec<Lugar>,
    /// the main page is the last one written
    pub principal: Option<usize>,
}

impl Default for Registro {
    fn default() -> Self {
        Self { lugares: vec![Lugar { estado: "?".into(), ..Default::default() }; LUGARES], principal: None }
    }
}

pub struct Galeria {
    pasta: PathBuf,
    itens: Mutex<Vec<Item>>,
    reg: Mutex<Registro>,
}

fn ler_json<T: for<'a> Deserialize<'a>>(p: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}

fn gravar_json(p: &Path, v: &impl Serialize) {
    if let Ok(s) = serde_json::to_vec_pretty(v) {
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, s).is_ok() { let _ = std::fs::rename(&tmp, p); }
    }
}

const EXTS: [&str; 6] = ["gif", "png", "jpg", "jpeg", "webp", "bmp"];

impl Galeria {
    pub fn nova(pasta: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&pasta);
        let itens = ler_json(&pasta.join("galeria.json")).unwrap_or_default();
        let mut reg: Registro = ler_json(&pasta.join("lugares.json")).unwrap_or_default();
        reg.lugares.resize(LUGARES, Lugar { estado: "?".into(), ..Default::default() });
        Self { pasta, itens: Mutex::new(itens), reg: Mutex::new(reg) }
    }

    fn salvar_itens(&self, v: &[Item]) { gravar_json(&self.pasta.join("galeria.json"), &v); }
    fn salvar_reg(&self, r: &Registro) { gravar_json(&self.pasta.join("lugares.json"), r); }

    pub fn listar(&self) -> Value {
        let mut itens = self.itens.lock().unwrap().clone();
        itens.sort_by(|a, b| b.criado.cmp(&a.criado));
        json!({ "itens": itens, "registro": *self.reg.lock().unwrap() })
    }

    pub fn importar(&self, origem: &Path) -> Result<Item, &'static str> {
        let ext = origem.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        if !EXTS.contains(&ext.as_str()) { return Err("Only GIF, PNG, JPG, WebP and BMP files can be used."); }
        let nome = origem.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Image".into());
        let mut itens = self.itens.lock().unwrap();
        let mut id = format!("{:x}", agora());
        while itens.iter().any(|i| i.id == id) { id.push('x'); }
        std::fs::copy(origem, self.pasta.join(format!("{id}.{ext}"))).map_err(|_| "Couldn’t copy the file into the app folder.")?;
        let tipo = if ext == "gif" { "gif" } else { "imagem" };
        let it = Item { id, nome, tipo: tipo.into(), ext, quadros: 1, criado: agora(), ajuste: Value::Null, miniatura: String::new() };
        itens.push(it.clone());
        self.salvar_itens(&itens);
        Ok(it)
    }

    pub fn arquivo(&self, id: &str) -> Option<Vec<u8>> {
        let ext = self.itens.lock().unwrap().iter().find(|i| i.id == id)?.ext.clone();
        std::fs::read(self.pasta.join(format!("{id}.{ext}"))).ok()
    }

    /// Fields the interface discovers or changes: name, type, frames, adjustment, thumbnail.
    pub fn mudar(&self, id: &str, v: &Value) -> Option<Item> {
        let mut itens = self.itens.lock().unwrap();
        let it = itens.iter_mut().find(|i| i.id == id)?;
        if let Some(n) = v["nome"].as_str() {
            let n = n.trim();
            if !n.is_empty() { it.nome = n.chars().take(60).collect(); }
        }
        if let Some(t) = v["tipo"].as_str() { if t == "gif" || t == "imagem" { it.tipo = t.into(); } }
        if let Some(q) = v["quadros"].as_u64() { it.quadros = q as u32; }
        if !v["ajuste"].is_null() { it.ajuste = v["ajuste"].clone(); }
        if let Some(m) = v["miniatura"].as_str() { it.miniatura = m.into(); }
        let r = it.clone();
        self.salvar_itens(&itens);
        Some(r)
    }

    pub fn apagar(&self, id: &str) -> bool {
        let mut itens = self.itens.lock().unwrap();
        let Some(i) = itens.iter().position(|x| x.id == id) else { return false };
        let it = itens.remove(i);
        let _ = std::fs::remove_file(self.pasta.join(format!("{}.{}", it.id, it.ext)));
        self.salvar_itens(&itens);
        true
    }

    /// After a confirmed send: the slot keeps the preview and becomes the main page.
    pub fn registrar(&self, lugar: usize, item: Option<String>, nome: String, quadros: u32, miniatura: String, ajuste: Value) -> Value {
        let mut r = self.reg.lock().unwrap();
        if lugar < LUGARES {
            r.lugares[lugar] = Lugar { estado: "cheio".into(), item, nome: Some(nome), quadros, miniatura, quando: agora(), ajuste };
            r.principal = Some(lugar);
            self.salvar_reg(&r);
        }
        json!(*r)
    }

    pub fn limpo(&self) -> Value {
        let mut r = self.reg.lock().unwrap();
        r.lugares = vec![Lugar { estado: "vazio".into(), ..Default::default() }; LUGARES];
        r.principal = None;
        self.salvar_reg(&r);
        json!(*r)
    }
}
