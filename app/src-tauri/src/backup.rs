//! Backups do teclado: retratos guardados como .json na pasta do app (`backups/`).
//! O que entra e por quê: PROTOCOLO.md §4–§13. As imagens da tela ficam de fora: o teclado não as devolve.

use crate::knob::PerfilKnob;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Quantos backups automáticos ficam guardados.
const AUTOS: usize = 5;

pub fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }

pub fn de_hex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 { return None; }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

/// O que foi lido do teclado. Os campos binários vão em hex.
#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Retrato {
    /// cmd 135, bytes 1..8: modo, velocidade, brilho, opção, R, G, B
    pub luz: String,
    /// cmd 136, bytes 1..8
    pub lateral: String,
    /// cmd 134, bytes 1..5
    pub opcoes: String,
    pub debounce: u8,
    /// segundos: sono leve BT, sono leve 2.4G, profundo BT, profundo 2.4G
    pub sono: [u16; 4],
    pub autoos: u8,
    /// mapa de teclas dos perfis 1–4 (cmd 137), 512 bytes cada
    pub mapas: Vec<String>,
    /// camada Fn (cmd 144, camada 0), 512 bytes
    #[serde(rename = "fn")]
    pub camada_fn: String,
    /// macros não vazias: nº → bytes (sem os zeros do fim)
    pub macros: BTreeMap<u8, String>,
    /// desenhos de cor por tecla 1–3 (cmd 140), 384 bytes cada; só quando pedidos
    #[serde(default)]
    pub desenhos: Option<Vec<String>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Backup {
    pub versao: u32,
    pub id: String,
    #[serde(default)]
    pub nome: String,
    /// ms desde 1970
    pub criado: u64,
    /// "restore" = feito sozinho antes de uma restauração
    #[serde(default)]
    pub auto: Option<String>,
    #[serde(default)]
    pub firmware: Option<String>,
    pub teclado: Retrato,
    /// ações do knob que o app faz (sem as saídas ligadas, que são deste PC)
    #[serde(default)]
    pub knob: Option<[PerfilKnob; 4]>,
}

impl Backup {
    pub fn resumo(&self) -> Value {
        json!({
            "id": self.id, "nome": self.nome, "criado": self.criado, "auto": self.auto,
            "firmware": self.firmware, "macros": self.teclado.macros.len(),
            "desenhos": self.teclado.desenhos.is_some(),
        })
    }

    /// Confere tamanhos antes de mandar algo ao teclado (arquivo importado ou editado à mão).
    pub fn valido(&self) -> bool {
        let t = &self.teclado;
        let tam = |s: &str, n: usize| de_hex(s).is_some_and(|b| b.len() == n);
        tam(&t.luz, 7) && tam(&t.lateral, 7) && tam(&t.opcoes, 4)
            && t.mapas.len() == 4 && t.mapas.iter().all(|m| tam(m, 512)) && tam(&t.camada_fn, 512)
            && t.macros.iter().all(|(&i, m)| i < 50 && de_hex(m).is_some_and(|b| b.len() <= 256))
            && t.desenhos.as_ref().map_or(true, |d| d.len() == 3 && d.iter().all(|x| tam(x, 384)))
            && t.debounce <= 10
    }
}

pub fn agora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub struct Pasta { dir: PathBuf }

impl Pasta {
    pub fn nova(dir: PathBuf) -> Self { Self { dir } }

    fn arquivo(&self, id: &str) -> Option<PathBuf> {
        // id só com dígitos: nada de caminhos vindos da interface
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) { return None; }
        Some(self.dir.join(format!("{id}.json")))
    }

    fn todos(&self) -> Vec<Backup> {
        let Ok(ls) = std::fs::read_dir(&self.dir) else { return vec![] };
        let mut v: Vec<Backup> = ls.flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
            .filter_map(|e| ler_arquivo(&e.path()))
            .collect();
        v.sort_by(|a, b| b.criado.cmp(&a.criado));
        v
    }

    pub fn listar(&self) -> Vec<Value> { self.todos().iter().map(|b| b.resumo()).collect() }

    pub fn ler(&self, id: &str) -> Option<Backup> { ler_arquivo(&self.arquivo(id)?) }

    fn novo_id(&self) -> String {
        let mut n = agora();
        while self.arquivo(&n.to_string()).is_some_and(|p| p.exists()) { n += 1; }
        n.to_string()
    }

    pub fn guardar(&self, mut b: Backup) -> Option<Backup> {
        if b.id.is_empty() { b.id = self.novo_id(); }
        std::fs::create_dir_all(&self.dir).ok()?;
        std::fs::write(self.arquivo(&b.id)?, serde_json::to_vec_pretty(&b).ok()?).ok()?;
        if b.auto.is_some() { self.podar(); }
        Some(b)
    }

    /// Mantém só os automáticos mais novos.
    fn podar(&self) {
        for b in self.todos().into_iter().filter(|b| b.auto.is_some()).skip(AUTOS) {
            if let Some(p) = self.arquivo(&b.id) { let _ = std::fs::remove_file(p); }
        }
    }

    pub fn renomear(&self, id: &str, nome: &str) -> Option<Value> {
        let mut b = self.ler(id)?;
        b.nome = nome.trim().chars().take(60).collect();
        Some(self.guardar(b)?.resumo())
    }

    pub fn apagar(&self, id: &str) -> bool {
        self.arquivo(id).is_some_and(|p| std::fs::remove_file(p).is_ok())
    }

    pub fn exportar(&self, id: &str, destino: &Path) -> bool {
        let Some(mut b) = self.ler(id) else { return false };
        b.id = String::new();
        serde_json::to_vec_pretty(&b).ok().is_some_and(|t| std::fs::write(destino, t).is_ok())
    }

    /// Lê um arquivo exportado e guarda como um backup novo (fica com a data original).
    pub fn importar(&self, origem: &Path) -> Result<Value, &'static str> {
        let mut b = ler_arquivo(origem).ok_or("This file isn’t a K86 backup.")?;
        if !b.valido() { return Err("This backup is incomplete or damaged."); }
        b.id = String::new();
        b.auto = None;
        if b.nome.is_empty() {
            b.nome = origem.file_stem().map(|s| s.to_string_lossy().chars().take(60).collect()).unwrap_or_default();
        }
        self.guardar(b).map(|b| b.resumo()).ok_or("Couldn’t save the backup in the app folder.")
    }
}

fn ler_arquivo(p: &Path) -> Option<Backup> {
    let b: Backup = serde_json::from_slice(&std::fs::read(p).ok()?).ok()?;
    (b.versao == 1).then_some(b)
}
