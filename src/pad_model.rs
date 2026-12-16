//! Riconoscimento del modello di controller e relative immagini.
//!
//! Il modello si ricava, in ordine, da: codici USB del produttore e del
//! prodotto (VID/PID), nome del pad riportato dal sistema, elenco dei
//! dispositivi HID collegati (serve con XInput, che chiama "Xbox" ogni pad).
//!
//! Le immagini sono in `assets/pads/` e vengono incorporate nell'eseguibile.
//! Per rigenerarle o aggiungerne di nuove vedi `tools/pad-images/`.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PadModel {
    Xbox360,
    XboxOne,
    XboxSeries,
    Ps4,
    Ps5,
    SwitchPro,
    JoyCon,
    #[default]
    Generic,
}

/// Immagine PNG incorporata.
pub struct PadImage {
    pub key: &'static str,
    pub png: &'static [u8],
}

macro_rules! pad_png {
    ($name:literal) => {
        PadImage {
            key: $name,
            png: include_bytes!(concat!("../assets/pads/", $name, ".png")),
        }
    };
}

const XBOX_BLACK: PadImage = pad_png!("xbox_one");
const XBOX_WHITE: PadImage = pad_png!("xbox_one_white");
const PS4_BLACK: PadImage = pad_png!("ps4");
const PS4_WHITE: PadImage = pad_png!("ps4_white");
const PS5_WHITE: PadImage = pad_png!("ps5");
const PS5_BLACK: PadImage = pad_png!("ps5_black");
const SWITCH_PRO: PadImage = pad_png!("switch_pro");
const JOYCON: PadImage = pad_png!("joycons");
const GENERIC: PadImage = pad_png!("generic");

impl PadModel {
    pub const ALL: [PadModel; 8] = [
        PadModel::Xbox360,
        PadModel::XboxOne,
        PadModel::XboxSeries,
        PadModel::Ps4,
        PadModel::Ps5,
        PadModel::SwitchPro,
        PadModel::JoyCon,
        PadModel::Generic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PadModel::Xbox360 => "Xbox 360",
            PadModel::XboxOne => "Xbox One",
            PadModel::XboxSeries => "Xbox Series X|S",
            PadModel::Ps4 => "PlayStation 4 (DualShock 4)",
            PadModel::Ps5 => "PlayStation 5 (DualSense)",
            PadModel::SwitchPro => "Nintendo Switch Pro Controller",
            PadModel::JoyCon => "Nintendo Joy-Con",
            PadModel::Generic => "Controller generico",
        }
    }

    /// Usa lo schema di tasti Xbox (A/B/X/Y, LB/RB…) nel disegno interattivo.
    pub fn xbox_layout(self) -> bool {
        matches!(self, PadModel::Xbox360 | PadModel::XboxOne | PadModel::XboxSeries)
    }

    /// Immagine da mostrare; `dark` sceglie la variante più leggibile sul tema scuro.
    pub fn image(self, dark: bool) -> &'static PadImage {
        match (self, dark) {
            // Non c'è un'immagine libera dedicata al 360: si usa quella Xbox.
            (PadModel::Xbox360 | PadModel::XboxOne | PadModel::XboxSeries, true) => &XBOX_WHITE,
            (PadModel::Xbox360 | PadModel::XboxOne | PadModel::XboxSeries, false) => &XBOX_BLACK,
            (PadModel::Ps4, true) => &PS4_WHITE,
            (PadModel::Ps4, false) => &PS4_BLACK,
            (PadModel::Ps5, true) => &PS5_WHITE,
            (PadModel::Ps5, false) => &PS5_BLACK,
            (PadModel::SwitchPro, _) => &SWITCH_PRO,
            (PadModel::JoyCon, _) => &JOYCON,
            (PadModel::Generic, _) => &GENERIC,
        }
    }

    /// Modello dai codici USB. `None` se il produttore non è conosciuto.
    pub fn from_ids(vendor: u16, product: u16) -> Option<PadModel> {
        Some(match vendor {
            // Sony
            0x054C => match product {
                0x0CE6 | 0x0DF2 => PadModel::Ps5, // DualSense, DualSense Edge
                _ => PadModel::Ps4,               // DualShock 4 (05C4, 09CC, 0BA0) e altri
            },
            // Nintendo
            0x057E => match product {
                0x2006 | 0x2007 | 0x200E => PadModel::JoyCon,
                _ => PadModel::SwitchPro, // 2009 = Pro Controller
            },
            // Microsoft
            0x045E => match product {
                0x028E | 0x028F | 0x0291 | 0x02A1 | 0x0719 => PadModel::Xbox360,
                0x0B12 | 0x0B13 | 0x0B20 | 0x0B21 | 0x0B22 => PadModel::XboxSeries,
                _ => PadModel::XboxOne,
            },
            _ => return None,
        })
    }

    /// Modello dal nome del pad. `None` se il nome non dice niente.
    pub fn from_name(name: &str) -> Option<PadModel> {
        let n = name.to_lowercase();
        let has = |s: &str| n.contains(s);
        Some(if has("dualsense") || has("ps5") {
            PadModel::Ps5
        } else if has("dualshock") || has("ps4") || has("playstation") {
            PadModel::Ps4
        } else if has("pro controller") {
            PadModel::SwitchPro
        } else if has("joy-con") || has("joycon") {
            PadModel::JoyCon
        } else if has("xbox 360") || has("x360") {
            PadModel::Xbox360
        } else if has("xbox series") {
            PadModel::XboxSeries
        } else if has("xbox one") {
            PadModel::XboxOne
        } else if has("xbox") || has("xinput") {
            PadModel::XboxOne
        } else {
            return None;
        })
    }

    /// Quanto è "informativo" un dispositivo HID per indovinare il pad dietro
    /// XInput: i pad Sony/Nintendo usati con DS4Windows o Steam Input compaiono
    /// come Xbox 360 virtuali, quindi hanno la precedenza sui pad Microsoft.
    pub fn hint_priority(self) -> u8 {
        match self {
            PadModel::Ps4 | PadModel::Ps5 | PadModel::SwitchPro | PadModel::JoyCon => 0,
            PadModel::XboxSeries | PadModel::XboxOne => 1,
            PadModel::Xbox360 => 2,
            PadModel::Generic => 3,
        }
    }
}

