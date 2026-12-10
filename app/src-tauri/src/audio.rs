//! Windows audio (Core Audio): outputs, microphone and the focused app.
//! A dedicated thread talks to COM; callers put jobs in its queue.
//! There are no Windows notifications here: the thread rereads everything every 200 ms and emits when something changes.

use serde::Serialize;
use serde_json::{json, Value};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use windows::core::{Interface, GUID, HRESULT, IUnknown, PCWSTR, PWSTR};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eCapture, eConsole, eMultimedia, eRender, AudioSessionStateExpired, IAudioSessionControl2, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED, STGM_READ};
use windows::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

#[derive(Clone, Serialize, PartialEq)]
pub struct Saida {
    pub id: String,
    pub nome: String,
    pub vol: u8,
    pub mudo: bool,
    pub padrao: bool,
}

#[derive(Clone, Serialize, PartialEq)]
pub struct Foco {
    pub nome: String,
    pub vol: u8,
    pub mudo: bool,
}

/// An app with an open audio session, on any output.
#[derive(Clone, Serialize, PartialEq)]
pub struct AppSom {
    pub exe: String,
    pub nome: String,
    pub vol: u8,
    pub mudo: bool,
}

#[derive(Clone, Serialize, PartialEq, Default)]
pub struct EstadoAudio {
    pub saidas: Vec<Saida>,
    pub apps: Vec<AppSom>,
    /// None: the focused app is not playing sound (no audio session)
    pub foco: Option<Foco>,
    pub foco_nome: Option<String>,
    pub mic: Option<bool>,
}

pub struct Com {
    en: IMMDeviceEnumerator,
    /// last focused app that is not K86 itself (clicking the app would make it the focused one)
    foco_pid: u32,
    eu: u32,
}

fn pct(v: f32) -> u8 { (v * 100.0).round().clamp(0.0, 100.0) as u8 }

fn nome_processo(pid: u32) -> Option<String> {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 520];
        let mut n = buf.len() as u32;
        let r = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n);
        let _ = CloseHandle(h);
        r.ok()?;
        let caminho = String::from_utf16_lossy(&buf[..n as usize]);
        Some(caminho.rsplit('\\').next()?.to_string())
    }
}

/// Presses and releases a volume key (VK_VOLUME_UP/DOWN/MUTE). It is the only way to make
/// Windows show its volume flyout; changing the volume through the API shows nothing.
fn tecla_volume(vk: u16) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    };
    let mut e: [INPUT; 2] = unsafe { std::mem::zeroed() };
    for (i, solta) in [0, KEYEVENTF_KEYUP].into_iter().enumerate() {
        e[i].r#type = INPUT_KEYBOARD;
        e[i].Anonymous.ki = KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: KEYEVENTF_EXTENDEDKEY | solta, time: 0, dwExtraInfo: 0 };
    }
    unsafe { SendInput(2, e.as_ptr(), std::mem::size_of::<INPUT>() as i32); }
}

/// Waits (up to 150 ms) for Windows to apply the key, so the app's exact value is not overwritten by it.
fn esperar(mudou: impl Fn() -> bool) {
    for _ in 0..15 {
        if mudou() { return; }
        thread::sleep(Duration::from_millis(10));
    }
}

/// Default output volume with the Windows flyout: the key shows the flyout (and changes 2%),
/// then the app sets the exact value of the chosen step. The flyout follows the change.
fn volume_com_aviso(v: &IAudioEndpointVolume, novo: f32) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_VOLUME_DOWN, VK_VOLUME_UP};
    unsafe {
        let antes = v.GetMasterVolumeLevelScalar().unwrap_or(0.0);
        let subir = novo >= antes;
        tecla_volume(if subir { VK_VOLUME_UP } else { VK_VOLUME_DOWN });
        // at the limit (0% or 100%) the key changes nothing: there is nothing to wait for
        let no_limite = if subir { antes >= 0.995 } else { antes <= 0.005 };
        if !no_limite { esperar(|| (v.GetMasterVolumeLevelScalar().unwrap_or(antes) - antes).abs() > 0.001); }
        let _ = v.SetMasterVolumeLevelScalar(novo, std::ptr::null());
        let _ = v.SetMute(false, std::ptr::null());
    }
}

/// Default output mute through the mute key (shows the flyout), confirming the state at the end.
fn mudo_com_aviso(v: &IAudioEndpointVolume, mudo: bool) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_VOLUME_MUTE;
    unsafe {
        let agora = || v.GetMute().map(|b| b.as_bool()).unwrap_or(false);
        if agora() != mudo {
            tecla_volume(VK_VOLUME_MUTE);
            esperar(|| agora() == mudo);
        }
        let _ = v.SetMute(mudo, std::ptr::null());
    }
}

