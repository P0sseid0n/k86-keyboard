//! Ícone na bandeja do Windows e a janelinha que abre ao clicar nele.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::window::{Effect, EffectsBuilder};
use tauri::{AppHandle, Manager, PhysicalPosition, Rect, WebviewUrl, WebviewWindowBuilder};

pub const POPUP: &str = "bandeja";
const LARGURA: f64 = 272.0;
const ALTURA: f64 = 128.0;

fn sim() -> bool { true }

/// Ajustes que o Rust precisa conhecer (o resto fica no localStorage da janela).
#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    #[serde(default = "sim")]
    pub fechar_bandeja: bool,
}

pub struct Ajustes {
    arquivo: PathBuf,
    pub cfg: Mutex<Config>,
}

impl Ajustes {
    pub fn abrir(arquivo: PathBuf) -> Self {
        let cfg = std::fs::read_to_string(&arquivo).ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or(Config { fechar_bandeja: true });
        Self { arquivo, cfg: Mutex::new(cfg) }
    }

    pub fn salvar(&self) {
        if let Some(d) = self.arquivo.parent() { let _ = std::fs::create_dir_all(d); }
        let t = serde_json::to_string_pretty(&*self.cfg.lock().unwrap()).unwrap_or_default();
        let _ = std::fs::write(&self.arquivo, t);
    }
}

/// Quando a janelinha some por perder o foco e quando houve duplo clique:
/// evitam que o mesmo clique no ícone feche e reabra a janelinha.
#[derive(Default)]
pub struct Cliques {
    sumiu: Mutex<Option<Instant>>,
    duplo: Mutex<Option<Instant>>,
}

fn recente(m: &Mutex<Option<Instant>>, ms: u64) -> bool {
    m.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(ms))
}