/// Indovina il modello di un pad.
///
/// - `ids`: VID/PID riportati da gilrs (assenti con XInput).
/// - `xinput_index`: posizione del pad tra quelli XInput, per abbinarlo ai
///   dispositivi HID trovati (`hints`, già ordinati per `hint_priority`).
pub fn detect(
    name: &str,
    ids: Option<(u16, u16)>,
    xinput_index: Option<usize>,
    hints: &[PadModel],
) -> PadModel {
    if let Some(m) = ids.and_then(|(v, p)| PadModel::from_ids(v, p)) {
        return m;
    }
    if let Some(i) = xinput_index {
        if let Some(&m) = hints.get(i) {
            return m;
        }
    }
    PadModel::from_name(name).unwrap_or(PadModel::Generic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert_eq!(PadModel::from_ids(0x054C, 0x0CE6), Some(PadModel::Ps5));
        assert_eq!(PadModel::from_ids(0x054C, 0x09CC), Some(PadModel::Ps4));
        assert_eq!(PadModel::from_ids(0x057E, 0x2009), Some(PadModel::SwitchPro));
        assert_eq!(PadModel::from_ids(0x045E, 0x028E), Some(PadModel::Xbox360));
        assert_eq!(PadModel::from_ids(0x045E, 0x0B12), Some(PadModel::XboxSeries));
        assert_eq!(PadModel::from_ids(0x1234, 0x0001), None);
    }

    #[test]
    fn xinput_uses_hints() {
        let hints = [PadModel::Ps5, PadModel::Xbox360];
        assert_eq!(detect("Xbox Controller", None, Some(0), &hints), PadModel::Ps5);
        assert_eq!(detect("Xbox Controller", None, Some(1), &hints), PadModel::Xbox360);
        assert_eq!(detect("Xbox Controller", None, Some(2), &hints), PadModel::XboxOne);
        assert_eq!(detect("Strano pad", None, None, &[]), PadModel::Generic);
    }

    #[test]
    fn images_decode() {
        for m in PadModel::ALL {
            for dark in [false, true] {
                let img = m.image(dark);
                assert!(image::load_from_memory(img.png).is_ok(), "{}", img.key);
            }
        }
    }
}
