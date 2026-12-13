//! Player controls.
//!
//! Every input source (smartphone, keyboard, bot) is turned into the same
//! [`Controls`] value: "which buttons is this player holding right now".
//! The game then applies all players' controls in one place
//! (`interaction::update_playing`), so phones and keyboard can never fight
//! over the same character.

use macroquad::input::{is_key_down, is_key_pressed, KeyCode};

use crate::protocol::Button;

pub const MAX_PLAYERS: usize = 4;

/// What one player is holding down during the current frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Controls {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub jump: bool,
    pub interact: bool,
}

impl Controls {
    /// Combines two input sources: a button counts as held if either holds it.
    pub fn merge(self, other: Controls) -> Controls {
        Controls {
            left: self.left || other.left,
            right: self.right || other.right,
            up: self.up || other.up,
            down: self.down || other.down,
            jump: self.jump || other.jump,
            interact: self.interact || other.interact,
        }
    }

    /// -1 for left, +1 for right, 0 for none or both.
    pub fn horizontal(&self) -> f32 {
        (self.right as i32 - self.left as i32) as f32
    }

    /// -1 for up, +1 for down, 0 for none or both.
    pub fn vertical(&self) -> f32 {
        (self.down as i32 - self.up as i32) as f32
    }
}

/// The buttons each smartphone is holding, rebuilt from the relay's
/// press/release edges.
#[derive(Debug, Default)]
pub struct PhoneButtons {
    held: [[bool; Button::ALL.len()]; MAX_PLAYERS],
}

impl PhoneButtons {
    pub fn set(&mut self, player: usize, button: Button, down: bool) {
        if let (Some(slot), Some(b)) = (self.held.get_mut(player), button_index(button)) {
            slot[b] = down;
        }
    }

    /// Releases every button of a player, e.g. when their phone disconnects.
    pub fn release_all(&mut self, player: usize) {
        if let Some(slot) = self.held.get_mut(player) {
            *slot = [false; Button::ALL.len()];
        }
    }

    fn is_held(&self, player: usize, button: Button) -> bool {
        match (self.held.get(player), button_index(button)) {
            (Some(slot), Some(b)) => slot[b],
            _ => false,
        }
    }

    /// Phone layout: D-pad moves and climbs, A jumps, B or X interacts.
    pub fn controls(&self, player: usize) -> Controls {
        Controls {
            left: self.is_held(player, Button::Left),
            right: self.is_held(player, Button::Right),
            up: self.is_held(player, Button::Up),
            down: self.is_held(player, Button::Down),
            jump: self.is_held(player, Button::A),
            interact: self.is_held(player, Button::B) || self.is_held(player, Button::X),
        }
    }
}

fn button_index(button: Button) -> Option<usize> {
    Button::ALL.iter().position(|b| *b == button)
}

/// Quiz answer selected by a phone button at a checkpoint (A, B, X, Y = 1–4).
pub fn quiz_answer_for_button(button: Button) -> Option<usize> {
    match button {
        Button::A => Some(0),
        Button::B => Some(1),
        Button::X => Some(2),
        Button::Y => Some(3),
        _ => None,
    }
}

/// Local keyboard controls (PC fallback) for player 1 and player 2.
///
/// P1: A/D or arrows move, W/Up jumps or climbs, S/Down climbs down,
///     Space jumps, E interacts.
/// P2: J/L move, I jumps or climbs, K climbs down, O interacts.
pub fn keyboard_controls(player: usize) -> Controls {
    match player {
        0 => Controls {
            left: is_key_down(KeyCode::A) || is_key_down(KeyCode::Left),
            right: is_key_down(KeyCode::D) || is_key_down(KeyCode::Right),
            up: is_key_down(KeyCode::W) || is_key_down(KeyCode::Up),
            down: is_key_down(KeyCode::S) || is_key_down(KeyCode::Down),
            jump: is_key_down(KeyCode::Space)
                || is_key_down(KeyCode::W)
                || is_key_down(KeyCode::Up),
            interact: is_key_down(KeyCode::E),
        },
        1 => Controls {
            left: is_key_down(KeyCode::J),
            right: is_key_down(KeyCode::L),
            up: is_key_down(KeyCode::I),
            down: is_key_down(KeyCode::K),
            jump: is_key_down(KeyCode::I),
            interact: is_key_down(KeyCode::O),
        },
        _ => Controls::default(),
    }
}

/// True when any player-2 key is pressed; used to let P2 join on the keyboard.
pub fn keyboard_player2_pressed() -> bool {
    [KeyCode::J, KeyCode::L, KeyCode::I, KeyCode::K, KeyCode::O]
        .into_iter()
        .any(is_key_pressed)
}

/// Quiz answer selected by player 1 on the keyboard (1–4 or A/B/X/Y).
pub fn keyboard_quiz_answer() -> Option<usize> {
    if is_key_pressed(KeyCode::Key1) || is_key_pressed(KeyCode::A) {
        Some(0)
    } else if is_key_pressed(KeyCode::Key2) || is_key_pressed(KeyCode::B) {
        Some(1)
    } else if is_key_pressed(KeyCode::Key3) || is_key_pressed(KeyCode::X) {
        Some(2)
    } else if is_key_pressed(KeyCode::Key4) || is_key_pressed(KeyCode::Y) {
        Some(3)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phone_movement_is_not_cancelled_by_idle_keyboard() {
        let mut phone = PhoneButtons::default();
        phone.set(0, Button::Right, true);

        let combined = phone.controls(0).merge(Controls::default());

        assert!(combined.right);
        assert_eq!(combined.horizontal(), 1.0);
    }

    #[test]
    fn phone_buttons_map_to_controls() {
        let mut phone = PhoneButtons::default();
        phone.set(1, Button::A, true);
        phone.set(1, Button::X, true);
        phone.set(1, Button::Up, true);

        let c = phone.controls(1);

        assert!(c.jump);
        assert!(c.interact);
        assert!(c.up);
        assert_eq!(phone.controls(0), Controls::default());
    }

    #[test]
    fn released_phone_button_is_no_longer_held() {
        let mut phone = PhoneButtons::default();
        phone.set(0, Button::Left, true);
        phone.set(0, Button::Left, false);

        assert!(!phone.controls(0).left);
    }

    #[test]
    fn disconnect_releases_all_phone_buttons() {
        let mut phone = PhoneButtons::default();
        phone.set(2, Button::B, true);
        phone.set(2, Button::Right, true);

        phone.release_all(2);

        assert_eq!(phone.controls(2), Controls::default());
    }

    #[test]
    fn quiz_buttons_select_answers() {
        assert_eq!(quiz_answer_for_button(Button::A), Some(0));
        assert_eq!(quiz_answer_for_button(Button::B), Some(1));
        assert_eq!(quiz_answer_for_button(Button::X), Some(2));
        assert_eq!(quiz_answer_for_button(Button::Y), Some(3));
        assert_eq!(quiz_answer_for_button(Button::Left), None);
    }
}
