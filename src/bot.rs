//! Helper bots for disconnected players.
//!
//! A bot does not change the game state directly. It only decides which
//! buttons to "hold" ([`Controls`]), exactly like a phone or keyboard, so it
//! goes through the same rules as a human player.

use macroquad::math::Rect;

use crate::constants::{PLAYER_HEIGHT, PLAYER_WIDTH};
use crate::input::Controls;
use crate::level::Level;
use crate::player::Player;

/// Counts down the reconnect grace period of disconnected players and hands
/// their character to a bot when it runs out. Players that never connected
/// have no timer and never get a bot.
pub fn update_disconnect_timers(players: &mut [Player], dt: f32) {
    for p in players.iter_mut() {
        if p.connected || p.is_bot {
            continue;
        }
        if let Some(timer) = p.disconnect_timer.as_mut() {
            *timer -= dt;
            if *timer <= 0.0 {
                p.is_bot = true;
                p.disconnect_timer = None;
            }
        }
    }
}

/// Decides what bot player `i` does this frame.
pub fn bot_controls(players: &[Player], level: &Level, current_section: usize, i: usize) -> Controls {
    let p = &players[i];
    let mut c = Controls::default();
    let center_x = p.x + PLAYER_WIDTH / 2.0;
    let mut target_x: Option<f32> = None;

    // 1. Help a teammate with this section's two-player lever.
    let mech_idx = current_section
        .saturating_sub(1)
        .min(level.mechanisms.len().saturating_sub(1));
    if let Some(mech) = level.mechanisms.get(mech_idx).filter(|m| !m.is_open) {
        if p.holding_switch == Some(mech.id) {
            c.interact = true; // keep holding until the gate opens
            return c;
        }
        let free_switch = if mech.player_a.is_some_and(|a| a != i) && mech.player_b.is_none() {
            Some((mech.switch_b.0, mech.switch_b_bounds()))
        } else if mech.player_b.is_some_and(|b| b != i) && mech.player_a.is_none() {
            Some((mech.switch_a.0, mech.switch_a_bounds()))
        } else {
            None
        };
        if let Some((switch_x, zone)) = free_switch {
            if p.bounds().overlaps(&zone) {
                c.interact = true;
                return c;
            }
            target_x = Some(switch_x);
        }
    }

    // 2. Climb a lowered rope the bot is standing at.
    if p.is_climbing {
        c.up = true;
        return c;
    }
    if target_x.is_none() {
        let at_rope = level.ropes.iter().any(|r| {
            r.is_lowered
                && (center_x - r.x).abs() < 35.0
                && p.y > r.y - PLAYER_HEIGHT + 1.0
                && p.y < r.y + r.length
        });
        if at_rope {
            c.up = true;
            return c;
        }
    }

    // 3. Carry an object of this section that it is holding or standing at.
    if target_x.is_none() {
        if let Some(obj) = p
            .carrying_object
            .and_then(|id| level.carry_objects.iter().find(|o| o.id == id))
        {
            c.interact = true;
            target_x = Some(obj.target_x + obj.width / 2.0);
        } else if level.carry_objects.iter().any(|o| {
            o.section == current_section && o.has_free_grip() && p.bounds().overlaps(&o.bounds())
        }) {
            c.interact = true;
        }
    }

    // 4. Walk towards the target, and jump if a wall is in the way.
    if let Some(tx) = target_x {
        let diff = tx - center_x;
        if diff.abs() > 12.0 {
            let dir = diff.signum();
            c.left = dir < 0.0;
            c.right = dir > 0.0;
            let ahead = Rect::new(p.x + dir * 6.0, p.y + 6.0, PLAYER_WIDTH, PLAYER_HEIGHT - 12.0);
            if p.on_ground && level.platforms.iter().any(|plat| ahead.overlaps(plat)) {
                c.jump = true;
            }
        }
    }

    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mechanisms::{RopeAnchor, SharedMechanism};

    fn level_with_gate() -> Level {
        Level {
            platforms: vec![Rect::new(0.0, 500.0, 1000.0, 30.0)],
            hazards: vec![],
            ropes: vec![RopeAnchor::new(0, 300.0, 200.0, 300.0)],
            mechanisms: vec![SharedMechanism::new(
                0,
                (100.0, 495.0),
                (800.0, 495.0),
                Rect::new(900.0, 400.0, 40.0, 100.0),
                250.0,
            )],
            carry_objects: vec![],
        }
    }

    fn disconnected_player() -> Player {
        let mut p = Player::new(1, "p2", 500.0, 454.0);
        p.disconnect_timer = Some(5.0);
        p
    }

    #[test]
    fn bot_does_not_take_over_before_grace_period() {
        let mut players = vec![disconnected_player()];

        for _ in 0..4 {
            update_disconnect_timers(&mut players, 1.0);
        }

        assert!(!players[0].is_bot);
    }

    #[test]
    fn bot_takes_over_after_grace_period() {
        let mut players = vec![disconnected_player()];

        for _ in 0..5 {
            update_disconnect_timers(&mut players, 1.0);
        }

        assert!(players[0].is_bot);
        assert_eq!(players[0].disconnect_timer, None);
    }

    #[test]
    fn never_connected_player_does_not_become_bot() {
        let mut players = vec![Player::new(2, "p3", 0.0, 0.0)];

        update_disconnect_timers(&mut players, 60.0);

        assert!(!players[0].is_bot);
    }

    #[test]
    fn bot_goes_to_free_lever_when_human_holds_other() {
        let mut level = level_with_gate();
        level.mechanisms[0].player_a = Some(0);
        let mut players = vec![Player::new(0, "p1", 85.0, 454.0), disconnected_player()];
        players[1].is_bot = true;

        let c = bot_controls(&players, &level, 1, 1);

        assert!(c.right, "lever B is to the right of the bot");
        assert!(!c.interact);
    }

    #[test]
    fn bot_holds_lever_when_standing_on_it() {
        let mut level = level_with_gate();
        level.mechanisms[0].player_a = Some(0);
        let mut players = vec![Player::new(0, "p1", 85.0, 454.0), disconnected_player()];
        players[1].is_bot = true;
        players[1].x = 785.0;

        let c = bot_controls(&players, &level, 1, 1);

        assert!(c.interact);
    }

    #[test]
    fn bot_climbs_lowered_rope_it_stands_at() {
        let mut level = level_with_gate();
        level.ropes[0].is_lowered = true;
        let mut players = vec![disconnected_player()];
        players[0].is_bot = true;
        players[0].x = 285.0;

        let c = bot_controls(&players, &level, 1, 0);

        assert!(c.up);
    }
}
