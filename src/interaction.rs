//! Cooperative gameplay: applies every player's [`Controls`] to the shared
//! game state (ropes, two-player levers and carried objects) once per frame.
//!
//! The game host is the only place where game state changes. Phones only
//! send button presses, and every interaction is checked here (is the player
//! close enough, is the lever free, does the object have a free grip) before
//! it takes effect.

use macroquad::math::Rect;

use crate::constants::{
    CARRY_GRIP_RANGE, HEAVY_CARRY_SPEED_FACTOR, HEAVY_OBJECT_LIFT_SPEED, HEAVY_OBJECT_SPEED,
    PLAYER_HEIGHT, PLAYER_WIDTH, WORLD_BOTTOM_Y,
};
use crate::input::Controls;
use crate::level::Level;
use crate::mechanisms::CarryObject;
use crate::player::Player;

/// A player takes part in the game while connected or replaced by a bot.
pub fn is_active(p: &Player) -> bool {
    p.connected || p.is_bot
}

/// Everything players and objects collide with: the platforms plus every
/// gate that is still closed. An open gate is a free passage.
pub fn solid_rects(level: &Level) -> Vec<Rect> {
    let mut solids = level.platforms.clone();
    solids.extend(
        level
            .mechanisms
            .iter()
            .filter(|m| !m.is_open)
            .map(|m| m.door_rect),
    );
    solids
}

/// Advances one frame of gameplay.
///
/// `controls[i]` is what player `i` holds this frame, `prev[i]` what they
/// held last frame; comparing the two gives button presses and releases.
pub fn update_playing(
    players: &mut [Player],
    level: &mut Level,
    controls: &[Controls],
    prev: &[Controls],
    dt: f32,
) {
    for i in 0..players.len() {
        if !is_active(&players[i]) {
            continue;
        }
        let c = controls.get(i).copied().unwrap_or_default();
        let pc = prev.get(i).copied().unwrap_or_default();
        apply_controls(i, c, pc, players, level);
    }

    let walls = solid_rects(level);
    push_objects_with_players(players, level, &walls, dt);
    for p in players.iter_mut().filter(|p| is_active(p)) {
        let solids = player_solids(&walls, level, p);
        p.update_physics(dt, &solids, &level.ropes);
        let pb = p.bounds();
        if level.hazards.iter().any(|h| pb.overlaps(h)) {
            p.respawn_to_safe();
        }
    }

    update_levers(players, level, dt);
    update_carry_objects(players, level, &walls, dt);
    separate_objects(players, level, &walls);
}

/// True when two rectangles really overlap (touching edges do not count).
fn strict_overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}

/// What one player collides with: walls, closed gates and every object that
/// is resting (not lifted). An object the player is already inside, e.g. one
/// just dropped on them, is ignored until they step out of it.
fn player_solids(walls: &[Rect], level: &Level, p: &Player) -> Vec<Rect> {
    let pb = p.bounds();
    let mut solids = walls.to_vec();
    solids.extend(
        level
            .carry_objects
            .iter()
            .filter(|o| !o.is_lifted())
            .map(|o| o.bounds())
            .filter(|r| !strict_overlap(r, &pb)),
    );
    solids
}

/// Players walking into a light object push it along. Heavy objects, and
/// objects stuck against a wall, are not moved here; the player's own
/// collision then stops them at the object.
fn push_objects_with_players(players: &[Player], level: &mut Level, walls: &[Rect], dt: f32) {
    for p in players.iter().filter(|p| is_active(p) && !p.is_climbing && p.vx != 0.0) {
        let dx = p.vx * dt;
        // Body without feet and head, like the player's own wall check.
        let body = |x: f32| Rect::new(x, p.y + 6.0, PLAYER_WIDTH, PLAYER_HEIGHT - 12.0);
        let (now, next) = (body(p.x), body(p.x + dx));
        for j in 0..level.carry_objects.len() {
            let ob = level.carry_objects[j].bounds();
            if !level.carry_objects[j].can_be_pushed()
                || strict_overlap(&now, &ob)
                || !strict_overlap(&next, &ob)
            {
                continue;
            }
            let need = if dx > 0.0 { next.x + next.w - ob.x } else { next.x - (ob.x + ob.w) };
            push_object(&mut level.carry_objects, j, need, walls, 0);
        }
    }
}