/// "Discord.exe" → "Discord"
fn nome_bonito(exe: &str) -> String {
    let n = exe.strip_suffix(".exe").or(exe.strip_suffix(".EXE")).unwrap_or(exe);
    let mut c = n.chars();
    c.next().map(|p| p.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

impl Com {
    fn novo() -> windows::core::Result<Self> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            Ok(Self { en, foco_pid: 0, eu: std::process::id() })
        }
    }

    fn id(d: &IMMDevice) -> Option<String> {
        unsafe {
            let p = d.GetId().ok()?;
            let s = p.to_string().ok();
            CoTaskMemFree(Some(p.0 as _));
            s
        }
    }

    fn volume(d: &IMMDevice) -> Option<IAudioEndpointVolume> { unsafe { d.Activate(CLSCTX_ALL, None).ok() } }

    fn saida(&self, id: &str) -> Option<IAudioEndpointVolume> {
        unsafe {
            let w: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
            let d = self.en.GetDevice(windows::core::PCWSTR(w.as_ptr())).ok()?;
            Self::volume(&d)
        }
    }

    fn padrao(&self) -> Option<IAudioEndpointVolume> {
        unsafe { Self::volume(&self.en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?) }
    }

    fn mic(&self) -> Option<IAudioEndpointVolume> {
        unsafe { Self::volume(&self.en.GetDefaultAudioEndpoint(eCapture, eConsole).ok()?) }
    }

    fn saidas(&self) -> Vec<Saida> {
        let mut out = Vec::new();
        unsafe {
            let padrao = self.en.GetDefaultAudioEndpoint(eRender, eConsole).ok().and_then(|d| Self::id(&d));
            let Ok(lista) = self.en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else { return out };
            let n = lista.GetCount().unwrap_or(0);
            for i in 0..n {
                let Ok(d) = lista.Item(i) else { continue };
                let (Some(id), Some(v)) = (Self::id(&d), Self::volume(&d)) else { continue };
                let nome = d
                    .OpenPropertyStore(STGM_READ)
                    .and_then(|p| p.GetValue(&PKEY_Device_FriendlyName))
                    .map(|pv| pv.to_string())
                    .unwrap_or_else(|_| "Output".into());
                out.push(Saida {
                    padrao: padrao.as_deref() == Some(id.as_str()),
                    vol: pct(v.GetMasterVolumeLevelScalar().unwrap_or(0.0)),
                    mudo: v.GetMute().map(|b| b.as_bool()).unwrap_or(false),
                    id,
                    nome,
                });
            }
        }
        out
    }

    fn atualizar_foco(&mut self) {
        unsafe {
            let mut pid = 0u32;
            GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
            if pid != 0 && pid != self.eu { self.foco_pid = pid; }
        }
    }

    /// Audio sessions of the focused app, on the default output. Matched by executable name:
    /// browsers play sound in a child process, not in the window's process.
    fn sessoes_foco(&self) -> Vec<ISimpleAudioVolume> {
        let mut out = Vec::new();
        let Some(alvo) = nome_processo(self.foco_pid) else { return out };
        unsafe {
            let Ok(d) = self.en.GetDefaultAudioEndpoint(eRender, eConsole) else { return out };
            let Ok(m) = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { return out };
            let Ok(e) = m.GetSessionEnumerator() else { return out };
            for i in 0..e.GetCount().unwrap_or(0) {
                let Ok(s) = e.GetSession(i) else { continue };
                let Ok(s2) = s.cast::<IAudioSessionControl2>() else { continue };
                let pid = s2.GetProcessId().unwrap_or(0);
                if pid == 0 || nome_processo(pid).as_deref() != Some(alvo.as_str()) { continue; }
                if let Ok(v) = s.cast::<ISimpleAudioVolume>() { out.push(v); }
            }
        }
        out
    }

    fn foco(&self) -> Option<Foco> {
        let s = self.sessoes_foco();
        let v = s.first()?;
        unsafe {
            Some(Foco {
                nome: self.foco_nome().unwrap_or_default(),
                vol: pct(v.GetMasterVolume().unwrap_or(0.0)),
                mudo: v.GetMute().map(|b| b.as_bool()).unwrap_or(false),
            })
        }
    }

    fn foco_nome(&self) -> Option<String> {
        Some(nome_bonito(&nome_processo(self.foco_pid)?))
    }

    /// All app audio sessions, on all outputs: (executable, volume).
    /// Without system sounds (pid 0), without K86 itself and without sessions that already ended.
    fn todas_sessoes(&self) -> Vec<(String, ISimpleAudioVolume)> {
        let mut out = Vec::new();
        unsafe {
            let Ok(lista) = self.en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) else { return out };
            for i in 0..lista.GetCount().unwrap_or(0) {
                let Ok(d) = lista.Item(i) else { continue };
                let Ok(m) = d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) else { continue };
                let Ok(e) = m.GetSessionEnumerator() else { continue };
                for j in 0..e.GetCount().unwrap_or(0) {
                    let Ok(s) = e.GetSession(j) else { continue };
                    if s.GetState().map(|st| st == AudioSessionStateExpired).unwrap_or(true) { continue; }
                    let Ok(s2) = s.cast::<IAudioSessionControl2>() else { continue };
                    let pid = s2.GetProcessId().unwrap_or(0);
                    if pid == 0 || pid == self.eu { continue; }
                    let (Some(exe), Ok(v)) = (nome_processo(pid), s.cast::<ISimpleAudioVolume>()) else { continue };
                    out.push((exe, v));
                }
            }
        }
        out
    }

    fn apps(&self) -> Vec<AppSom> {
        let mut out: Vec<AppSom> = Vec::new();
        for (exe, v) in self.todas_sessoes() {
            if out.iter().any(|a| a.exe.eq_ignore_ascii_case(&exe)) { continue; }
            unsafe {
                out.push(AppSom {
                    nome: nome_bonito(&exe),
                    vol: pct(v.GetMasterVolume().unwrap_or(0.0)),
                    mudo: v.GetMute().map(|b| b.as_bool()).unwrap_or(false),
                    exe,
                });
            }
        }
        out.sort_by_key(|a| a.nome.to_lowercase());
        out
    }

    pub fn estado(&mut self) -> EstadoAudio {
        self.atualizar_foco();
        EstadoAudio {
            saidas: self.saidas(),
            apps: self.apps(),
            foco: self.foco(),
            foco_nome: self.foco_nome(),
            mic: self.mic().and_then(|m| unsafe { m.GetMute().ok().map(|b| b.as_bool()) }),
        }
    }

    // ---------- knob actions ----------

    fn id_padrao(&self) -> Option<String> {
        unsafe { self.en.GetDefaultAudioEndpoint(eRender, eConsole).ok().and_then(|d| Self::id(&d)) }
    }

    /// Volume of the enabled outputs: all go to the same value, starting from the first.
    /// The default output, if it is one of them, changes with the Windows volume flyout.
    pub fn girar_saidas(&self, ids: &[String], passo: i32) {
        let padrao = self.id_padrao();
        let vs: Vec<(bool, IAudioEndpointVolume)> =
            ids.iter().filter_map(|i| Some((padrao.as_ref() == Some(i), self.saida(i)?))).collect();
        let Some((_, v0)) = vs.first() else { return };
        unsafe {
            let base = pct(v0.GetMasterVolumeLevelScalar().unwrap_or(0.0)) as i32;
            let novo = (base + passo).clamp(0, 100) as f32 / 100.0;
            for (e_padrao, v) in &vs {
                if *e_padrao { volume_com_aviso(v, novo); continue; }
                let _ = v.SetMasterVolumeLevelScalar(novo, std::ptr::null());
                let _ = v.SetMute(false, std::ptr::null());
            }
        }
    }

    pub fn mudo_saidas(&self, ids: &[String]) {
        let padrao = self.id_padrao();
        let vs: Vec<(bool, IAudioEndpointVolume)> =
            ids.iter().filter_map(|i| Some((padrao.as_ref() == Some(i), self.saida(i)?))).collect();
        unsafe {
            let todas = vs.iter().all(|(_, v)| v.GetMute().map(|b| b.as_bool()).unwrap_or(false));
            for (e_padrao, v) in &vs {
                if *e_padrao { mudo_com_aviso(v, !todas); } else { let _ = v.SetMute(!todas, std::ptr::null()); }
            }
        }
    }

    /// Windows volume: the default output (what the volume keys change).
    pub fn girar_padrao(&self, passo: i32) {
        let Some(v) = self.padrao() else { return };
        unsafe {
            let base = pct(v.GetMasterVolumeLevelScalar().unwrap_or(0.0)) as i32;
            volume_com_aviso(&v, (base + passo).clamp(0, 100) as f32 / 100.0);
        }
    }

    pub fn mudo_padrao(&self) {
        let Some(v) = self.padrao() else { return };
        let m = unsafe { v.GetMute().map(|b| b.as_bool()).unwrap_or(false) };
        mudo_com_aviso(&v, !m);
    }

    pub fn girar_foco(&mut self, passo: i32) {
        self.atualizar_foco();
        let s = self.sessoes_foco();
        let Some(v0) = s.first() else { return };
        unsafe {
            let base = pct(v0.GetMasterVolume().unwrap_or(0.0)) as i32;
            let novo = (base + passo).clamp(0, 100) as f32 / 100.0;
            for v in &s {
                let _ = v.SetMasterVolume(novo, std::ptr::null());
                let _ = v.SetMute(false, std::ptr::null());
            }
        }
    }

    pub fn mudo_foco(&mut self) {
        self.atualizar_foco();
        let s = self.sessoes_foco();
        unsafe {
            let todas = s.iter().all(|v| v.GetMute().map(|b| b.as_bool()).unwrap_or(false));
            for v in &s { let _ = v.SetMute(!todas, std::ptr::null()); }
        }
    }

    /// Volume of a chosen app (by executable), on all outputs, even without focus.
    pub fn girar_app(&self, exe: &str, passo: i32) {
        let s: Vec<ISimpleAudioVolume> =
            self.todas_sessoes().into_iter().filter(|(e, _)| e.eq_ignore_ascii_case(exe)).map(|(_, v)| v).collect();
        let Some(v0) = s.first() else { return };
        unsafe {
            let base = pct(v0.GetMasterVolume().unwrap_or(0.0)) as i32;
            let novo = (base + passo).clamp(0, 100) as f32 / 100.0;
            for v in &s {
                let _ = v.SetMasterVolume(novo, std::ptr::null());
                let _ = v.SetMute(false, std::ptr::null());
            }
        }
    }

    /// Switches the Windows default output to the next enabled one (in the order of the output list).
    /// Changes the "console" and "multimedia" roles; the communications role (calls) stays as it is.
    pub fn proxima_saida(&self, ids: &[String]) {
        let ordem: Vec<Saida> = self.saidas().into_iter().filter(|s| ids.contains(&s.id)).collect();
        if ordem.len() < 2 { return; }
        let i = ordem.iter().position(|s| s.padrao).map_or(0, |i| (i + 1) % ordem.len());
        definir_padrao(&ordem[i].id);
    }

    pub fn mudo_mic(&self) {
        let Some(v) = self.mic() else { return };
        unsafe {
            let m = v.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            let _ = v.SetMute(!m, std::ptr::null());
        }
    }
}