pub fn abrir_principal(app: &AppHandle) {
    if let Some(p) = app.get_webview_window(POPUP) { let _ = p.hide(); }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn esconder_popup(app: &AppHandle) {
    if let Some(p) = app.get_webview_window(POPUP) { let _ = p.hide(); }
}

/// Popup perdeu o foco: some e anota a hora.
pub fn popup_sem_foco(app: &AppHandle) {
    *app.state::<Cliques>().sumiu.lock().unwrap() = Some(Instant::now());
    esconder_popup(app);
}

/// Coloca a janelinha logo acima do ícone (ou ao lado, se a barra de tarefas estiver em outra borda).
/// Usa o ponto do clique: no Windows 11 o retângulo do ícone muitas vezes vem zerado
/// (sobretudo com o ícone em "ícones ocultos"), o que jogava a janelinha no canto da tela.
fn posicionar(app: &AppHandle, clique: PhysicalPosition<f64>, icone: &Rect) {
    let Some(p) = app.get_webview_window(POPUP) else { return };
    let Ok(Some(mon)) = app.monitor_from_point(clique.x, clique.y) else { return };
    let esc = mon.scale_factor();
    // a janelinha ajusta a altura ao conteúdo; o tamanho real vale mais que o inicial
    let (w, h) = p.outer_size().map(|s| (s.width as f64, s.height as f64)).unwrap_or((LARGURA * esc, ALTURA * esc));
    let m = 6.0 * esc;
    let (mx, my) = (mon.position().x as f64, mon.position().y as f64);
    let (mw, mh) = (mon.size().width as f64, mon.size().height as f64);
    let area = mon.work_area();
    let (ax, ay) = (area.position.x as f64, area.position.y as f64);
    let (aw, ah) = (area.size.width as f64, area.size.height as f64);

    // a borda da barra de tarefas é a que falta na área útil
    let (cima, baixo) = (ay - my, (my + mh) - (ay + ah));
    let (esq, dir) = (ax - mx, (mx + mw) - (ax + aw));
    // topo do ícone: o retângulo, quando vem certo (contém o clique); senão, um pouco acima do clique
    let ip = icone.position.to_physical::<f64>(esc);
    let it = icone.size.to_physical::<f64>(esc);
    let retangulo_ok = it.width > 0.0 && clique.x >= ip.x && clique.x <= ip.x + it.width
        && clique.y >= ip.y && clique.y <= ip.y + it.height;
    let topo_icone = if retangulo_ok { ip.y } else { clique.y - 16.0 * esc };

    let (x, y) = if cima > 0.0 && cima >= baixo.max(esq).max(dir) {
        (clique.x - w / 2.0, ay + m)
    } else if esq > 0.0 && esq >= baixo.max(dir) {
        (ax + m, clique.y - h / 2.0)
    } else if dir > 0.0 && dir > baixo {
        (ax + aw - w - m, clique.y - h / 2.0)
    } else if clique.y >= ay + ah {
        // ícone na própria barra de tarefas (embaixo): logo acima dela, como os painéis do Windows
        // folga de 6 px: a borda de baixo fica na altura da dica "K86" do Windows
        (clique.x - w / 2.0, ay + ah - h - m)
    } else {
        // ícone no painel de ícones ocultos (ou barra que se esconde): acima do ícone
        (clique.x - w / 2.0, topo_icone - h - 8.0 * esc)
    };
    let x = x.clamp(ax + m, (ax + aw - w - m).max(ax + m));
    let y = y.clamp(ay + m, (ay + ah - h - m).max(ay + m));
    let _ = p.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
}

fn alternar_popup(app: &AppHandle, clique: PhysicalPosition<f64>, icone: &Rect) {
    let Some(p) = app.get_webview_window(POPUP) else { return };
    if p.is_visible().unwrap_or(false) { let _ = p.hide(); return; }
    // o clique que tirou o foco da janelinha já a fechou; não reabrir
    if recente(&app.state::<Cliques>().sumiu, 300) { return; }
    posicionar(app, clique, icone);
    let _ = p.show();
    let _ = p.set_focus();
}

/// Sem a borda fina que o Windows 11 desenha na cor de destaque (vermelha aqui) quando a janela tem foco.
/// Os cantos arredondados e a sombra do Windows continuam.
fn sem_borda(p: &tauri::WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE};
    let Ok(h) = p.hwnd() else { return };
    let cor: u32 = DWMWA_COLOR_NONE;
    unsafe {
        DwmSetWindowAttribute(h.0 as _, DWMWA_BORDER_COLOR as u32, &cor as *const u32 as _, 4);
    }
}

pub fn criar(app: &AppHandle) -> tauri::Result<()> {
    app.manage(Cliques::default());

    WebviewWindowBuilder::new(app, POPUP, WebviewUrl::App("index.html".into()))
        .title("K86")
        .inner_size(LARGURA, ALTURA)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .decorations(false)
        .transparent(true)
        .shadow(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .effects(EffectsBuilder::new().effect(Effect::Acrylic).build())
        .visible(false)
        .focused(false)
        .build()?;
    if let Some(p) = app.get_webview_window(POPUP) { sem_borda(&p); }

    let mut t = TrayIconBuilder::with_id("k86")
        .tooltip("K86")
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, ev| {
            let app = tray.app_handle();
            match ev {
                TrayIconEvent::Click { button, button_state: MouseButtonState::Up, position, rect, .. }
                    if matches!(button, MouseButton::Left | MouseButton::Right) =>
                {
                    // o soltar que vem logo depois do duplo clique não abre a janelinha
                    if recente(&app.state::<Cliques>().duplo, 600) { return; }
                    alternar_popup(app, position, &rect);
                }
                TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } => {
                    *app.state::<Cliques>().duplo.lock().unwrap() = Some(Instant::now());
                    abrir_principal(app);
                }
                _ => {}
            }
        });
    if let Some(i) = app.default_window_icon() { t = t.icon(i.clone()); }
    t.build(app)?;
    Ok(())
}