/// Pushes object `i` sideways by up to `dx`. It stops at walls and at heavy
/// or placed objects, and pushes other light objects in its way along
/// (a short chain at most). Returns how far it actually moved.
fn push_object(objects: &mut [CarryObject], i: usize, dx: f32, walls: &[Rect], depth: usize) -> f32 {
    if dx == 0.0 {
        return 0.0;
    }
    let o = objects[i].bounds();
    // Slightly shorter than the object, so the floor below is not a wall.
    let body = |x: f32| Rect::new(x, o.y + 2.0, o.w, o.h - 4.0);
    let mut allowed = dx;

    for w in walls {
        if strict_overlap(&body(o.x + allowed), w) {
            allowed = if dx > 0.0 {
                (w.x - (o.x + o.w)).max(0.0).min(allowed)
            } else {
                (w.x + w.w - o.x).min(0.0).max(allowed)
            };
        }
    }

    for j in 0..objects.len() {
        if j == i || objects[j].is_lifted() {
            continue;
        }
        let b = objects[j].bounds();
        if !strict_overlap(&body(o.x + allowed), &b) {
            continue;
        }
        let gap = if dx > 0.0 { (b.x - (o.x + o.w)).max(0.0) } else { (b.x + b.w - o.x).min(0.0) };
        let moved = if objects[j].can_be_pushed() && depth < 4 {
            push_object(objects, j, allowed - gap, walls, depth + 1)
        } else {
            0.0
        };
        allowed = gap + moved;
    }

    objects[i].x += allowed;
    allowed
}

/// Makes sure no two objects overlap. A carried object pushes resting light
/// objects out of its way; if something heavy, placed or stuck blocks it, the
/// carried object (and its carriers) are pushed back instead.
pub fn separate_objects(players: &mut [Player], level: &mut Level, walls: &[Rect]) {
    let n = level.carry_objects.len();
    for i in 0..n {
        for j in 0..n {
            let (a, b) = (&level.carry_objects[i], &level.carry_objects[j]);
            if i == j || b.is_lifted() || (a.is_placed && b.is_placed) {
                continue;
            }
            let (ar, br) = (a.bounds(), b.bounds());
            if !strict_overlap(&ar, &br) {
                continue;
            }
            let dir = if br.x + br.w / 2.0 >= ar.x + ar.w / 2.0 { 1.0 } else { -1.0 };
            let need = if dir > 0.0 { ar.x + ar.w - br.x } else { ar.x - (br.x + br.w) };
            let (a_lifted, a_pushable, b_pushable) = (a.is_lifted(), a.can_be_pushed(), b.can_be_pushed());

            let moved = if b_pushable {
                push_object(&mut level.carry_objects, j, need, walls, 0)
            } else {
                0.0
            };
            let remaining = need - moved;
            if remaining.abs() < 0.01 {
                continue;
            }
            if a_lifted {
                level.carry_objects[i].x -= remaining;
                for &pi in &level.carry_objects[i].carried_by {
                    if let Some(p) = players.get_mut(pi) {
                        p.x -= remaining;
                    }
                }
            } else if a_pushable {
                push_object(&mut level.carry_objects, i, -remaining, walls, 0);
            }
        }
    }
}

/// Turns one player's controls into movement, climbing, jumping and interaction.
pub fn apply_controls(
    idx: usize,
    c: Controls,
    prev: Controls,
    players: &mut [Player],
    level: &mut Level,
) {
    let carrying_heavy = players[idx]
        .carrying_object
        .and_then(|id| level.carry_objects.iter().find(|o| o.id == id))
        .is_some_and(|o| o.is_heavy());

    let p = &mut players[idx];

    // 1. Grab a rope only when the player asks to climb.
    let mut grabbed = false;
    if !p.is_climbing {
        let dir = c.vertical();
        if dir != 0.0 {
            grabbed = p.try_grab_rope(&level.ropes, dir);
        }
    }

    // 2. Move: climb on a rope, walk otherwise.
    if p.is_climbing {
        let dir = c.vertical();
        if dir == 0.0 {
            p.stop_climbing();
        } else {
            p.climb(dir);
        }
    } else {
        let dir = c.horizontal();
        if dir == 0.0 {
            p.stop_horizontal();
        } else {
            p.move_horizontal(dir);
            if carrying_heavy {
                p.vx *= HEAVY_CARRY_SPEED_FACTOR;
            }
        }
    }

    // 3. Jump on the press, not while held. On the keyboard "up" also means
    //    jump, so a press that grabbed a rope, or climbs on one, is not a jump.
    let jump_pressed = c.jump && !prev.jump;
    let up_pressed = c.up && !prev.up;
    if jump_pressed && !grabbed && !(p.is_climbing && up_pressed) {
        p.jump();
    }

    // 4. Interact: press to start, release to let go.
    if c.interact && !prev.interact {
        press_interact(idx, players, level);
    } else if !c.interact && prev.interact {
        release_interact(idx, players, level);
    }
}