/// IPolicyConfig: the interface (undocumented, stable since Windows 7) that the Sound control panel
/// itself uses to change the default output. It is not in the `windows` crate, so the call goes through the vtable:
/// SetDefaultEndpoint is method 13 (3 from IUnknown + 10 before it).
fn definir_padrao(id: &str) {
    const CLSID_POLICY_CONFIG: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
    const IID_POLICY_CONFIG: GUID = GUID::from_u128(0xf8679f50_850a_41cf_9c72_430f290290c8);
    type SetDefault = unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR, i32) -> HRESULT;
    unsafe {
        let Ok(u) = CoCreateInstance::<_, IUnknown>(&CLSID_POLICY_CONFIG, None, CLSCTX_ALL) else { return };
        let mut p = std::ptr::null_mut();
        if u.query(&IID_POLICY_CONFIG, &mut p).is_err() || p.is_null() { return; }
        let vt = *(p as *const *const usize);
        let set: SetDefault = std::mem::transmute(*vt.add(13));
        let w: Vec<u16> = id.encode_utf16().chain(Some(0)).collect();
        for papel in [eConsole, eMultimedia] { let _ = set(p, PCWSTR(w.as_ptr()), papel.0); }
        let release: unsafe extern "system" fn(*mut std::ffi::c_void) -> u32 = std::mem::transmute(*vt.add(2));
        release(p);
    }
}

