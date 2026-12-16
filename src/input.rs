//! Thread che legge il gamepad e applica le mappature.
//! Gira separato dall'interfaccia, così funziona anche con la finestra nascosta nella tray.

use crate::config::{Action, Config, PadInput, StickMode};
use crate::inject::{Injector, MouseBtn};
use crate::pad_model::{self, PadModel};
use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PadInfo {
    pub id: usize,
    pub name: String,
    /// Modello riconosciuto (serve per mostrare l'immagine giusta).
    pub model: PadModel,
}

/// Stato in tempo reale mostrato dall'interfaccia.
#[derive(Clone, Debug, PartialEq)]
pub struct LiveState {
    pub pads: Vec<PadInfo>,
    pub active: Option<usize>,
    /// Livello di ogni ingresso (0..1). Per i grilletti è la pressione analogica.
    pub values: [f32; PadInput::COUNT],
    /// Ingresso considerato "attivo" (oltre soglia).
    pub active_inputs: [bool; PadInput::COUNT],
    pub left_stick: (f32, f32),
    pub right_stick: (f32, f32),
    pub last_input: Option<PadInput>,
    pub error: Option<String>,
}

impl Default for LiveState {
    fn default() -> Self {
        Self {
            pads: Vec::new(),
            active: None,
            values: [0.0; PadInput::COUNT],
            active_inputs: [false; PadInput::COUNT],
            left_stick: (0.0, 0.0),
            right_stick: (0.0, 0.0),
            last_input: None,
            error: None,
        }
    }
}

pub struct Shared {
    pub config: Mutex<Config>,
    pub live: Mutex<LiveState>,
    /// Gamepad scelto dall'utente (None = il primo collegato).
    pub selected_pad: Mutex<Option<usize>>,
    /// Sospende l'invio di tasti (es. mentre si sta assegnando un tasto).
    pub suspend: AtomicBool,
    pub quit: AtomicBool,
}

impl Shared {
    pub fn new(config: Config) -> Arc<Self> {
        Arc::new(Self {
            config: Mutex::new(config),
            live: Mutex::new(LiveState::default()),
            selected_pad: Mutex::new(None),
            suspend: AtomicBool::new(false),
            quit: AtomicBool::new(false),
        })
    }
}

pub fn spawn(shared: Arc<Shared>, ctx: egui::Context) -> std::thread::JoinHandle<()> {
    std::thread::Builder::new()
        .name("gamepad".into())
        .spawn(move || run(shared, ctx))
        .expect("impossibile avviare il thread del gamepad")
}

fn run(shared: Arc<Shared>, ctx: egui::Context) {
    let mut gilrs = match Gilrs::new() {
        Ok(g) => g,
        Err(gilrs::Error::NotImplemented(g)) => g,
        Err(e) => {
            shared.live.lock().unwrap().error =
                Some(format!("Errore inizializzazione gamepad: {e}"));
            ctx.request_repaint();
            return;
        }
    };

    let mut engine = Engine::default();
    let mut injector = Injector::new();
    let mut last_tick = Instant::now();
    let mut last_input: Option<PadInput> = None;
    // Dispositivi HID collegati: si aggiornano ogni tanto, la lista cambia di rado.
    let mut hid_models: Vec<PadModel> = Vec::new();
    let mut last_hid_scan: Option<Instant> = None;
    let mut last_pad_count = usize::MAX;

    while !shared.quit.load(Ordering::Relaxed) {
        let now = Instant::now();
        let dt = (now - last_tick).as_secs_f32().min(0.05);
        last_tick = now;

        let selected = *shared.selected_pad.lock().unwrap();
        let active_id = pick_active(&gilrs, selected);

        // Svuota la coda eventi: aggiorna lo stato interno di gilrs.
        while let Some(ev) = gilrs.next_event() {
            if Some(ev.id) != active_id {
                continue;
            }
            match ev.event {
                EventType::ButtonPressed(b, _) => {
                    if let Some(p) = button_to_input(b) {
                        last_input = Some(p);
                    }
                }
                EventType::ButtonChanged(b, v, _) if v > 0.3 => {
                    if let Some(p) = button_to_input(b) {
                        last_input = Some(p);
                    }
                }
                _ => {}
            }
        }
        // Un pad può essersi collegato/scollegato durante la lettura eventi.
        let active_id = pick_active(&gilrs, selected);

        let pad_count = gilrs.gamepads().count();
        if pad_count != last_pad_count
            || last_hid_scan.is_none_or(|t| now.duration_since(t) > Duration::from_secs(3))
        {
            hid_models = crate::hid::connected_models();
            last_hid_scan = Some(now);
            last_pad_count = pad_count;
        }

        let cfg = shared.config.lock().unwrap().clone();
        let mut xinput_seen = 0;
        let mut live = LiveState {
            pads: gilrs
                .gamepads()
                .map(|(id, g)| {
                    let ids = g.vendor_id().zip(g.product_id());
                    let xinput_index = ids.is_none().then(|| {
                        xinput_seen += 1;
                        xinput_seen - 1
                    });
                    PadInfo {
                        id: usize::from(id),
                        name: g.name().to_owned(),
                        model: pad_model::detect(g.name(), ids, xinput_index, &hid_models),
                    }
                })
                .collect(),
            active: active_id.map(usize::from),
            last_input,
            ..Default::default()
        };

        if let Some(id) = active_id {
            read_pad(&gilrs, id, &cfg, &mut live);
        }

        let enabled = cfg.mapping_enabled && !shared.suspend.load(Ordering::Relaxed);
        engine.update(&live, &cfg, enabled, dt, &mut injector);

        {
            let mut shared_live = shared.live.lock().unwrap();
            live.error = shared_live.error.take();
            if *shared_live != live {
                *shared_live = live;
                ctx.request_repaint();
            }
        }

        std::thread::sleep(Duration::from_millis(4));
    }

    engine.release_all(&mut injector);
}

