//! The keys the screen answers, as the core's own types.
//!
//! The terminal sends crossterm's `KeyEvent` and a browser sends its own; both become one of
//! these before the state machine sees them. The names and variants are crossterm's on purpose:
//! the code was written against them, so the move to a library that a browser also builds cost
//! one import per file and nothing else (RFC-075).

/// A key, without the modifiers held with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KeyCode {
    /// A character, already shifted: `A` and `a` are two codes.
    Char(char),
    Enter,
    Tab,
    BackTab,
    Esc,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Backspace,
    Delete,
}

/// The modifiers held while a key was pressed. A bitset, because a key can carry several.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyModifiers(u8);

impl KeyModifiers {
    pub const NONE: Self = Self(0);
    pub const SHIFT: Self = Self(0b0000_0001);
    pub const CONTROL: Self = Self(0b0000_0010);
    pub const ALT: Self = Self(0b0000_0100);
    pub const SUPER: Self = Self(0b0000_1000);
    pub const HYPER: Self = Self(0b0001_0000);
    pub const META: Self = Self(0b0010_0000);

    /// The modifiers a bit set by number names, for a frontend that has a number.
    pub const fn from_bits(bits: u32) -> Self {
        Self((bits & 0b0011_1111) as u8)
    }

    /// Whether no modifier is held at all.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether every one of `other` is held.
    pub const fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }

    /// Whether any one of `other` is held.
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }
}

impl std::ops::BitOr for KeyModifiers {
    type Output = Self;

    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl std::ops::BitOrAssign for KeyModifiers {
    fn bitor_assign(&mut self, other: Self) {
        self.0 |= other.0;
    }
}

/// A key and the modifiers held with it: what one keystroke is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KeyEvent {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeyEvent {
    pub const fn new(code: KeyCode, modifiers: KeyModifiers) -> Self {
        Self { code, modifiers }
    }
}

impl From<char> for KeyEvent {
    fn from(character: char) -> Self {
        Self::new(KeyCode::Char(character), KeyModifiers::NONE)
    }
}

#[cfg(test)]
mod tests {
    use super::{KeyCode, KeyEvent, KeyModifiers};

    #[test]
    fn a_modifier_set_is_a_bitset() {
        let held = KeyModifiers::SHIFT | KeyModifiers::CONTROL;
        assert!(held.contains(KeyModifiers::SHIFT));
        assert!(held.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT));
        assert!(!held.contains(KeyModifiers::ALT));
        assert!(!held.intersects(KeyModifiers::ALT));
        assert!(KeyModifiers::NONE.contains(KeyModifiers::NONE));
        assert!(!KeyModifiers::NONE.intersects(KeyModifiers::SHIFT));
    }

    #[test]
    fn a_character_is_a_key_with_nothing_held() {
        assert_eq!(
            KeyEvent::from('q'),
            KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)
        );
    }
}
