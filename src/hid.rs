//! Elenco dei controller HID collegati, con i loro codici USB (VID/PID).
//!
//! XInput non dice che pad è collegato (per lui sono tutti "Xbox"), quindi
//! su Windows si chiede a Raw Input la lista dei dispositivi di gioco.

use crate::pad_model::PadModel;

/// Modelli riconosciuti tra i dispositivi collegati, ordinati per
/// `PadModel::hint_priority` (Sony/Nintendo prima, poi Microsoft).
pub fn connected_models() -> Vec<PadModel> {
    let mut v: Vec<PadModel> = imp::game_devices()
        .into_iter()
        .filter_map(|(vid, pid)| PadModel::from_ids(vid, pid))
        .collect();
    v.sort_by_key(|m| m.hint_priority());
    v
}

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct RawInputDeviceList {
        h_device: isize,
        dw_type: u32,
    }

    /// RID_DEVICE_INFO: l'unione più grande (tastiera) è di 6 u32.
    #[repr(C)]
    struct RidDeviceInfo {
        cb_size: u32,
        dw_type: u32,
        data: [u32; 6],
    }

    const RIM_TYPEHID: u32 = 2;
    const RIDI_DEVICEINFO: u32 = 0x2000_000B;
    const USAGE_PAGE_GENERIC: u16 = 0x01;
    const USAGE_JOYSTICK: u16 = 0x04;
    const USAGE_GAMEPAD: u16 = 0x05;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetRawInputDeviceList(list: *mut RawInputDeviceList, num: *mut u32, size: u32) -> u32;
        fn GetRawInputDeviceInfoW(dev: isize, cmd: u32, data: *mut c_void, size: *mut u32) -> u32;
    }

    pub fn game_devices() -> Vec<(u16, u16)> {
        let item = std::mem::size_of::<RawInputDeviceList>() as u32;
        let mut count = 0u32;
        // SAFETY: con lista nulla la funzione scrive solo il numero di dispositivi.
        if unsafe { GetRawInputDeviceList(std::ptr::null_mut(), &mut count, item) } == u32::MAX {
            return Vec::new();
        }
        let mut list = vec![RawInputDeviceList { h_device: 0, dw_type: 0 }; count as usize];
        // SAFETY: il buffer ha spazio per `count` elementi.
        let n = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &mut count, item) };
        if n == u32::MAX {
            return Vec::new();
        }
        list.truncate(n as usize);

        let mut out = Vec::new();
        for dev in list.iter().filter(|d| d.dw_type == RIM_TYPEHID) {
            let mut info = RidDeviceInfo {
                cb_size: std::mem::size_of::<RidDeviceInfo>() as u32,
                dw_type: 0,
                data: [0; 6],
            };
            let mut size = info.cb_size;
            // SAFETY: `info` è un RID_DEVICE_INFO valido di `size` byte.
            let r = unsafe {
                GetRawInputDeviceInfoW(
                    dev.h_device,
                    RIDI_DEVICEINFO,
                    &mut info as *mut _ as *mut c_void,
                    &mut size,
                )
            };
            if r == u32::MAX || r == 0 || info.dw_type != RIM_TYPEHID {
                continue;
            }
            // RID_DEVICE_INFO_HID: VendorId, ProductId, VersionNumber, UsagePage|Usage.
            let vid = info.data[0] as u16;
            let pid = info.data[1] as u16;
            let usage_page = (info.data[3] & 0xFFFF) as u16;
            let usage = (info.data[3] >> 16) as u16;
            if usage_page == USAGE_PAGE_GENERIC && (usage == USAGE_JOYSTICK || usage == USAGE_GAMEPAD)
            {
                out.push((vid, pid));
            }
        }
        out
    }
}

#[cfg(not(windows))]
mod imp {
    /// Fuori da Windows gilrs fornisce già VID/PID per ogni pad.
    pub fn game_devices() -> Vec<(u16, u16)> {
        Vec::new()
    }
}