fn pick_active(gilrs: &Gilrs, selected: Option<usize>) -> Option<GamepadId> {
    let mut first = None;
    for (id, _) in gilrs.gamepads() {
        if Some(usize::from(id)) == selected {
            return Some(id);
        }
        first.get_or_insert(id);
    }
    first
}

fn button_to_input(b: Button) -> Option<PadInput> {
    Some(match b {
        Button::South => PadInput::A,
        Button::East => PadInput::B,
        Button::West => PadInput::X,
        Button::North => PadInput::Y,
        Button::LeftTrigger => PadInput::LB,
        Button::RightTrigger => PadInput::RB,
        Button::LeftTrigger2 => PadInput::LT,
        Button::RightTrigger2 => PadInput::RT,
        Button::Select => PadInput::Back,
        Button::Start => PadInput::Start,
        Button::Mode => PadInput::Guide,
        Button::LeftThumb => PadInput::LS,
        Button::RightThumb => PadInput::RS,
        Button::DPadUp => PadInput::DUp,
        Button::DPadDown => PadInput::DDown,
        Button::DPadLeft => PadInput::DLeft,
        Button::DPadRight => PadInput::DRight,
        _ => return None,
    })
}

const DIGITAL: [(Button, PadInput); 15] = [
    (Button::South, PadInput::A),
    (Button::East, PadInput::B),
    (Button::West, PadInput::X),
    (Button::North, PadInput::Y),
    (Button::LeftTrigger, PadInput::LB),
    (Button::RightTrigger, PadInput::RB),
    (Button::Select, PadInput::Back),
    (Button::Start, PadInput::Start),
    (Button::Mode, PadInput::Guide),
    (Button::LeftThumb, PadInput::LS),
    (Button::RightThumb, PadInput::RS),
    (Button::DPadUp, PadInput::DUp),
    (Button::DPadDown, PadInput::DDown),
    (Button::DPadLeft, PadInput::DLeft),
    (Button::DPadRight, PadInput::DRight),
];

fn read_pad(gilrs: &Gilrs, id: GamepadId, cfg: &Config, live: &mut LiveState) {
    let pad = gilrs.gamepad(id);

    for (btn, input) in DIGITAL {
        let on = pad.is_pressed(btn);
        live.values[input.index()] = if on { 1.0 } else { 0.0 };
        live.active_inputs[input.index()] = on;
    }

    // Alcuni pad riportano la croce direzionale come assi.
    let dx = pad.value(Axis::DPadX);
    let dy = pad.value(Axis::DPadY);
    for (input, on) in [
        (PadInput::DRight, dx > 0.5),
        (PadInput::DLeft, dx < -0.5),
        (PadInput::DUp, dy > 0.5),
        (PadInput::DDown, dy < -0.5),
    ] {
        if on {
            live.values[input.index()] = 1.0;
            live.active_inputs[input.index()] = true;
        }
    }

    // Grilletti analogici.
    let threshold = cfg.trigger_threshold.clamp(0.02, 1.0);
    for (btn, input) in [
        (Button::LeftTrigger2, PadInput::LT),
        (Button::RightTrigger2, PadInput::RT),
    ] {
        let mut v = pad.button_data(btn).map(|d| d.value()).unwrap_or(0.0);
        if v == 0.0 && pad.is_pressed(btn) {
            v = 1.0; // grilletto solo digitale
        }
        let v = v.clamp(0.0, 1.0);
        live.values[input.index()] = v;
        live.active_inputs[input.index()] = v >= threshold;
    }

    // Stick.
    let dz = cfg.stick_deadzone.clamp(0.0, 0.9);
    let l = apply_deadzone(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY), dz);
    let r = apply_deadzone(
        pad.value(Axis::RightStickX),
        pad.value(Axis::RightStickY),
        dz,
    );
    live.left_stick = (pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY));
    live.right_stick = (pad.value(Axis::RightStickX), pad.value(Axis::RightStickY));

    for (stick, inputs) in [(l, PadInput::LEFT_STICK), (r, PadInput::RIGHT_STICK)] {
        let (x, y) = stick;
        // Ordine: su, giù, sinistra, destra.
        let dirs = [y.max(0.0), (-y).max(0.0), (-x).max(0.0), x.max(0.0)];
        for (input, v) in inputs.into_iter().zip(dirs) {
            live.values[input.index()] = v;
            live.active_inputs[input.index()] = v > 0.35;
        }
    }
}

