//! Invio di tasti e azioni del mouse al sistema operativo.
//!
//! Su Windows si usa `SendInput` con gli scancode, così i tasti vengono
//! riconosciuti anche dai giochi che leggono la tastiera a basso livello.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseBtn {
    Left,
    Right,
    Middle,
}

pub struct Injector;

impl Injector {
    pub fn new() -> Self {
        Injector
    }
}

#[cfg(windows)]
mod imp {
    use super::{Injector, MouseBtn};

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct KeybdInput {
        w_vk: u16,
        w_scan: u16,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct MouseInput {
        dx: i32,
        dy: i32,
        mouse_data: u32,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    union InputUnion {
        mi: MouseInput,
        ki: KeybdInput,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Input {
        kind: u32,
        u: InputUnion,
    }

    const INPUT_MOUSE: u32 = 0;
    const INPUT_KEYBOARD: u32 = 1;

    const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;
    const KEYEVENTF_KEYUP: u32 = 0x0002;
    const KEYEVENTF_SCANCODE: u32 = 0x0008;

    const MOUSEEVENTF_MOVE: u32 = 0x0001;
    const MOUSEEVENTF_LEFTDOWN: u32 = 0x0002;
    const MOUSEEVENTF_LEFTUP: u32 = 0x0004;
    const MOUSEEVENTF_RIGHTDOWN: u32 = 0x0008;
    const MOUSEEVENTF_RIGHTUP: u32 = 0x0010;
    const MOUSEEVENTF_MIDDLEDOWN: u32 = 0x0020;
    const MOUSEEVENTF_MIDDLEUP: u32 = 0x0040;
    const MOUSEEVENTF_WHEEL: u32 = 0x0800;

    const MAPVK_VK_TO_VSC_EX: u32 = 4;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SendInput(c_inputs: u32, p_inputs: *const Input, cb_size: i32) -> u32;
        fn MapVirtualKeyW(u_code: u32, u_map_type: u32) -> u32;
    }

    fn send(input: Input) {
        // SAFETY: passiamo un puntatore valido a una singola struttura INPUT
        // con la dimensione corretta, come richiesto dall'API.
        unsafe {
            SendInput(1, &input, std::mem::size_of::<Input>() as i32);
        }
    }

    fn mouse(dx: i32, dy: i32, data: u32, flags: u32) {
        send(Input {
            kind: INPUT_MOUSE,
            u: InputUnion {
                mi: MouseInput {
                    dx,
                    dy,
                    mouse_data: data,
                    dw_flags: flags,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        });
    }

    fn is_extended(vk: u16) -> bool {
        matches!(
            vk,
            0x21..=0x28 // Pag su/giù, Fine, Home, frecce
                | 0x2D | 0x2E // Ins, Canc
                | 0x5B | 0x5C // Win
                | 0x6F // tastierino /
                | 0x90 // Bloc Num
                | 0xA3 | 0xA5 // Ctrl destro, Alt Gr
        )
    }

    impl Injector {
        pub fn key(&mut self, vk: u16, down: bool) {
            // SAFETY: funzione Win32 senza puntatori.
            let sc = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC_EX) };
            let mut flags = KEYEVENTF_SCANCODE;
            if is_extended(vk) || (sc & 0xFF00) == 0xE000 {
                flags |= KEYEVENTF_EXTENDEDKEY;
            }
            if !down {
                flags |= KEYEVENTF_KEYUP;
            }
            // Se non esiste uno scancode, si ripiega sul solo virtual key.
            let (w_vk, w_scan) = if sc & 0xFF == 0 {
                flags &= !KEYEVENTF_SCANCODE;
                (vk, 0)
            } else {
                (0, (sc & 0xFF) as u16)
            };
            send(Input {
                kind: INPUT_KEYBOARD,
                u: InputUnion {
                    ki: KeybdInput {
                        w_vk,
                        w_scan,
                        dw_flags: flags,
                        time: 0,
                        dw_extra_info: 0,
                    },
                },
            });
        }

        pub fn button(&mut self, btn: MouseBtn, down: bool) {
            let flags = match (btn, down) {
                (MouseBtn::Left, true) => MOUSEEVENTF_LEFTDOWN,
                (MouseBtn::Left, false) => MOUSEEVENTF_LEFTUP,
                (MouseBtn::Right, true) => MOUSEEVENTF_RIGHTDOWN,
                (MouseBtn::Right, false) => MOUSEEVENTF_RIGHTUP,
                (MouseBtn::Middle, true) => MOUSEEVENTF_MIDDLEDOWN,
                (MouseBtn::Middle, false) => MOUSEEVENTF_MIDDLEUP,
            };
            mouse(0, 0, 0, flags);
        }

        /// `notches` positivo = rotella verso l'alto.
        pub fn wheel(&mut self, notches: i32) {
            mouse(0, 0, (notches * 120) as u32, MOUSEEVENTF_WHEEL);
        }

        pub fn move_rel(&mut self, dx: i32, dy: i32) {
            mouse(dx, dy, 0, MOUSEEVENTF_MOVE);
        }
    }

    // La struttura deve avere la stessa dimensione di INPUT in Win32.
    #[cfg(target_pointer_width = "64")]
    const _: () = assert!(std::mem::size_of::<Input>() == 40);
    #[cfg(target_pointer_width = "32")]
    const _: () = assert!(std::mem::size_of::<Input>() == 28);
}

#[cfg(not(windows))]
mod imp {
    //! Sugli altri sistemi l'invio di input non è implementato: il programma
    //! mostra comunque gli ingressi del pad.
    use super::{Injector, MouseBtn};

    impl Injector {
        pub fn key(&mut self, _vk: u16, _down: bool) {}
        pub fn button(&mut self, _btn: MouseBtn, _down: bool) {}
        pub fn wheel(&mut self, _notches: i32) {}
        pub fn move_rel(&mut self, _dx: i32, _dy: i32) {}
    }
}
