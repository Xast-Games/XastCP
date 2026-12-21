use cardputer_adv_keyboard::{Arrow, KeyInput, Modifier};

use crate::board::Kbd;

pub struct Input {
    keyboard: Kbd,
}

impl Input {
    pub fn new(keyboard: Kbd) -> Input {
        Input { keyboard }
    }
    
    pub fn poll(&mut self) -> impl Iterator<Item = Key> + '_ {
        self.keyboard
            .inputs()
            .ok()
            .into_iter()
            .flatten()
            .filter_map(Key::from_input)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mod {
    Shift,
    Fn,
    Ctrl,
    Opt,
    Alt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Backspace,
    Delete,
    Tab,
    Esc,
    Up,
    Down,
    Left,
    Right,
    Mod(Mod),
}

impl From<Modifier> for Mod {
    fn from(m: Modifier) -> Self {
        match m {
            Modifier::Shift => Mod::Shift,
            Modifier::Fn => Mod::Fn,
            Modifier::Ctrl => Mod::Ctrl,
            Modifier::Opt => Mod::Opt,
            Modifier::Alt => Mod::Alt,
        }
    }
}

impl Key {
    fn from_input(input: KeyInput) -> Option<Self> {
        match input {
            KeyInput::Char(c) => Some(Key::Char(c)),
            KeyInput::Enter => Some(Key::Enter),
            KeyInput::Backspace => Some(Key::Backspace),
            KeyInput::Delete => Some(Key::Delete),
            KeyInput::Tab => Some(Key::Tab),
            KeyInput::Escape => Some(Key::Esc),
            KeyInput::Arrow(Arrow::Up) => Some(Key::Up),
            KeyInput::Arrow(Arrow::Down) => Some(Key::Down),
            KeyInput::Arrow(Arrow::Left) => Some(Key::Left),
            KeyInput::Arrow(Arrow::Right) => Some(Key::Right),
            KeyInput::Modifier(_) => None,
        }
    }
}