/// Zona morta radiale: restituisce il vettore riscalato in 0..1.
fn apply_deadzone(x: f32, y: f32, dz: f32) -> (f32, f32) {
    let mag = (x * x + y * y).sqrt();
    if mag <= dz || mag == 0.0 {
        return (0.0, 0.0);
    }
    let scaled = ((mag - dz) / (1.0 - dz)).min(1.0);
    (x / mag * scaled, y / mag * scaled)
}

// ---------------------------------------------------------------------------

#[derive(Default)]
struct Engine {
    held: HashSet<Action>,
    prev_active: [bool; PadInput::COUNT],
    mouse_acc: (f32, f32),
    scroll_acc: f32,
}

impl Engine {
    fn update(
        &mut self,
        live: &LiveState,
        cfg: &Config,
        enabled: bool,
        dt: f32,
        inj: &mut Injector,
    ) {
        let mut desired: HashSet<Action> = HashSet::new();

        if enabled {
            for input in all_inputs() {
                let i = input.index();
                let stick_mode = if PadInput::LEFT_STICK.contains(&input) {
                    Some(cfg.left_stick)
                } else if PadInput::RIGHT_STICK.contains(&input) {
                    Some(cfg.right_stick)
                } else {
                    None
                };
                if stick_mode.is_some_and(|m| m != StickMode::Keys) {
                    continue;
                }
                let on = live.active_inputs[i];
                match cfg.action(input) {
                    Action::None => {}
                    Action::WheelUp => {
                        if on && !self.prev_active[i] {
                            inj.wheel(1);
                        }
                    }
                    Action::WheelDown => {
                        if on && !self.prev_active[i] {
                            inj.wheel(-1);
                        }
                    }
                    a => {
                        if on {
                            desired.insert(a);
                        }
                    }
                }
            }

            // Stick in modalità mouse / rotella.
            for (mode, inputs) in [
                (cfg.left_stick, PadInput::LEFT_STICK),
                (cfg.right_stick, PadInput::RIGHT_STICK),
            ] {
                let v = |p: PadInput| live.values[p.index()];
                let x = v(inputs[3]) - v(inputs[2]);
                let y = v(inputs[0]) - v(inputs[1]);
                match mode {
                    StickMode::Mouse => {
                        let mag = (x * x + y * y).sqrt();
                        // Curva quadratica: più precisione con piccole inclinazioni.
                        let speed = cfg.mouse_speed * mag;
                        self.mouse_acc.0 += x * speed * dt;
                        self.mouse_acc.1 -= y * speed * dt;
                    }
                    StickMode::Scroll => {
                        self.scroll_acc += y * cfg.scroll_speed * dt;
                    }
                    _ => {}
                }
            }
            let (mx, my) = (self.mouse_acc.0.trunc(), self.mouse_acc.1.trunc());
            if mx != 0.0 || my != 0.0 {
                inj.move_rel(mx as i32, my as i32);
                self.mouse_acc.0 -= mx;
                self.mouse_acc.1 -= my;
            }
            let notches = self.scroll_acc.trunc();
            if notches != 0.0 {
                inj.wheel(notches as i32);
                self.scroll_acc -= notches;
            }
        } else {
            self.mouse_acc = (0.0, 0.0);
            self.scroll_acc = 0.0;
        }

        for a in self.held.difference(&desired) {
            press(inj, *a, false);
        }
        for a in desired.difference(&self.held) {
            press(inj, *a, true);
        }
        self.held = desired;
        self.prev_active = live.active_inputs;
    }

    fn release_all(&mut self, inj: &mut Injector) {
        for a in self.held.drain() {
            press(inj, a, false);
        }
    }
}

fn all_inputs() -> impl Iterator<Item = PadInput> {
    PadInput::FACE
        .into_iter()
        .chain(PadInput::SHOULDERS)
        .chain(PadInput::MENU)
        .chain(PadInput::DPAD)
        .chain(PadInput::LEFT_STICK)
        .chain(PadInput::RIGHT_STICK)
}

fn press(inj: &mut Injector, action: Action, down: bool) {
    match action {
        Action::Key(vk) => inj.key(vk, down),
        Action::MouseLeft => inj.button(MouseBtn::Left, down),
        Action::MouseRight => inj.button(MouseBtn::Right, down),
        Action::MouseMiddle => inj.button(MouseBtn::Middle, down),
        Action::None | Action::WheelUp | Action::WheelDown => {}
    }
}
