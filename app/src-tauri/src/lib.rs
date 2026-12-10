mod atualizacao;
mod audio;
mod backup;
mod bandeja;
mod hid;
mod inicio;
mod knob;
mod musica;
mod bloqueio;
mod teclado;
mod tela;

use audio::Audio;
use backup::{Backup, Pasta};
use knob::Knob;
use tauri_plugin_dialog::DialogExt;
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::{Emitter, Manager, WindowEvent};
use teclado::K86;

type Est<'a, T> = tauri::State<'a, Arc<T>>;

async fn bloqueante<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    tauri::async_runtime::spawn_blocking(f).await.ok()
}

#[tauri::command]
fn estado(k: Est<'_, K86>) -> Value {
    k.estado()
}

/// Change made in one window (main or tray): the others learn about it as if it were a keyboard event.
fn contar_as_outras(app: &tauri::AppHandle, quem: &str, o: &str, r: &Value) {
    if r["ok"] != true { return; }
    let ev = json!({ "t": "aviso", "o": o, "estado": r["estado"], "mudou": r["mudou"] });
    for (rotulo, _) in app.webview_windows() {
        if rotulo != quem { let _ = app.emit_to(rotulo.as_str(), "k86", ev.clone()); }
    }
}

#[tauri::command]
async fn trocar_perfil(app: tauri::AppHandle, w: tauri::WebviewWindow, k: Est<'_, K86>, n: u8) -> Result<Value, ()> {
    if bloqueio::ligado() { return Ok(json!({ "ok": false, "estado": k.estado() })); }
    let k = k.inner().clone();
    let r = bloqueante(move || k.trocar_perfil(n)).await.unwrap_or(Value::Null);
    contar_as_outras(&app, w.label(), "perfil", &r);
    Ok(r)
}

#[tauri::command]
async fn mudar_opcao(app: tauri::AppHandle, w: tauri::WebviewWindow, k: Est<'_, K86>, chave: String, valor: bool) -> Result<Value, ()> {
    let k = k.inner().clone();
    let r = bloqueante(move || k.mudar_opcao(chave, valor)).await.unwrap_or(Value::Null);
    contar_as_outras(&app, w.label(), "opcao", &r);
    Ok(r)
}

/// Settings from app.json plus "start with Windows", which comes from the registry.
fn config(a: &bandeja::Ajustes) -> Value {
    let mut v = json!(*a.cfg.lock().unwrap());
    v["iniciar_windows"] = json!(inicio::ligado());
    v
}

