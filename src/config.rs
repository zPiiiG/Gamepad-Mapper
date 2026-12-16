//! Configurazione persistente: mappature, tema, comportamento alla chiusura.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::LazyLock;

/// Ingressi del gamepad che possono essere associati a un'azione del PC.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum PadInput {
    A,
    B,
    X,
    Y,
    LB,
    RB,
    LT,
    RT,
    Back,
    Start,
    Guide,
    LS,
    RS,
    DUp,
    DDown,
    DLeft,
    DRight,
    LUp,
    LDown,
    LLeft,
    LRight,
    RUp,
    RDown,
    RLeft,
    RRight,
}

impl PadInput {
    pub const COUNT: usize = 25;

    pub const FACE: [PadInput; 4] = [PadInput::A, PadInput::B, PadInput::X, PadInput::Y];
    pub const SHOULDERS: [PadInput; 4] = [PadInput::LB, PadInput::RB, PadInput::LT, PadInput::RT];
    pub const MENU: [PadInput; 5] = [
        PadInput::Back,
        PadInput::Start,
        PadInput::Guide,
        PadInput::LS,
        PadInput::RS,
    ];
    pub const DPAD: [PadInput; 4] = [
        PadInput::DUp,
        PadInput::DDown,
        PadInput::DLeft,
        PadInput::DRight,
    ];
    pub const LEFT_STICK: [PadInput; 4] = [
        PadInput::LUp,
        PadInput::LDown,
        PadInput::LLeft,
        PadInput::LRight,
    ];
    pub const RIGHT_STICK: [PadInput; 4] = [
        PadInput::RUp,
        PadInput::RDown,
        PadInput::RLeft,
        PadInput::RRight,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            PadInput::A => "A",
            PadInput::B => "B",
            PadInput::X => "X",
            PadInput::Y => "Y",
            PadInput::LB => "LB (dorsale sinistro)",
            PadInput::RB => "RB (dorsale destro)",
            PadInput::LT => "LT (grilletto sinistro)",
            PadInput::RT => "RT (grilletto destro)",
            PadInput::Back => "Back / Select",
            PadInput::Start => "Start / Menu",
            PadInput::Guide => "Guide / Home",
            PadInput::LS => "LS (pressione stick sx)",
            PadInput::RS => "RS (pressione stick dx)",
            PadInput::DUp => "D-Pad su",
            PadInput::DDown => "D-Pad giù",
            PadInput::DLeft => "D-Pad sinistra",
            PadInput::DRight => "D-Pad destra",
            PadInput::LUp => "Stick sx su",
            PadInput::LDown => "Stick sx giù",
            PadInput::LLeft => "Stick sx sinistra",
            PadInput::LRight => "Stick sx destra",
            PadInput::RUp => "Stick dx su",
            PadInput::RDown => "Stick dx giù",
            PadInput::RLeft => "Stick dx sinistra",
            PadInput::RRight => "Stick dx destra",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            PadInput::LT => "LT",
            PadInput::RT => "RT",
            PadInput::LB => "LB",
            PadInput::RB => "RB",
            PadInput::Back => "Back",
            PadInput::Start => "Start",
            PadInput::Guide => "Guide",
            PadInput::LS => "LS",
            PadInput::RS => "RS",
            other => other.label(),
        }
    }
}

/// Azione eseguita sul PC quando l'ingresso del pad è attivo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Action {
    #[default]
    None,
    /// Tasto della tastiera, come codice "virtual key" di Windows.
    Key(u16),
    MouseLeft,
    MouseRight,
    MouseMiddle,
    WheelUp,
    WheelDown,
}

impl Action {
    pub fn label(&self) -> String {
        match self {
            Action::None => "— nessuna —".to_owned(),
            Action::Key(vk) => format!("⌨ {}", key_name(*vk)),
            Action::MouseLeft => "🖱 Tasto sinistro".to_owned(),
            Action::MouseRight => "🖱 Tasto destro".to_owned(),
            Action::MouseMiddle => "🖱 Tasto centrale".to_owned(),
            Action::WheelUp => "🖱 Rotella su".to_owned(),
            Action::WheelDown => "🖱 Rotella giù".to_owned(),
        }
    }

    pub const MOUSE: [Action; 5] = [
        Action::MouseLeft,
        Action::MouseRight,
        Action::MouseMiddle,
        Action::WheelUp,
        Action::WheelDown,
    ];
}

