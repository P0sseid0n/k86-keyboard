
use std::io;
use std::ptr::{null, null_mut};
use windows_sys::core::GUID;
use windows_sys::Win32::Devices::DeviceAndDriverInstallation::*;
use windows_sys::Win32::Devices::HumanInterfaceDevice::*;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{CreateFileW, ReadFile, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};

pub const LER: u32 = 0x8000_0000;
pub const ESCREVER: u32 = 0x4000_0000;

fn largo(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn caminhos() -> Vec<String> {
    let mut out = Vec::new();
    unsafe {
        let mut g: GUID = std::mem::zeroed();
        HidD_GetHidGuid(&mut g);
        let h = SetupDiGetClassDevsW(&g, null(), null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
        if h == INVALID_HANDLE_VALUE as isize || h == 0 {
            return out;
        }
        let mut i = 0;
        loop {
            let mut d: SP_DEVICE_INTERFACE_DATA = std::mem::zeroed();
            d.cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32;
            if SetupDiEnumDeviceInterfaces(h, null(), &g, i, &mut d) == 0 {
                break;
            }
            let mut n = 0u32;
            SetupDiGetDeviceInterfaceDetailW(h, &d, null_mut(), 0, &mut n, null_mut());
            if n > 0 {
                // alinhado a 4: cbSize (u32) + caminho UTF-16
                let mut buf = vec![0u32; (n as usize + 3) / 4 + 1];
                let det = buf.as_mut_ptr() as *mut SP_DEVICE_INTERFACE_DETAIL_DATA_W;
                (*det).cbSize = std::mem::size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32;
                if SetupDiGetDeviceInterfaceDetailW(h, &d, det, n, null_mut(), null_mut()) != 0 {
                    let p = (det as *const u8).add(4) as *const u16;
                    let mut len = 0;
                    while *p.add(len) != 0 {
                        len += 1;
                    }
                    out.push(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)));
                }
            }
            i += 1;
        }
        SetupDiDestroyDeviceInfoList(h);
    }
    out
}

pub fn capacidades(caminho: &str) -> Option<(u16, u16)> {
    unsafe {
        let w = largo(caminho);
        let f = CreateFileW(w.as_ptr(), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut());
        if f == INVALID_HANDLE_VALUE || f.is_null() {
            return None;
        }
        let mut pp: PHIDP_PREPARSED_DATA = 0;
        let mut r = None;
        if HidD_GetPreparsedData(f, &mut pp) != 0 {
            let mut c: HIDP_CAPS = std::mem::zeroed();
            HidP_GetCaps(pp, &mut c);
            HidD_FreePreparsedData(pp);
            r = Some((c.UsagePage, c.FeatureReportByteLength));
        }
        CloseHandle(f);
        r
    }
}

pub struct Dispositivo {
    h: HANDLE,
}

// Cada Dispositivo é usado por uma thread de cada vez.
unsafe impl Send for Dispositivo {}
unsafe impl Sync for Dispositivo {}

impl Dispositivo {
    pub fn abrir(caminho: &str, acesso: u32) -> io::Result<Self> {
        let w = largo(caminho);
        let h = unsafe { CreateFileW(w.as_ptr(), acesso, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut()) };
        if h == INVALID_HANDLE_VALUE || h.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { h })
    }

    pub fn set_feature(&self, m: &[u8; 64]) -> io::Result<()> {
        let mut b = [0u8; 65];
        b[1..].copy_from_slice(m);
        if unsafe { HidD_SetFeature(self.h, b.as_ptr() as _, 65) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    pub fn get_feature(&self) -> io::Result<[u8; 64]> {
        let mut b = [0u8; 65];
        if unsafe { HidD_GetFeature(self.h, b.as_mut_ptr() as _, 65) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut r = [0u8; 64];
        r.copy_from_slice(&b[1..]);
        Ok(r)
    }

    pub fn set_output(&self, b: &[u8]) -> io::Result<()> {
        if unsafe { HidD_SetOutputReport(self.h, b.as_ptr() as _, b.len() as u32) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    pub fn ler(&self, buf: &mut [u8]) -> io::Result<usize> {
        let mut n = 0u32;
        if unsafe { ReadFile(self.h, buf.as_mut_ptr(), buf.len() as u32, &mut n, null_mut()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(n as usize)
    }
}

impl Drop for Dispositivo {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.h);
        }
    }
}
