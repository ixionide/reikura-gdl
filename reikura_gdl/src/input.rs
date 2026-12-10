use std::{
    ops::{Deref, DerefMut},
    time::Duration,
};

use reikura_util::image::PIXEL_STRIDE;

use crate::{Image, vm::VmContext};

const MAX_HOTSPOTS: usize = 0x40;
const ARROW_INITIAL_DELAY: Duration = Duration::from_millis(250);
const ARROW_REPEAT_INTERVAL: Duration = Duration::from_millis(60);
const RELEASE_BUFFER_WINDOW: Duration = Duration::from_millis(40);

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Button {
    Left = 0,
    Right = 1,
}

impl Button {
    const COUNT: usize = 2;
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Key {
    Up = 0,
    Down = 1,
    Left = 2,
    Right = 3,
    Enter = 4,
    Escape = 5,
    Ctrl = 6,
    Shift = 7,
}

impl Key {
    const COUNT: usize = 8;
    const ARROW: [Key; 4] = [Key::Up, Key::Down, Key::Left, Key::Right];
    pub fn is_arrow_key(&self) -> bool {
        Self::ARROW.contains(self)
    }
}

#[derive(Default)]
pub struct InputState {
    pub button_down: [bool; Button::COUNT],
    pub button_just_released: [Option<Duration>; Button::COUNT],
    pub key_down: [bool; Key::COUNT],
    pub key_just_released: [Option<Duration>; Key::COUNT],
    pub held_arrow: Option<(Key, Duration)>,
}

impl InputState {
    #[allow(dead_code)]
    pub(crate) fn is_button_down(&self, button: Button) -> bool {
        self.button_down[button as usize]
    }

    pub(crate) fn is_button_just_released(&mut self, button: Button) -> bool {
        let btn = &mut self.button_just_released[button as usize];
        let just_released = btn.is_some_and(|it| it < RELEASE_BUFFER_WINDOW);
        if just_released {
            btn.take();
        }
        just_released
    }

    #[allow(dead_code)]
    pub(crate) fn is_key_down(&self, key: Key) -> bool {
        self.key_down[key as usize]
    }

    pub(crate) fn is_key_just_released(&mut self, key: Key) -> bool {
        let key = &mut self.key_just_released[key as usize];
        let just_released = key.is_some_and(|it| it < RELEASE_BUFFER_WINDOW);
        if just_released {
            key.take();
        }
        just_released
    }
}

pub struct InputManager {
    focused_hotspot: Option<u8>,
    entry_hotspot: Option<u8>,
    keymaps: [Option<Keymap>; MAX_HOTSPOTS],
    hotspots: [Option<Hotspot>; MAX_HOTSPOTS],
    hitmask: Option<Hitmask>,
    cursor_pos: Option<(i32, i32)>,
    state: InputState,
}

impl Deref for InputManager {
    type Target = InputState;
    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl DerefMut for InputManager {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

impl InputManager {
    pub fn new() -> Self {
        Self {
            focused_hotspot: None,
            entry_hotspot: None,
            keymaps: [const { None }; MAX_HOTSPOTS],
            hotspots: [const { None }; MAX_HOTSPOTS],
            hitmask: None,
            cursor_pos: None,
            state: InputState::default(),
        }
    }

    pub(crate) fn update(&mut self, vm_ctx: &VmContext, dt: Duration) {
        for key in &mut self.state.key_just_released {
            if let Some(dur) = key {
                *dur += dt;
                if *dur >= RELEASE_BUFFER_WINDOW {
                    *key = None;
                }
            }
        }

        for btn in &mut self.state.button_just_released {
            if let Some(dur) = btn {
                *dur += dt;
                if *dur >= RELEASE_BUFFER_WINDOW {
                    *btn = None;
                }
            }
        }

        let Some((arrow_key, dur)) = &mut self.state.held_arrow else {
            return;
        };

        if *dur == Duration::ZERO {
            *dur = dt;
        } else {
            *dur += dt;
            if *dur >= ARROW_INITIAL_DELAY {
                *dur -= ARROW_REPEAT_INTERVAL;
            } else {
                return;
            }
        }

        let Some(mut current) = self.focused_hotspot else {
            self.focused_hotspot = self.entry_hotspot;
            return;
        };

        // avoid endless loop
        for _ in 0..MAX_HOTSPOTS {
            let Some(keymap) = &self.keymaps[current as usize] else {
                break;
            };
            let next = match arrow_key {
                Key::Up => keymap.up(),
                Key::Down => keymap.down(),
                Key::Left => keymap.left(),
                Key::Right => keymap.right(),
                _ => unreachable!(),
            };
            let Some(hotspot) = &self.hotspots[next as usize] else {
                break;
            };
            if hotspot.is_enabled(vm_ctx) {
                self.focused_hotspot = Some(hotspot.id);
                break;
            } else {
                current = hotspot.id;
                continue;
            }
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
        let btn = button as usize;

        let was_down = self.state.button_down[btn];
        self.state.button_down[btn] = down;

        if !down && was_down {
            self.state.button_just_released[btn] = Some(Duration::ZERO);
        }
    }

    pub(crate) fn set_key_state(&mut self, key: Key, down: bool) {
        let k = key as usize;
        let was_down = self.state.key_down[k];
        self.state.key_down[k] = down;

        if !down && was_down {
            self.state.key_just_released[k] = Some(Duration::ZERO);
        }

        if key.is_arrow_key() {
            if down && !was_down {
                self.state.held_arrow = Some((key, Duration::ZERO));
            }

            if !down
                && let Some((held_key, _)) = self.state.held_arrow
                && held_key == key
            {
                self.state.held_arrow = None;
            }
        }
    }

    pub(crate) fn reset_input_state(&mut self) {
        self.state = InputState::default();
    }

    pub fn get_active_hotspot(&mut self, vm_ctx: &VmContext, check_count: u8) -> i32 {
        const CURSOR_OUTSIDE: i32 = -2;
        const HOTSPOT_NONE: i32 = -1;

        if let Some(focused_id) = self.focused_hotspot
            && focused_id < check_count
        {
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

    pub fn get_action(&mut self) -> i32 {
        const ACTION_CANCEL: i32 = -1;
        const ACTION_NONE: i32 = 0;
        const ACTION_ADVANCE: i32 = 2;

        // is this correct what about the order ant other key?
        #[allow(clippy::if_same_then_else)]
        if self.is_button_just_released(Button::Left) {
            ACTION_ADVANCE
        } else if self.is_key_just_released(Key::Enter) {
            ACTION_ADVANCE // is this really the same
        } else if self.is_button_just_released(Button::Right) {
            ACTION_CANCEL
        } else {
            ACTION_NONE
        }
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

    pub fn insert_keymap(&mut self, id: u8, neighbors_hotspot: [u8; 4], unknown: [u8; 4]) {
        self.keymaps[id as usize % MAX_HOTSPOTS] = Some(Keymap {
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