/// Comportamento di uno stick analogico.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StickMode {
    /// Nessuna azione.
    Off,
    /// Le quattro direzioni premono i tasti assegnati.
    Keys,
    /// Lo stick muove il cursore del mouse.
    Mouse,
    /// L'asse verticale scorre la rotella del mouse.
    Scroll,
}

impl StickMode {
    pub const ALL: [StickMode; 4] = [
        StickMode::Off,
        StickMode::Keys,
        StickMode::Mouse,
        StickMode::Scroll,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StickMode::Off => "Disattivato",
            StickMode::Keys => "Tasti (4 direzioni)",
            StickMode::Mouse => "Movimento mouse",
            StickMode::Scroll => "Rotella mouse",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeChoice {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CloseAction {
    Ask,
    Tray,
    Exit,
}

impl CloseAction {
    pub const ALL: [CloseAction; 3] = [CloseAction::Ask, CloseAction::Tray, CloseAction::Exit];

    pub fn label(self) -> &'static str {
        match self {
            CloseAction::Ask => "Chiedi ogni volta",
            CloseAction::Tray => "Riduci nella tray",
            CloseAction::Exit => "Chiudi il programma",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub theme: ThemeChoice,
    pub close_action: CloseAction,
    pub mapping_enabled: bool,
    /// Percentuale (0..1) oltre la quale un grilletto conta come premuto.
    pub trigger_threshold: f32,
    /// Zona morta degli stick (0..1).
    pub stick_deadzone: f32,
    /// Velocità del cursore a stick tutto inclinato, in pixel al secondo.
    pub mouse_speed: f32,
    /// Scatti di rotella al secondo a stick tutto inclinato.
    pub scroll_speed: f32,
    pub left_stick: StickMode,
    pub right_stick: StickMode,
    pub mappings: BTreeMap<PadInput, Action>,
    /// Immagine del controller scelta a mano (None = riconoscimento automatico).
    pub pad_image: Option<crate::pad_model::PadModel>,
}

impl Default for Config {
    fn default() -> Self {
        use PadInput as P;
        let k = |c: char| Action::Key(c as u16);
        let mappings = BTreeMap::from([
            (P::A, Action::Key(VK_SPACE)),
            (P::B, Action::Key(VK_LCONTROL)),
            (P::X, k('R')),
            (P::Y, k('E')),
            (P::LB, k('Q')),
            (P::RB, k('F')),
            (P::LT, Action::MouseRight),
            (P::RT, Action::MouseLeft),
            (P::Back, Action::Key(VK_TAB)),
            (P::Start, Action::Key(VK_ESCAPE)),
            (P::Guide, Action::None),
            (P::LS, Action::Key(VK_LSHIFT)),
            (P::RS, k('V')),
            (P::DUp, k('1')),
            (P::DRight, k('2')),
            (P::DDown, k('3')),
            (P::DLeft, k('4')),
            (P::LUp, k('W')),
            (P::LDown, k('S')),
            (P::LLeft, k('A')),
            (P::LRight, k('D')),
            (P::RUp, Action::Key(VK_UP)),
            (P::RDown, Action::Key(VK_DOWN)),
            (P::RLeft, Action::Key(VK_LEFT)),
            (P::RRight, Action::Key(VK_RIGHT)),
        ]);
        Self {
            theme: ThemeChoice::Dark,
            close_action: CloseAction::Ask,
            mapping_enabled: true,
            trigger_threshold: 0.5,
            stick_deadzone: 0.3,
            mouse_speed: 900.0,
            scroll_speed: 12.0,
            left_stick: StickMode::Mouse,
            right_stick: StickMode::Keys,
            mappings,
            pad_image: None,
        }
    }
}

impl Config {
    pub fn action(&self, input: PadInput) -> Action {
        self.mappings.get(&input).copied().unwrap_or_default()
    }
}

pub fn config_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("GamepadMapper").join("config.json")
}

pub fn load() -> Config {
    std::fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(cfg: &Config) {
    let path = config_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = std::fs::write(path, json);
    }
}

// ---------------------------------------------------------------------------
// Tasti della tastiera (codici Virtual-Key di Windows)

pub const VK_BACK: u16 = 0x08;
pub const VK_TAB: u16 = 0x09;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_CAPITAL: u16 = 0x14;
pub const VK_ESCAPE: u16 = 0x1B;
pub const VK_SPACE: u16 = 0x20;
pub const VK_PRIOR: u16 = 0x21;
pub const VK_NEXT: u16 = 0x22;
pub const VK_END: u16 = 0x23;
pub const VK_HOME: u16 = 0x24;
pub const VK_LEFT: u16 = 0x25;
pub const VK_UP: u16 = 0x26;
pub const VK_RIGHT: u16 = 0x27;
pub const VK_DOWN: u16 = 0x28;
pub const VK_INSERT: u16 = 0x2D;
pub const VK_DELETE: u16 = 0x2E;
pub const VK_LSHIFT: u16 = 0xA0;
pub const VK_RSHIFT: u16 = 0xA1;
pub const VK_LCONTROL: u16 = 0xA2;
pub const VK_RCONTROL: u16 = 0xA3;
pub const VK_LMENU: u16 = 0xA4;
pub const VK_RMENU: u16 = 0xA5;
pub const VK_OEM_PLUS: u16 = 0xBB;
pub const VK_OEM_COMMA: u16 = 0xBC;
pub const VK_OEM_MINUS: u16 = 0xBD;
pub const VK_OEM_PERIOD: u16 = 0xBE;

/// Elenco di tutti i tasti selezionabili: (codice, nome).
pub static KEYS: LazyLock<Vec<(u16, String)>> = LazyLock::new(|| {
    let mut v: Vec<(u16, String)> = Vec::new();
    for c in 'A'..='Z' {
        v.push((c as u16, c.to_string()));
    }
    for c in '0'..='9' {
        v.push((c as u16, c.to_string()));
    }
    for (vk, name) in [
        (VK_SPACE, "Spazio"),
        (VK_RETURN, "Invio"),
        (VK_ESCAPE, "Esc"),
        (VK_TAB, "Tab"),
        (VK_BACK, "Backspace"),
        (VK_CAPITAL, "Bloc Maiusc"),
        (VK_LSHIFT, "Shift sinistro"),
        (VK_RSHIFT, "Shift destro"),
        (VK_LCONTROL, "Ctrl sinistro"),
        (VK_RCONTROL, "Ctrl destro"),
        (VK_LMENU, "Alt"),
        (VK_RMENU, "Alt Gr"),
        (VK_UP, "Freccia su"),
        (VK_DOWN, "Freccia giù"),
        (VK_LEFT, "Freccia sinistra"),
        (VK_RIGHT, "Freccia destra"),
        (VK_INSERT, "Ins"),
        (VK_DELETE, "Canc"),
        (VK_HOME, "Home"),
        (VK_END, "Fine"),
        (VK_PRIOR, "Pag su"),
        (VK_NEXT, "Pag giù"),
        (VK_OEM_MINUS, "-"),
        (VK_OEM_PLUS, "+"),
        (VK_OEM_COMMA, ","),
        (VK_OEM_PERIOD, "."),
    ] {
        v.push((vk, name.to_owned()));
    }
    for i in 1..=12u16 {
        v.push((0x6F + i, format!("F{i}")));
    }
    for i in 0..=9u16 {
        v.push((0x60 + i, format!("Tastierino {i}")));
    }
    v
});

pub fn key_name(vk: u16) -> String {
    KEYS.iter()
        .find(|(code, _)| *code == vk)
        .map(|(_, n)| n.clone())
        .unwrap_or_else(|| format!("VK 0x{vk:02X}"))
}

/// Converte un tasto premuto nella finestra egui nel codice Virtual-Key.
pub fn vk_from_egui(key: egui::Key) -> Option<u16> {
    use egui::Key as K;
    let vk = match key {
        K::Space => VK_SPACE,
        K::Enter => VK_RETURN,
        K::Escape => VK_ESCAPE,
        K::Tab => VK_TAB,
        K::Backspace => VK_BACK,
        K::ArrowUp => VK_UP,
        K::ArrowDown => VK_DOWN,
        K::ArrowLeft => VK_LEFT,
        K::ArrowRight => VK_RIGHT,
        K::Insert => VK_INSERT,
        K::Delete => VK_DELETE,
        K::Home => VK_HOME,
        K::End => VK_END,
        K::PageUp => VK_PRIOR,
        K::PageDown => VK_NEXT,
        K::Minus => VK_OEM_MINUS,
        K::Plus | K::Equals => VK_OEM_PLUS,
        K::Comma => VK_OEM_COMMA,
        K::Period => VK_OEM_PERIOD,
        other => {
            let name = other.name();
            let mut chars = name.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) if c.is_ascii_alphanumeric() => c.to_ascii_uppercase() as u16,
                _ => {
                    let n: u16 = name.strip_prefix('F')?.parse().ok()?;
                    if (1..=12).contains(&n) {
                        0x6F + n
                    } else {
                        return None;
                    }
                }
            }
        }
    };
    Some(vk)
}
