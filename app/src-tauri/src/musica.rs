//! Música com o som real do PC (PROTOCOLO.md §6): quando a luz principal está no modo Música (20 ou 22),
//! captura o que toca na saída de som (WASAPI loopback), calcula o espectro e manda 32 barras de 0 a 6
//! a cada 40 ms (cmd 13, sem gravar na flash). O teclado não ouve o som sozinho: só funciona com o app aberto.

use crate::teclado::K86;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{
    eConsole, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED};

const N: usize = 2048;
const BARRAS: usize = 32;
const QUADRO: Duration = Duration::from_millis(40);

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct Config {
    /// None: a saída padrão do Windows (acompanha quando ela muda)
    #[serde(default)]
    pub saida: Option<String>,
}

pub struct Musica {
    pub cfg: Mutex<Config>,
    arquivo: PathBuf,
}

impl Musica {
    pub fn iniciar(arquivo: PathBuf, k: Arc<K86>, emitir: impl Fn(Value) + Send + 'static) -> Arc<Self> {
        let cfg = std::fs::read(&arquivo).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let m = Arc::new(Self { cfg: Mutex::new(cfg), arquivo });
        let m2 = m.clone();
        thread::Builder::new().name("musica".into()).spawn(move || laco(m2, k, emitir)).unwrap();
        m
    }

    pub fn mudar_saida(&self, id: Option<String>) {
        self.cfg.lock().unwrap().saida = id;
        if let Some(p) = self.arquivo.parent() { let _ = std::fs::create_dir_all(p); }
        let _ = std::fs::write(&self.arquivo, serde_json::to_vec_pretty(&*self.cfg.lock().unwrap()).unwrap_or_default());
    }
}

fn ativo(e: &Value) -> bool {
    e["conn"] != "off" && e["ledoff"] != true && matches!(e["luz"]["modo"].as_u64(), Some(20) | Some(22))
}

struct Captura {
    cliente: IAudioClient,
    cap: IAudioCaptureClient,
    canais: usize,
    float: bool,
    taxa: f32,
    id: Option<String>,
}

impl Captura {
    fn abrir(en: &IMMDeviceEnumerator, id: Option<&str>) -> Option<Self> {
        unsafe {
            let dev = match id {
                Some(id) => {
                    let w: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
                    en.GetDevice(PCWSTR(w.as_ptr())).ok()?
                }
                None => en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?,
            };
            let real = dev.GetId().ok().and_then(|p| { let s = p.to_string().ok(); CoTaskMemFree(Some(p.0 as _)); s });
            let cliente: IAudioClient = dev.Activate(CLSCTX_ALL, None).ok()?;
            let fmt = cliente.GetMixFormat().ok()?;
            let f: WAVEFORMATEX = *fmt;
            let r = cliente.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 2_000_000, 0, fmt, None);
            CoTaskMemFree(Some(fmt as _));
            r.ok()?;
            let cap: IAudioCaptureClient = cliente.GetService().ok()?;
            cliente.Start().ok()?;
            // formato do mixer: quase sempre float de 32 bits; 16 bits inteiro como reserva
            let bits = f.wBitsPerSample;
            if bits != 32 && bits != 16 { return None; }
            Some(Self { cliente, cap, canais: f.nChannels.max(1) as usize, float: bits == 32, taxa: f.nSamplesPerSec as f32, id: real })
        }
    }

    /// Junta o que chegou desde a última leitura, em mono, no fim de `anel`.
    fn ler(&self, anel: &mut Vec<f32>) -> Option<usize> {
        let antes = anel.len();
        unsafe {
            loop {
                let Ok(n) = self.cap.GetNextPacketSize() else { return None };
                if n == 0 { return Some(anel.len() - antes); }
                let (mut p, mut quadros, mut flags) = (std::ptr::null_mut(), 0u32, 0u32);
                if self.cap.GetBuffer(&mut p, &mut quadros, &mut flags, None, None).is_err() { return None; }
                let silencio = flags & 2 != 0; // AUDCLNT_BUFFERFLAGS_SILENT
                for q in 0..quadros as usize {
                    let mut s = 0.0;
                    if !silencio {
                        for c in 0..self.canais {
                            let i = q * self.canais + c;
                            s += if self.float { *(p as *const f32).add(i) } else { *(p as *const i16).add(i) as f32 / 32768.0 };
                        }
                    }
                    anel.push(s / self.canais as f32);
                }
                let _ = self.cap.ReleaseBuffer(quadros);
            }
        }
    }
}

impl Drop for Captura {
    fn drop(&mut self) { unsafe { let _ = self.cliente.Stop(); } }
}

fn id_padrao(en: &IMMDeviceEnumerator) -> Option<String> {
    unsafe {
        let d = en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
        let p = d.GetId().ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as _));
        s
    }
}

/// FFT radix 2 no lugar (re, im).
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j |= bit;
        if i < j { re.swap(i, j); im.swap(i, j); }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f32::consts::PI / len as f32;
        let (wr, wi) = (ang.cos(), ang.sin());
        for i in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0f32, 0.0f32);
            for k in 0..len / 2 {
                let (a, b) = (i + k, i + k + len / 2);
                let (tr, ti) = (re[b] * cr - im[b] * ci, re[b] * ci + im[b] * cr);
                re[b] = re[a] - tr; im[b] = im[a] - ti;
                re[a] += tr; im[a] += ti;
                let nr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr; cr = nr;
            }
        }
        len <<= 1;
    }
}