type Trabalho = Box<dyn FnOnce(&mut Com) + Send>;

pub struct Audio {
    fila: std::sync::Mutex<mpsc::Sender<Trabalho>>,
}

impl Audio {
    pub fn iniciar(emitir: impl Fn(Value) + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel::<Trabalho>();
        thread::Builder::new()
            .name("audio".into())
            .spawn(move || {
                let Ok(mut c) = Com::novo() else { return };
                let mut ultimo = EstadoAudio::default();
                loop {
                    if let Ok(t) = rx.recv_timeout(Duration::from_millis(200)) {
                        t(&mut c);
                        // merges jobs that arrived together (fast turn)
                        while let Ok(t) = rx.try_recv() { t(&mut c); }
                    }
                    let e = c.estado();
                    if e != ultimo {
                        emitir(json!({ "t": "audio", "audio": e }));
                        ultimo = e;
                    }
                }
            })
            .unwrap();
        Self { fila: std::sync::Mutex::new(tx) }
    }

    pub fn fazer(&self, f: impl FnOnce(&mut Com) + Send + 'static) {
        let _ = self.fila.lock().unwrap().send(Box::new(f));
    }

    pub fn pedir<T: Send + 'static>(&self, f: impl FnOnce(&mut Com) -> T + Send + 'static) -> Option<T> {
        let (tx, rx) = mpsc::channel();
        self.fazer(move |c| { let _ = tx.send(f(c)); });
        rx.recv_timeout(Duration::from_secs(5)).ok()
    }
}