#[tauri::command]
fn config_ler(a: tauri::State<'_, bandeja::Ajustes>) -> Value { config(&a) }

#[tauri::command]
fn config_mudar(a: tauri::State<'_, bandeja::Ajustes>, chave: String, valor: bool) -> Value {
    match chave.as_str() {
        "fechar_bandeja" => { a.cfg.lock().unwrap().fechar_bandeja = valor; a.salvar(); }
        "iniciar_windows" => { inicio::mudar(valor); }
        "procurar_atualizacao" => { a.cfg.lock().unwrap().procurar_atualizacao = valor; a.salvar(); }
        _ => {}
    }
    config(&a)
}

#[tauri::command]
fn abrir_app(app: tauri::AppHandle) { bandeja::abrir_principal(&app); }

#[tauri::command]
fn esconder_bandeja(app: tauri::AppHandle) { bandeja::esconder_popup(&app); }

#[tauri::command]
fn sair(app: tauri::AppHandle) { app.exit(0); }

#[tauri::command]
fn versao() -> &'static str { env!("CARGO_PKG_VERSION") }

/// Asks GitHub for the latest release, unless the user turned it off in Settings.
#[tauri::command]
async fn atualizacao_verificar(a: tauri::State<'_, bandeja::Ajustes>) -> Result<Value, ()> {
    if !a.cfg.lock().unwrap().procurar_atualizacao {
        return Ok(json!({ "atual": env!("CARGO_PKG_VERSION"), "nova": null }));
    }
    Ok(bloqueante(atualizacao::verificar).await.unwrap_or(Value::Null))
}

#[tauri::command]
fn atualizacao_abrir(url: String) -> bool { atualizacao::abrir(&url) }

fn perfil_atual(k: &K86) -> u8 {
    k.estado()["perfil"].as_u64().unwrap_or(1) as u8
}

/// No output enabled yet: start with the Windows default output.
fn garantir_ligadas(kn: &Knob, a: &Audio) {
    if !kn.cfg.lock().unwrap().ligadas.is_empty() { return; }
    let padrao = a.pedir(|c| c.estado().saidas.into_iter().find(|s| s.padrao).map(|s| s.id)).flatten();
    if let Some(id) = padrao {
        kn.cfg.lock().unwrap().ligadas = vec![id];
        kn.salvar();
    }
}

#[tauri::command]
async fn knob_ler(k: Est<'_, K86>, kn: Est<'_, Knob>, a: Est<'_, Audio>) -> Result<Value, ()> {
    let (k, kn, a) = (k.inner().clone(), kn.inner().clone(), a.inner().clone());
    Ok(bloqueante(move || {
        garantir_ligadas(&kn, &a);
        let p = perfil_atual(&k);
        kn.ler(p, k.ler_knob(p))
    }).await.unwrap_or(Value::Null))
}

#[tauri::command]
fn audio_estado(a: Est<'_, Audio>) -> Value {
    a.pedir(|c| c.estado()).map(|e| json!(e)).unwrap_or(Value::Null)
}

/// A gesture choice: writes to the keyboard only if the code changes (e.g. Windows volume → app).
#[tauri::command]
async fn knob_mudar(k: Est<'_, K86>, kn: Est<'_, Knob>, campo: String, valor: String) -> Result<Value, ()> {
    let (k, kn) = (k.inner().clone(), kn.inner().clone());
    Ok(bloqueante(move || {
        let p = perfil_atual(&k);
        let teclas: Vec<(u8, [u8; 4])> = match campo.as_str() {
            "giro" => knob::codigos_giro(&valor).map(|c| c.to_vec()).unwrap_or_default(),
            "aperto" => knob::codigo_aperto(&valor).map(|c| vec![(knob::APERTO, c)]).unwrap_or_default(),
            _ => vec![],
        };
        if teclas.is_empty() { return json!({ "ok": false }); }
        let (ok, cods) = k.gravar_teclas(p, teclas);
        if ok {
            let mut c = kn.cfg.lock().unwrap();
            let pk = &mut c.perfis[(p - 1) as usize];
            if campo == "giro" && knob::GIROS_APP.contains(&valor.as_str()) { pk.giro = valor.clone(); }
            if campo == "aperto" && knob::APERTOS_APP.contains(&valor.as_str()) { pk.aperto = valor.clone(); }
        }
        if ok { kn.salvar(); }
        let mut v = kn.ler(p, cods);
        v["ok"] = json!(ok);
        v
    }).await.unwrap_or(Value::Null))
}

#[tauri::command]
fn knob_passo(k: Est<'_, K86>, kn: Est<'_, Knob>, passo: u8) -> Value {
    if ![1, 2, 5].contains(&passo) { return json!({ "ok": false }); }
    let p = perfil_atual(&k);
    kn.cfg.lock().unwrap().perfis[(p - 1) as usize].passo = passo;
    kn.salvar();
    json!({ "ok": true, "passo": passo })
}

#[tauri::command]
fn knob_ligar(kn: Est<'_, Knob>, id: String, ligada: bool) -> Value {
    {
        let mut c = kn.cfg.lock().unwrap();
        c.ligadas.retain(|x| x != &id);
        if ligada { c.ligadas.push(id); }
    }
    kn.salvar();
    json!({ "ligadas": kn.cfg.lock().unwrap().ligadas })
}

/// Mouse wheel over the knob drawing: does the same action as the gesture.
#[tauri::command]
fn knob_gesto(k: Est<'_, K86>, kn: Est<'_, Knob>, a: Est<'_, Audio>, acao: String, dir: i32) {
    let p = perfil_atual(&k);
    let (passo, ligadas, app) = {
        let c = kn.cfg.lock().unwrap();
        let pk = &c.perfis[(p - 1) as usize];
        (pk.passo as i32, c.ligadas.clone(), pk.app.clone())
    };
    // for Windows volume, the step is Windows' own (2%)
    let passo = if acao == "windows" { 2 } else { passo };
    kn.acao(&a, &acao, dir.signum() * passo, ligadas, app);
}

/// "App volume": which app the turn controls, on the current profile.
#[tauri::command]
fn knob_app(k: Est<'_, K86>, kn: Est<'_, Knob>, app: String) -> Value {
    let p = perfil_atual(&k);
    kn.cfg.lock().unwrap().perfis[(p - 1) as usize].app = Some(app.clone());
    kn.salvar();
    json!({ "ok": true, "app": app })
}

// ---------- Lighting ----------

/// `qual`: 7 = main light, 8 = side strip.
#[tauri::command]
async fn luz_mudar(app: tauri::AppHandle, w: tauri::WebviewWindow, k: Est<'_, K86>, qual: u8, luz: teclado::Luz, ler_desenho: Option<bool>) -> Result<Value, ()> {
    let k = k.inner().clone();
    let r = bloqueante(move || k.mudar_luz(qual, luz, ler_desenho.unwrap_or(false))).await.unwrap_or(Value::Null);
    contar_as_outras(&app, w.label(), "luz", &r);
    Ok(r)
}

#[tauri::command]
async fn desenho_ler(app: tauri::AppHandle, w: tauri::WebviewWindow, k: Est<'_, K86>, n: u8) -> Result<Value, ()> {
    let k = k.inner().clone();
    let r = bloqueante(move || k.ler_desenho(n)).await.unwrap_or(Value::Null);
    contar_as_outras(&app, w.label(), "luz", &r);
    Ok(r)
}

#[tauri::command]
async fn desenho_gravar(app: tauri::AppHandle, w: tauri::WebviewWindow, k: Est<'_, K86>, n: u8, cores: std::collections::HashMap<String, String>) -> Result<Value, ()> {
    let k = k.inner().clone();
    let r = bloqueante(move || k.gravar_desenho(n, cores)).await.unwrap_or(Value::Null);
    contar_as_outras(&app, w.label(), "luz", &r);
    Ok(r)
}

#[tauri::command]
async fn animacao_gravar(app: tauri::AppHandle, w: tauri::WebviewWindow, k: Est<'_, K86>, quadros: Vec<std::collections::HashMap<String, String>>, pausa: u8, brilho: u8) -> Result<Value, ()> {
    let k = k.inner().clone();
    let r = bloqueante(move || k.gravar_animacao(quadros, pausa, brilho)).await.unwrap_or(Value::Null);
    contar_as_outras(&app, w.label(), "luz", &r);
    Ok(r)
}

/// The animation lives in the app (the keyboard does not return the frames): animacao.json in the app folder.
#[tauri::command]
fn animacao_ler(app: tauri::AppHandle) -> Value {
    let p = app.path().app_config_dir().unwrap_or_default().join("animacao.json");
    std::fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null)
}