/// The interact button was pressed. In order of priority:
/// toggle a rope anchor, take hold of an object, take hold of a lever.
pub fn press_interact(idx: usize, players: &mut [Player], level: &mut Level) {
    let pb = players[idx].bounds();

    // a) Rope anchor: lower or raise the rope.
    if let Some(rope) = level.ropes.iter_mut().find(|r| pb.overlaps(&r.anchor_bounds())) {
        let someone_climbing = players
            .iter()
            .any(|p| p.is_climbing && p.climbing_rope_id == Some(rope.id));
        // Never pull a rope away from under a teammate who is climbing it.
        if !(rope.is_lowered && someone_climbing) {
            rope.is_lowered = !rope.is_lowered;
            rope.activated_by = Some(idx);
        }
        return;
    }

    // b) Object: take hold of it if it still has a free grip.
    if players[idx].carrying_object.is_none()
        && let Some(obj) = level
            .carry_objects
            .iter_mut()
            .find(|o| o.has_free_grip() && pb.overlaps(&o.bounds()))
        {
            obj.carried_by.push(idx);
            players[idx].carrying_object = Some(obj.id);
            return;
        }

    // c) Lever: take hold of a free switch the player is standing at.
    for mech in level.mechanisms.iter_mut().filter(|m| !m.is_open) {
        if mech.player_a.is_none() && pb.overlaps(&mech.switch_a_bounds()) {
            mech.player_a = Some(idx);
            players[idx].holding_switch = Some(mech.id);
            return;
        }
        if mech.player_b.is_none() && pb.overlaps(&mech.switch_b_bounds()) {
            mech.player_b = Some(idx);
            players[idx].holding_switch = Some(mech.id);
            return;
        }
    }
}

/// The interact button was released: let go of any object and lever.
pub fn release_interact(idx: usize, players: &mut [Player], level: &mut Level) {
    if let Some(obj_id) = players[idx].carrying_object.take()
        && let Some(obj) = level.carry_objects.iter_mut().find(|o| o.id == obj_id) {
            obj.carried_by.retain(|&c| c != idx);
        }
    if let Some(mech_id) = players[idx].holding_switch.take()
        && let Some(mech) = level.mechanisms.iter_mut().find(|m| m.id == mech_id) {
            if mech.player_a == Some(idx) {
                mech.player_a = None;
            }
            if mech.player_b == Some(idx) {
                mech.player_b = None;
            }
        }
}

/// Keeps a lever held only while its player is active, still holding it and
/// still standing in the switch zone; then advances every mechanism.
pub fn update_levers(players: &mut [Player], level: &mut Level, dt: f32) {
    for mech in &mut level.mechanisms {
        let zones = [mech.switch_a_bounds(), mech.switch_b_bounds()];
        let holders = [&mut mech.player_a, &mut mech.player_b];
        for (holder, zone) in holders.into_iter().zip(zones) {
            if let Some(pi) = *holder {
                let still_valid = players.get(pi).is_some_and(|p| {
                    is_active(p) && p.holding_switch == Some(mech.id) && p.bounds().overlaps(&zone)
                });
                if !still_valid {
                    *holder = None;
                    if let Some(p) = players.get_mut(pi)
                        && p.holding_switch == Some(mech.id) {
                            p.holding_switch = None;
                        }
                }
            }
        }
        mech.update(dt);
    }
}