/// Espectro → 32 faixas em escala logarítmica (50 Hz a 14 kHz), com ganho automático e queda suave.
struct Analise { janela: Vec<f32>, pico: f32, nivel: [f32; BARRAS] }

impl Analise {
    fn nova() -> Self {
        let janela = (0..N).map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (N - 1) as f32).cos()).collect();
        Self { janela, pico: -40.0, nivel: [0.0; BARRAS] }
    }

    fn barras(&mut self, amostras: &[f32], taxa: f32) -> [u8; BARRAS] {
        let mut re: Vec<f32> = amostras.iter().zip(&self.janela).map(|(a, w)| a * w).collect();
        let mut im = vec![0.0; N];
        fft(&mut re, &mut im);
        let bin = |hz: f32| ((hz * N as f32 / taxa) as usize).clamp(1, N / 2 - 1);
        let (lo, hi) = (50.0f32, 14_000.0f32);
        let mut db = [f32::MIN; BARRAS];
        for (b, v) in db.iter_mut().enumerate() {
            let f0 = lo * (hi / lo).powf(b as f32 / BARRAS as f32);
            let f1 = lo * (hi / lo).powf((b + 1) as f32 / BARRAS as f32);
            let (a, z) = (bin(f0), bin(f1).max(bin(f0) + 1));
            let m = (a..z).map(|k| (re[k] * re[k] + im[k] * im[k]).sqrt()).fold(0.0, f32::max);
            *v = 20.0 * (m + 1e-6).log10();
        }
        // ganho automático: o pico sobe na hora e desce devagar; 36 dB abaixo dele é zero
        let topo = db.iter().cloned().fold(f32::MIN, f32::max);
        self.pico = if topo > self.pico { topo } else { (self.pico - 0.15).max(-10.0) };
        let mut out = [0u8; BARRAS];
        for b in 0..BARRAS {
            let alvo = ((db[b] - (self.pico - 36.0)) / 36.0).clamp(0.0, 1.0) * 6.0;
            // sobe na hora, desce no máximo 0,5 por quadro
            self.nivel[b] = if alvo > self.nivel[b] { alvo } else { (self.nivel[b] - 0.5).max(alvo) };
            out[b] = self.nivel[b].round() as u8;
        }
        out
    }
}

fn laco(m: Arc<Musica>, k: Arc<K86>, emitir: impl Fn(Value)) {
    unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
    let Ok(en): windows::core::Result<IMMDeviceEnumerator> = (unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }) else { return };
    let mut cap: Option<Captura> = None;
    let mut anel: Vec<f32> = Vec::with_capacity(N * 4);
    let mut an = Analise::nova();
    let mut prox = Instant::now();
    let mut conferir = Instant::now();
    let mut tocando = false;
    let mut ultimo_som = Instant::now();
    loop {
        if !ativo(&k.estado()) {
            if tocando { emitir(json!({ "t": "barras", "b": vec![0u8; BARRAS] })); tocando = false; }
            cap = None;
            thread::sleep(Duration::from_millis(200));
            continue;
        }
        tocando = true;
        let alvo = m.cfg.lock().unwrap().saida.clone();
        // a saída escolhida mudou, ou a padrão do Windows mudou
        if conferir.elapsed() > Duration::from_secs(1) {
            conferir = Instant::now();
            let quer = alvo.clone().or_else(|| id_padrao(&en));
            if cap.as_ref().is_some_and(|c| c.id != quer) { cap = None; }
        }
        if cap.is_none() {
            cap = Captura::abrir(&en, alvo.as_deref());
            if cap.is_none() && alvo.is_some() { cap = Captura::abrir(&en, None); } // a escolhida sumiu: usa a padrão
            if cap.is_none() { thread::sleep(Duration::from_secs(1)); continue; }
        }
        let c = cap.as_ref().unwrap();
        match c.ler(&mut anel) {
            None => { cap = None; continue; }
            Some(0) => {
                // sem som, o loopback não manda nada: completa com silêncio para as barras caírem
                if ultimo_som.elapsed() > Duration::from_millis(60) {
                    let n = (c.taxa * ultimo_som.elapsed().as_secs_f32()) as usize;
                    anel.extend(std::iter::repeat(0.0).take(n.min(N)));
                    ultimo_som = Instant::now();
                }
            }
            Some(_) => ultimo_som = Instant::now(),
        }
        if anel.len() > N { anel.drain(..anel.len() - N); }
        if Instant::now() >= prox {
            prox = Instant::now() + QUADRO;
            let mut bloco = vec![0.0; N - anel.len()];
            bloco.extend_from_slice(&anel);
            let b = an.barras(&bloco, c.taxa);
            k.barras(b);
            emitir(json!({ "t": "barras", "b": b }));
        }
        thread::sleep(Duration::from_millis(8));
    }
}