#[tauri::command]
fn animacao_guardar(app: tauri::AppHandle, anim: Value) -> bool {
    let pasta = app.path().app_config_dir().unwrap_or_default();
    let _ = std::fs::create_dir_all(&pasta);
    std::fs::write(pasta.join("animacao.json"), serde_json::to_vec(&anim).unwrap_or_default()).is_ok()
}

#[tauri::command]
fn musica_ler(m: Est<'_, musica::Musica>) -> Value { json!(*m.cfg.lock().unwrap()) }

#[tauri::command]
fn musica_saida(m: Est<'_, musica::Musica>, id: Option<String>) -> Value {
    m.mudar_saida(id);
    json!(*m.cfg.lock().unwrap())
}

// ---------- Backup ----------

#[tauri::command]
fn backup_listar(pb: tauri::State<'_, Pasta>) -> Value { json!(pb.listar()) }

#[tauri::command]
async fn backup_criar(app: tauri::AppHandle, k: Est<'_, K86>, kn: Est<'_, Knob>, desenhos: bool) -> Result<Value, ()> {
    let (k, kn) = (k.inner().clone(), kn.inner().clone());
    Ok(bloqueante(move || {
        let Some(t) = k.retrato(desenhos) else {
            return json!({ "ok": false, "erro": "Couldn’t read everything from the keyboard, so nothing was saved." });
        };
        let b = Backup {
            versao: 1, id: String::new(), nome: String::new(), criado: backup::agora(), auto: None,
            firmware: k.estado()["firmware"].as_str().map(String::from), teclado: t,
            knob: Some(kn.cfg.lock().unwrap().perfis.clone()),
        };
        match app.state::<Pasta>().guardar(b) {
            Some(b) => json!({ "ok": true, "backup": b.resumo() }),
            None => json!({ "ok": false, "erro": "Couldn’t save the backup in the app folder." }),
        }
    }).await.unwrap_or(Value::Null))
}

#[tauri::command]
/// `copia`: save the current state as "Before restore" first (Undo does not save one).
async fn backup_restaurar(app: tauri::AppHandle, k: Est<'_, K86>, kn: Est<'_, Knob>, id: String, partes: teclado::Partes, copia: bool) -> Result<Value, ()> {
    let (k, kn) = (k.inner().clone(), kn.inner().clone());
    Ok(bloqueante(move || {
        let pasta = app.state::<Pasta>();
        let Some(b) = pasta.ler(&id).filter(|b| b.valido()) else {
            return json!({ "ok": false, "erro": "This backup is incomplete or damaged." });
        };
        let firmware = k.estado()["firmware"].as_str().map(String::from);
        let knob_antes = kn.cfg.lock().unwrap().perfis.clone();
        let a = app.clone();
        let guardar_antes = move |t: &backup::Retrato| {
            if !copia { return None; }
            let antes = Backup {
                versao: 1, id: String::new(), nome: String::new(), criado: backup::agora(), auto: Some("restore".into()),
                firmware, teclado: t.clone(), knob: Some(knob_antes),
            };
            a.state::<Pasta>().guardar(antes).map(|b| b.id)
        };
        match k.restaurar(b.teclado.clone(), partes, guardar_antes) {
            Err(e) => json!({ "ok": false, "erro": e }),
            Ok((antes, falhas)) => {
                if partes.teclas && !falhas.contains(&"teclas") {
                    if let Some(p) = &b.knob { kn.cfg.lock().unwrap().perfis = p.clone(); kn.salvar(); }
                }
                json!({ "ok": falhas.is_empty(), "falhas": falhas, "antes": antes, "lista": pasta.listar() })
            }
        }
    }).await.unwrap_or(Value::Null))
}

#[tauri::command]
fn backup_renomear(pb: tauri::State<'_, Pasta>, id: String, nome: String) -> Value {
    pb.renomear(&id, &nome).unwrap_or(Value::Null)
}

#[tauri::command]
fn backup_apagar(pb: tauri::State<'_, Pasta>, id: String) -> bool { pb.apagar(&id) }

#[tauri::command]
async fn backup_exportar(app: tauri::AppHandle, id: String, sugestao: String) -> Result<Value, ()> {
    Ok(bloqueante(move || {
        let nome: String = sugestao.chars().map(|c| if r#"\/:*?"<>|"#.contains(c) { '-' } else { c }).collect();
        let Some(destino) = app.dialog().file().set_title("Export backup").set_file_name(format!("{nome}.json"))
            .add_filter("K86 backup", &["json"]).blocking_save_file() else { return json!({ "ok": false, "cancelado": true }) };
        let Some(destino) = destino.as_path().map(|p| p.to_path_buf()) else { return json!({ "ok": false }) };
        let ok = app.state::<Pasta>().exportar(&id, &destino);
        json!({ "ok": ok, "arquivo": destino.file_name().map(|n| n.to_string_lossy().to_string()) })
    }).await.unwrap_or(Value::Null))
}

#[tauri::command]
async fn backup_importar(app: tauri::AppHandle) -> Result<Value, ()> {
    Ok(bloqueante(move || {
        let Some(origem) = app.dialog().file().set_title("Import backup").add_filter("K86 backup", &["json"])
            .blocking_pick_file() else { return json!({ "ok": false, "cancelado": true }) };
        let Some(origem) = origem.as_path().map(|p| p.to_path_buf()) else { return json!({ "ok": false }) };
        match app.state::<Pasta>().importar(&origem) {
            Ok(b) => json!({ "ok": true, "backup": b }),
            Err(e) => json!({ "ok": false, "erro": e }),
        }
    }).await.unwrap_or(Value::Null))
}

// ---------- Screen ----------

#[tauri::command]
fn tela_listar(g: tauri::State<'_, tela::Galeria>) -> Value { g.listar() }

#[tauri::command]
async fn tela_importar(app: tauri::AppHandle) -> Result<Value, ()> {
    Ok(bloqueante(move || {
        let Some(arqs) = app.dialog().file().set_title("Import images")
            .add_filter("Images and GIFs", &["gif", "png", "jpg", "jpeg", "webp", "bmp"]).blocking_pick_files()
            else { return json!({ "ok": false, "cancelado": true }) };
        let g = app.state::<tela::Galeria>();
        let (mut itens, mut erro) = (vec![], None);
        for a in arqs {
            let Some(p) = a.as_path() else { continue };
            match g.importar(p) { Ok(i) => itens.push(i), Err(e) => erro = Some(e) }
        }
        json!({ "ok": !itens.is_empty(), "itens": itens, "erro": erro })
    }).await.unwrap_or(Value::Null))
}

#[tauri::command]
fn tela_arquivo(g: tauri::State<'_, tela::Galeria>, id: String) -> Result<tauri::ipc::Response, ()> {
    g.arquivo(&id).map(tauri::ipc::Response::new).ok_or(())
}

#[tauri::command]
fn tela_mudar(g: tauri::State<'_, tela::Galeria>, id: String, campos: Value) -> Value {
    g.mudar(&id, &campos).map(|i| json!(i)).unwrap_or(Value::Null)
}

#[tauri::command]
fn tela_apagar(g: tauri::State<'_, tela::Galeria>, id: String) -> bool { g.apagar(&id) }

/// Raw body: see `tela::Envio::ler`.
#[tauri::command]
async fn tela_enviar(k: Est<'_, K86>, request: tauri::ipc::Request<'_>) -> Result<Value, ()> {
    // it usually arrives raw; if the binary channel fails, Tauri resends it as a JSON list of numbers
    let corpo: Vec<u8> = match request.body() {
        tauri::ipc::InvokeBody::Raw(b) => b.clone(),
        tauri::ipc::InvokeBody::Json(Value::Array(v)) => v.iter().map(|x| x.as_u64().unwrap_or(0) as u8).collect(),
        tauri::ipc::InvokeBody::Json(Value::Object(m)) => {
            // Uint8Array serialized as an object {"0": .., "1": ..}
            let mut v: Vec<(usize, u8)> = m.iter().filter_map(|(k, x)| Some((k.parse().ok()?, x.as_u64()? as u8))).collect();
            v.sort_by_key(|p| p.0);
            v.into_iter().map(|p| p.1).collect()
        }
        _ => return Ok(json!({ "ok": false, "erro": "The image data didn’t arrive." })),
    };
    let k = k.inner().clone();
    Ok(bloqueante(move || match tela::Envio::ler(&corpo) {
        Err(e) => json!({ "ok": false, "erro": e }),
        Ok((_, e)) => match k.enviar_tela(e) { Ok(()) => json!({ "ok": true }), Err(e) => json!({ "ok": false, "erro": e }) },
    }).await.unwrap_or(Value::Null))
}

#[tauri::command]
fn tela_registrar(g: tauri::State<'_, tela::Galeria>, lugar: usize, item: Option<String>, nome: String, quadros: u32, miniatura: String, ajuste: Value) -> Value {
    g.registrar(lugar, item, nome, quadros, miniatura, ajuste)
}

#[tauri::command]
async fn tela_limpar(app: tauri::AppHandle, k: Est<'_, K86>) -> Result<Value, ()> {
    let k = k.inner().clone();
    Ok(bloqueante(move || match k.limpar_tela() {
        Ok(()) => json!({ "ok": true, "registro": app.state::<tela::Galeria>().limpo() }),
        Err(e) => json!({ "ok": false, "erro": e }),
    }).await.unwrap_or(Value::Null))
}

/// Key lock mode: the windows learn about the change through the same channel as the keyboard events.
fn emissor(app: &tauri::AppHandle) -> bloqueio::Emitir {
    let h = app.clone();
    Arc::new(move |ev: Value| { let _ = h.emit("k86", ev); })
}

#[tauri::command]
fn bloqueio_estado() -> Value { bloqueio::estado() }

#[tauri::command]
fn bloqueio_ligar(app: tauri::AppHandle) -> Value {
    let r = bloqueio::ligar(emissor(&app));
    let _ = app.emit("k86", r.clone());
    r
}

#[tauri::command]
fn bloqueio_desligar(app: tauri::AppHandle) -> Value {
    let r = bloqueio::desligar();
    let _ = app.emit("k86", r.clone());
    r
}

/// Before 1.0 the app was identified as `br.local.k86`. On the first launch under the new identifier,
/// copy the old data (settings, backups and screen gallery in %APPDATA%; the window's saved
/// drawings in the WebView profile in %LOCALAPPDATA%) so nothing seems lost. Runs before any window.
fn migrar_pastas_antigas() {
    fn copiar(de: &std::path::Path, para: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(para)?;
        for e in std::fs::read_dir(de)? {
            let e = e?;
            let destino = para.join(e.file_name());
            if e.file_type()?.is_dir() { copiar(&e.path(), &destino)?; } else { std::fs::copy(e.path(), destino)?; }
        }
        Ok(())
    }
    for raiz in ["APPDATA", "LOCALAPPDATA"] {
        let Some(raiz) = std::env::var_os(raiz).map(std::path::PathBuf::from) else { continue };
        let (antiga, nova) = (raiz.join("br.local.k86"), raiz.join(IDENTIFICADOR));
        if antiga.is_dir() && !nova.exists() { let _ = copiar(&antiga, &nova); }
    }
}

const IDENTIFICADOR: &str = "io.github.p0sseid0n.k86studio";

pub fn run() {
    migrar_pastas_antigas();
    tauri::Builder::default()
        // must be the first plugin: launching the app again only brings up the existing window,
        // instead of starting a second process fighting over the keyboard's HID
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.show();
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let h = app.handle().clone();
            let pasta = app.path().app_config_dir().unwrap_or_default();
            app.manage(Arc::new(Knob::abrir(pasta.join("knob.json"))));
            app.manage(bandeja::Ajustes::abrir(pasta.join("app.json")));
            app.manage(Pasta::nova(pasta.join("backups")));
            app.manage(tela::Galeria::nova(pasta.join("tela")));
            let ha = h.clone();
            app.manage(Arc::new(Audio::iniciar(move |ev: Value| { let _ = ha.emit("k86", ev); })));
            let k = K86::iniciar(Arc::new(move |ev: Value| {
                // in key lock mode, turning and pressing the knob don't touch the sound (the drawing still follows)
                if ev["t"] == "knob" && !bloqueio::ligado() {
                    let p = ev["perfil"].as_u64().unwrap_or(1) as u8;
                    let n = ev["n"].as_u64().unwrap_or(9) as u8;
                    h.state::<Arc<Knob>>().gesto(&h.state::<Arc<Audio>>(), p, n);
                }
                let _ = h.emit("k86", ev);
            }));
            let k = Arc::new(k);
            let hm = app.handle().clone();
            app.manage(musica::Musica::iniciar(pasta.join("musica.json"), k.clone(), move |ev: Value| { let _ = hm.emit("k86", ev); }));
            app.manage(k);
            bandeja::criar(app.handle())?;
            inicio::conferir_caminho();
            // opened by Windows at sign-in: stays in the tray only (the window starts hidden in tauri.conf.json)
            if !inicio::aberto_oculto() {
                if let Some(w) = app.get_webview_window("main") { let _ = w.show(); let _ = w.set_focus(); }
            }
            Ok(())
        })
        .on_window_event(|w, ev| match (w.label(), ev) {
            ("main", WindowEvent::CloseRequested { api, .. }) => {
                let app = w.app_handle();
                if app.state::<bandeja::Ajustes>().cfg.lock().unwrap().fechar_bandeja {
                    api.prevent_close();
                    let _ = w.hide();
                } else {
                    // the tray's small window, even hidden, would keep the app alive
                    app.exit(0);
                }
            }
            (bandeja::POPUP, WindowEvent::Focused(false)) => bandeja::popup_sem_foco(w.app_handle()),
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            estado, trocar_perfil, mudar_opcao, knob_ler, knob_mudar, knob_passo, knob_ligar, knob_gesto, knob_app, audio_estado,
            config_ler, config_mudar, abrir_app, esconder_bandeja, sair, versao, atualizacao_verificar, atualizacao_abrir,
            backup_listar, backup_criar, backup_restaurar, backup_renomear, backup_apagar, backup_exportar, backup_importar,
            tela_listar, tela_importar, tela_arquivo, tela_mudar, tela_apagar, tela_enviar, tela_registrar, tela_limpar,
            bloqueio_estado, bloqueio_ligar, bloqueio_desligar, luz_mudar, musica_ler, musica_saida,
            desenho_ler, desenho_gravar, animacao_gravar, animacao_ler, animacao_guardar
        ])
        .run(tauri::generate_context!())
        .expect("failed to start the K86 app");
}