/// Moves carried objects with their carriers and lets dropped objects fall.
pub fn update_carry_objects(players: &mut [Player], level: &mut Level, solids: &[Rect], dt: f32) {
    let hazards = level.hazards.clone();
    // Resting objects, so a falling object can land on top of another one.
    let resting: Vec<(usize, Rect)> = level
        .carry_objects
        .iter()
        .filter(|o| !o.is_lifted())
        .map(|o| (o.id, o.bounds()))
        .collect();

    for obj in &mut level.carry_objects {
        if obj.is_placed {
            continue;
        }

        // A carrier keeps their grip only while active and close enough.
        let (ox, oy) = obj.center();
        let mut lost_grip = Vec::new();
        obj.carried_by.retain(|&pi| {
            let keeps = players.get(pi).is_some_and(|p| {
                let (px, py) = (p.x + PLAYER_WIDTH / 2.0, p.y + PLAYER_HEIGHT / 2.0);
                let dist = ((px - ox).powi(2) + (py - oy).powi(2)).sqrt();
                is_active(p) && p.carrying_object == Some(obj.id) && dist <= CARRY_GRIP_RANGE
            });
            if !keeps {
                lost_grip.push(pi);
            }
            keeps
        });
        for pi in lost_grip {
            if let Some(p) = players.get_mut(pi)
                && p.carrying_object == Some(obj.id) {
                    p.carrying_object = None;
                }
        }

        if obj.is_lifted() {
            // Hold the object at chest height, between all carriers.
            let n = obj.carried_by.len() as f32;
            let (sum_x, sum_y) = obj.carried_by.iter().fold((0.0, 0.0), |(sx, sy), &pi| {
                let p = &players[pi];
                (sx + p.x + PLAYER_WIDTH / 2.0, sy + p.y)
            });
            let hold_x = sum_x / n - obj.width / 2.0;
            let hold_y = sum_y / n - 12.0;

            if obj.is_heavy() {
                obj.move_towards(hold_x, hold_y, HEAVY_OBJECT_SPEED, HEAVY_OBJECT_LIFT_SPEED, dt);
            } else {
                obj.x = hold_x;
                obj.y = hold_y;
            }
            obj.vy = 0.0;

            let carriers = obj.carried_by.clone();
            if obj.check_target_placement() {
                for pi in carriers {
                    if let Some(p) = players.get_mut(pi) {
                        p.carrying_object = None;
                    }
                }
            }
        } else {
            // Not lifted (nobody, or only one of two carriers): it rests or falls.
            let mut below = solids.to_vec();
            below.extend(resting.iter().filter(|(id, _)| *id != obj.id).map(|(_, r)| *r));
            obj.fall(dt, &below);
            let lost = obj.y > WORLD_BOTTOM_Y + 200.0
                || hazards.iter().any(|h| h.overlaps(&obj.bounds()));
            if lost {
                for &pi in &obj.carried_by {
                    if let Some(p) = players.get_mut(pi) {
                        p.carrying_object = None;
                    }
                }
                obj.reset_to_spawn();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mechanisms::{CarryObject, RopeAnchor, SharedMechanism};

    const DT: f32 = 1.0 / 60.0;

    /// A small test world: a floor, a high ledge with a rope, a two-lever gate.
    ///
    /// ```text
    ///   ledge y=200 (x 400..600), rope anchor at x=500, rope length 300
    ///   floor y=500 (x 0..1000)
    ///   levers A at x=100 and B at x=800 on the floor
    ///   gate door at x 900..940, y 400..500 (blocks the right end of the floor)
    /// ```
    fn test_level() -> Level {
        Level {
            platforms: vec![
                Rect::new(0.0, 500.0, 1000.0, 30.0),
                Rect::new(400.0, 200.0, 200.0, 20.0),
            ],
            hazards: vec![],
            ropes: vec![RopeAnchor::new(0, 500.0, 200.0, 300.0)],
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

    fn player_at(id: usize, x: f32, feet_y: f32) -> Player {
        let mut p = Player::new(id, &format!("p{}", id + 1), x, feet_y - PLAYER_HEIGHT);
        p.connected = true;
        p.on_ground = true;
        p
    }

    /// Runs the game for `seconds` with fixed controls; `prev` starts all released.
    fn run(players: &mut [Player], level: &mut Level, controls: &[Controls], seconds: f32) {
        let mut prev = vec![Controls::default(); players.len()];
        let frames = (seconds / DT).round() as usize;
        for _ in 0..frames {
            update_playing(players, level, controls, &prev, DT);
            prev = controls.to_vec();
        }
    }

    fn interact() -> Controls {
        Controls { interact: true, ..Default::default() }
    }

    // ---------------------------------------------------------------- levers

    #[test]
    fn two_players_open_gate_together() {
        let mut level = test_level();
        let mut players = vec![player_at(0, 85.0, 500.0), player_at(1, 785.0, 500.0)];

        run(&mut players, &mut level, &[interact(), interact()], 1.3);

        assert!(level.mechanisms[0].is_open);
    }

    #[test]
    fn one_player_holding_lever_cannot_open_gate() {
        let mut level = test_level();
        let mut players = vec![player_at(0, 85.0, 500.0), player_at(1, 400.0, 500.0)];

        run(&mut players, &mut level, &[interact(), interact()], 3.0);

        assert_eq!(level.mechanisms[0].player_a, Some(0));
        assert_eq!(level.mechanisms[0].player_b, None);
        assert!(!level.mechanisms[0].is_open);
    }

    #[test]
    fn lever_is_released_when_player_walks_away() {
        let mut level = test_level();
        let mut players = vec![player_at(0, 85.0, 500.0)];
        run(&mut players, &mut level, &[interact()], 0.1);
        assert_eq!(level.mechanisms[0].player_a, Some(0));

        let walk_away = Controls { interact: true, right: true, ..Default::default() };
        run(&mut players, &mut level, &[walk_away], 0.5);

        assert_eq!(level.mechanisms[0].player_a, None);
        assert_eq!(players[0].holding_switch, None);
    }

    #[test]
    fn releasing_interact_releases_lever() {
        let mut level = test_level();
        let mut players = vec![player_at(0, 85.0, 500.0)];
        run(&mut players, &mut level, &[interact()], 0.1);

        // One frame where the button goes from held to released.
        update_playing(&mut players, &mut level, &[Controls::default()], &[interact()], DT);

        assert_eq!(level.mechanisms[0].player_a, None);
        assert_eq!(players[0].holding_switch, None);
    }

    #[test]
    fn closed_gate_blocks_the_passage() {
        let mut level = test_level();
        let mut players = vec![player_at(0, 840.0, 500.0)];
        let right = Controls { right: true, ..Default::default() };

        run(&mut players, &mut level, &[right], 1.0);

        assert!(players[0].x + PLAYER_WIDTH <= 900.0);
    }

    #[test]
    fn open_gate_lets_players_through() {
        let mut level = test_level();
        level.mechanisms[0].is_open = true;
        let mut players = vec![player_at(0, 840.0, 500.0)];
        let right = Controls { right: true, ..Default::default() };

        run(&mut players, &mut level, &[right], 1.0);

        assert!(players[0].x > 940.0);
    }

    // ----------------------------------------------------------------- ropes

    #[test]
    fn interact_at_anchor_lowers_rope() {
        let mut level = test_level();
        let mut players = vec![player_at(0, 485.0, 200.0)];

        run(&mut players, &mut level, &[interact()], 0.1);

        assert!(level.ropes[0].is_lowered);
        assert_eq!(level.ropes[0].activated_by, Some(0));
    }

    #[test]
    fn rope_assist_lets_teammate_climb_up() {
        let mut level = test_level();
        // P1 on the ledge at the anchor, P2 on the floor below the rope.
        let mut players = vec![player_at(0, 485.0, 200.0), player_at(1, 485.0, 500.0)];
        run(&mut players, &mut level, &[interact(), Controls::default()], 0.1);
        assert!(level.ropes[0].is_lowered);

        let climb = Controls { up: true, ..Default::default() };
        run(&mut players, &mut level, &[Controls::default(), climb], 3.0);

        // P2 reached the top, stands on the ledge and is not stuck on the rope.
        assert!(!players[1].is_climbing);
        assert!(players[1].on_ground);
        assert_eq!(players[1].y, 200.0 - PLAYER_HEIGHT);
    }

    #[test]
    fn rope_cannot_be_raised_while_teammate_climbs() {
        let mut level = test_level();
        level.ropes[0].is_lowered = true;
        let mut players = vec![player_at(0, 485.0, 200.0), player_at(1, 485.0, 500.0)];
        let climb = Controls { up: true, ..Default::default() };
        run(&mut players, &mut level, &[Controls::default(), climb], 0.3);
        assert!(players[1].is_climbing);

        press_interact(0, &mut players, &mut level);

        assert!(level.ropes[0].is_lowered);
        assert!(players[1].is_climbing);
    }

    #[test]
    fn walking_past_lowered_rope_does_not_grab_it() {
        let mut level = test_level();
        level.ropes[0].is_lowered = true;
        let mut players = vec![player_at(0, 400.0, 500.0)];
        let right = Controls { right: true, ..Default::default() };

        run(&mut players, &mut level, &[right], 1.0);

        assert!(!players[0].is_climbing);
        assert!(players[0].x > 600.0);
    }

    // -------------------------------------------------------------- carrying

    /// A light marker and a heavy stone resting on the floor at `x`.
    fn level_with(objects: Vec<CarryObject>) -> Level {
        let mut level = test_level();
        level.carry_objects = objects;
        level
    }

    fn marker(id: usize, x: f32) -> CarryObject {
        CarryObject::new(id, "marker", 1, x, 464.0, 700.0, 464.0)
    }

    fn stone(id: usize, x: f32) -> CarryObject {
        CarryObject::new(id, "stone", 2, x, 464.0, 700.0, 464.0).heavy()
    }

    fn walk_right() -> Controls {
        Controls { right: true, ..Default::default() }
    }

    fn carry_right() -> Controls {
        Controls { interact: true, right: true, ..Default::default() }
    }

    #[test]
    fn interact_next_to_object_picks_it_up() {
        // The player's right side touches the marker.
        let mut level = level_with(vec![marker(0, 330.0)]);
        let mut players = vec![player_at(0, 300.0, 500.0)];

        run(&mut players, &mut level, &[interact()], 0.1);

        assert_eq!(players[0].carrying_object, Some(0));
        assert_eq!(level.carry_objects[0].carried_by, vec![0]);
    }

    #[test]
    fn light_object_follows_single_carrier() {
        let mut level = level_with(vec![marker(0, 330.0)]);
        let mut players = vec![player_at(0, 300.0, 500.0)];

        run(&mut players, &mut level, &[carry_right()], 0.5);

        assert_eq!(players[0].carrying_object, Some(0));
        assert!(level.carry_objects[0].x > 380.0);
    }

    #[test]
    fn releasing_interact_drops_object() {
        let mut level = level_with(vec![marker(0, 330.0)]);
        let mut players = vec![player_at(0, 300.0, 500.0)];
        run(&mut players, &mut level, &[interact()], 0.1);

        update_playing(&mut players, &mut level, &[Controls::default()], &[interact()], DT);
        run(&mut players, &mut level, &[Controls::default()], 1.0);

        assert_eq!(players[0].carrying_object, None);
        assert!(level.carry_objects[0].carried_by.is_empty());
        // It fell back down onto the floor.
        assert_eq!(level.carry_objects[0].y, 500.0 - 36.0);
    }

    #[test]
    fn single_player_cannot_move_heavy_object() {
        let mut level = level_with(vec![stone(0, 330.0)]);
        let mut players = vec![player_at(0, 300.0, 500.0)];

        run(&mut players, &mut level, &[carry_right()], 1.0);

        assert_eq!(level.carry_objects[0].x, 330.0);
    }

    #[test]
    fn two_players_carry_heavy_object_to_target() {
        let mut level = level_with(vec![stone(0, 340.0)]);
        let mut players = vec![player_at(0, 310.0, 500.0), player_at(1, 310.0, 500.0)];

        run(&mut players, &mut level, &[carry_right(), carry_right()], 4.0);

        assert!(level.carry_objects[0].is_placed);
        assert_eq!(players[0].carrying_object, None);
        assert_eq!(players[1].carrying_object, None);
    }

    #[test]
    fn heavy_object_slows_its_carriers() {
        let mut level = level_with(vec![stone(0, 340.0)]);
        let mut players = vec![player_at(0, 310.0, 500.0), player_at(1, 310.0, 500.0)];

        run(&mut players, &mut level, &[carry_right(), carry_right()], 0.2);

        assert!(players[0].vx > 0.0);
        assert!(players[0].vx < crate::constants::MOVE_SPEED);
    }

    // ------------------------------------------------------------- solidity

    #[test]
    fn walking_player_pushes_light_object() {
        let mut level = level_with(vec![marker(0, 330.0)]);
        let mut players = vec![player_at(0, 300.0, 500.0)];

        run(&mut players, &mut level, &[walk_right()], 0.5);

        let obj = &level.carry_objects[0];
        assert!(obj.x > 400.0, "marker was pushed along");
        // Player and marker touch but never overlap.
        assert!(players[0].x + PLAYER_WIDTH <= obj.x + 0.01);
    }

    #[test]
    fn heavy_object_blocks_a_walking_player() {
        let mut level = level_with(vec![stone(0, 330.0)]);
        let mut players = vec![player_at(0, 250.0, 500.0)];

        run(&mut players, &mut level, &[walk_right()], 1.0);

        assert_eq!(level.carry_objects[0].x, 330.0);
        assert_eq!(players[0].x + PLAYER_WIDTH, 330.0);
    }

    #[test]
    fn pushed_object_stops_at_closed_gate_and_blocks_player() {
        // The closed gate door spans x 900..940 on the floor.
        let mut level = level_with(vec![marker(0, 830.0)]);
        let mut players = vec![player_at(0, 790.0, 500.0)];

        run(&mut players, &mut level, &[walk_right()], 1.0);

        assert_eq!(level.carry_objects[0].x + 36.0, 900.0);
        assert_eq!(players[0].x + PLAYER_WIDTH, 864.0);
    }

    #[test]
    fn pushed_object_pushes_the_next_object() {
        let mut level = level_with(vec![marker(0, 330.0), marker(1, 400.0)]);
        let mut players = vec![player_at(0, 300.0, 500.0)];

        run(&mut players, &mut level, &[walk_right()], 1.0);

        let (a, b) = (&level.carry_objects[0], &level.carry_objects[1]);
        assert!(b.x > 400.0, "second marker was pushed too");
        assert!(a.x + a.width <= b.x + 0.01, "markers do not overlap");
    }

    #[test]
    fn carried_object_pushes_a_resting_object() {
        let mut level = level_with(vec![marker(0, 330.0), marker(1, 420.0)]);
        let mut players = vec![player_at(0, 300.0, 500.0)];

        run(&mut players, &mut level, &[carry_right()], 1.0);

        let (carried, resting) = (&level.carry_objects[0], &level.carry_objects[1]);
        assert!(resting.x > 420.0);
        assert!(!strict_overlap(&carried.bounds(), &resting.bounds()));
    }

    #[test]
    fn carried_object_is_blocked_by_heavy_object() {
        let mut level = level_with(vec![marker(0, 330.0), stone(1, 450.0)]);
        let mut players = vec![player_at(0, 300.0, 500.0)];

        run(&mut players, &mut level, &[carry_right()], 2.0);

        let (carried, stone) = (&level.carry_objects[0], &level.carry_objects[1]);
        assert_eq!(stone.x, 450.0);
        assert!(!strict_overlap(&carried.bounds(), &stone.bounds()));
        assert_eq!(players[0].carrying_object, Some(0));
    }

    #[test]
    fn dropped_object_lands_on_top_of_another_object() {
        let mut level = level_with(vec![marker(0, 300.0), marker(1, 300.0)]);
        level.carry_objects[1].y = 300.0; // held high above the first one

        run(&mut [], &mut level, &[], 1.0);

        assert_eq!(level.carry_objects[1].y, 464.0 - 36.0);
        assert_eq!(level.carry_objects[0].y, 464.0);
    }

    #[test]
    fn player_can_stand_on_an_object() {
        let mut level = level_with(vec![stone(0, 300.0)]);
        // Player falls onto the stone from above.
        let mut players = vec![player_at(0, 303.0, 400.0)];
        players[0].on_ground = false;

        run(&mut players, &mut level, &[Controls::default()], 1.0);

        assert!(players[0].on_ground);
        assert_eq!(players[0].y + PLAYER_HEIGHT, 464.0);
    }

    #[test]
    fn object_dropped_on_a_player_does_not_trap_them() {
        let mut level = level_with(vec![marker(0, 300.0)]);
        let mut players = vec![player_at(0, 300.0, 500.0)]; // inside the marker

        run(&mut players, &mut level, &[walk_right()], 0.5);

        assert_eq!(players[0].y + PLAYER_HEIGHT, 500.0, "still on the floor");
        assert!(players[0].x > 340.0, "walked out of it");
    }

    // ------------------------------------------------------------- movement

    #[test]
    fn a_button_makes_player_jump() {
        let mut level = test_level();
        let mut players = vec![player_at(0, 200.0, 500.0)];
        let jump = Controls { jump: true, ..Default::default() };

        run(&mut players, &mut level, &[jump], DT);

        assert!(players[0].vy < 0.0);
    }

    #[test]
    fn holding_jump_does_not_jump_again_after_landing() {
        let mut level = test_level();
        let mut players = vec![player_at(0, 200.0, 500.0)];
        let jump = Controls { jump: true, ..Default::default() };

        run(&mut players, &mut level, &[jump], 2.0);

        assert!(players[0].on_ground);
        assert_eq!(players[0].y, 500.0 - PLAYER_HEIGHT);
    }
}
