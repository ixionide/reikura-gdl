use reikura_util::image::PIXEL_STRIDE;

use crate::{Image, vm::VmContext};

const MAX_HOTSPOTS: usize = 0x40;

pub struct ButtonState {
    button: Button,
    down: bool,
}

pub enum Button {
    Left,
    Right,
}

pub struct InputManager {
    focused_hotspot: Option<u8>,
    // TODO: refactor
    button: Option<ButtonState>,
    entry_hotspot: Option<u8>,
    keymaps: [Option<Keymap>; MAX_HOTSPOTS],
    hotspots: [Option<Hotspot>; MAX_HOTSPOTS],
    hitmask: Option<Hitmask>,
    cursor_pos: Option<(i32, i32)>,
}

impl InputManager {
    pub fn new() -> Self {
        Self {
            focused_hotspot: None,
            button: None,
            entry_hotspot: None,
            keymaps: [const { None }; MAX_HOTSPOTS],
            hotspots: [const { None }; MAX_HOTSPOTS],
            hitmask: None,
            cursor_pos: None,
        }
    }

    pub(crate) fn reset_cursor_pos(&mut self) {
        self.cursor_pos = None;
    }

    pub(crate) fn reset_focused_hotspot(&mut self) {
        self.focused_hotspot = None;
    }

    pub(crate) fn set_cursor_position(&mut self, x: i32, y: i32) {
        self.cursor_pos = Some((x, y));
    }

    pub(crate) fn set_button_state(&mut self, button: Button, down: bool) {
        self.button = Some(ButtonState { button, down });
    }

    pub fn get_active_hotspot(&mut self, vm_ctx: &VmContext, check_count: u8) -> i32 {
        const CURSOR_OUTSIDE: i32 = -2;
        const HOTSPOT_NONE: i32 = -1;

        if let Some(focused_id) = self.focused_hotspot {
            return focused_id as i32;
        }

        let Some((x, y)) = self.cursor_pos else {
            return CURSOR_OUTSIDE;
        };

        let hovered_id = self.hitmask.as_ref().and_then(|hm| hm.get(x, y));

        for hotspot in self.hotspots.iter().take(check_count as usize) {
            let Some(hotspot) = hotspot else {
                continue;
            };

            if hotspot.is_hovered(x, y) || hovered_id == Some(hotspot.id) {
                if hotspot.is_enabled(vm_ctx) {
                    self.focused_hotspot = Some(hotspot.id);
                    return hotspot.id as i32;
                }
                break;
            }
        }

        HOTSPOT_NONE
    }

    pub fn get_action(&self) -> i32 {
        const ACTION_CANCEL: i32 = -1;
        const ACTION_NONE: i32 = 0;
        const ACTION_ADVANCE: i32 = 2;

        if let Some(state) = &self.button
            && state.down
        {
            // is this correct what about the other? enter key?
            return match state.button {
                Button::Left => ACTION_ADVANCE,
                Button::Right => ACTION_CANCEL,
            };
        };

        ACTION_NONE
    }

    pub fn set_entry_hotspot(&mut self, hotspot_id: u8) {
        self.entry_hotspot = Some(hotspot_id % MAX_HOTSPOTS as u8);
    }

    pub fn insert_hotspot(
        &mut self,
        mut id: u8,
        rect: [i32; 4],
        state_storage: StateStorage,
        state_index: u16,
        unknown: [u8; 3],
    ) {
        id %= MAX_HOTSPOTS as u8;
        self.hotspots[id as usize] = Some(Hotspot {
            id,
            rect,
            state_storage,
            state_index: state_index as usize,
            _unknown: unknown,
        })
    }

    pub fn insert_keymap(&mut self, mut id: u8, neighbors_hotspot: [u8; 4], unknown: [u8; 4]) {
        id %= MAX_HOTSPOTS as u8;
        self.keymaps[id as usize] = Some(Keymap {
            id,
            neighbors_hotspot,
            _unknown: unknown,
        })
    }

    pub fn insert_hitmask(&mut self, x: i32, y: i32, image: Image) {
        self.hitmask = Some(Hitmask {
            _x: x,
            _y: y,
            image,
        });
    }

    pub fn remove_hitmask(&mut self) {
        self.hitmask = None;
    }
}

struct Hotspot {
    id: u8,
    rect: [i32; 4],
    state_storage: StateStorage,
    state_index: usize,
    _unknown: [u8; 3],
}

#[repr(u8)]
pub enum StateStorage {
    Flag,
    Register,
}

impl Hotspot {
    pub fn is_enabled(&self, ctx: &VmContext) -> bool {
        match self.state_storage {
            StateStorage::Flag => ctx.flags.get(self.state_index),
            StateStorage::Register => ctx.registers.get(self.state_index) != 0,
        }
    }

    pub fn is_hovered(&self, x: i32, y: i32) -> bool {
        let [left, top, right, bottom] = self.rect;
        x >= left && x <= right && y >= top && y <= bottom
    }
}

#[allow(unused)]
struct Keymap {
    id: u8,
    neighbors_hotspot: [u8; 4],
    _unknown: [u8; 4], // TODO: figure out this
}

#[allow(unused)]
impl Keymap {
    pub fn up(&self) -> u8 {
        self.neighbors_hotspot[0]
    }

    pub fn down(&self) -> u8 {
        self.neighbors_hotspot[1]
    }

    pub fn left(&self) -> u8 {
        self.neighbors_hotspot[2]
    }

    pub fn right(&self) -> u8 {
        self.neighbors_hotspot[3]
    }
}

struct Hitmask {
    _x: i32,
    _y: i32,
    image: Image,
}

impl Hitmask {
    pub fn get(&self, x: i32, y: i32) -> Option<u8> {
        let x: u32 = x.try_into().ok()?;
        let y: u32 = y.try_into().ok()?;

        if self.image.width < x || self.image.height < y {
            return None;
        }

        let index = (x + y * self.image.width) as usize;

        self.image
            .data
            .as_chunks::<PIXEL_STRIDE>()
            .0
            .get(index)
            .map(|it| it[0])
            .filter(|&id| id < MAX_HOTSPOTS as u8)
    }
}
