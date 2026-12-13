use macroquad::math::Rect;

use crate::constants::{CARRY_SNAP_DISTANCE, GRAVITY, MAX_FALL_SPEED};

#[derive(Debug, Clone)]
pub struct RopeAnchor {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub length: f32,
    pub is_lowered: bool,
    pub activated_by: Option<usize>,
}

impl RopeAnchor {
    pub fn new(id: usize, x: f32, y: f32, length: f32) -> Self {
        Self {
            id,
            x,
            y,
            length,
            is_lowered: false,
            activated_by: None,
        }
    }

    pub fn anchor_bounds(&self) -> Rect {
        Rect::new(self.x - 24.0, self.y - 20.0, 48.0, 40.0)
    }

    pub fn rope_bounds(&self) -> Rect {
        Rect::new(self.x - 16.0, self.y, 32.0, self.length)
    }
}

#[derive(Debug, Clone)]
pub struct SharedMechanism {
    pub id: usize,
    pub switch_a: (f32, f32),
    pub switch_b: (f32, f32),
    pub player_a: Option<usize>,
    pub player_b: Option<usize>,
    pub activation_progress: f32, // 0.0 to 1.0
    pub is_open: bool,
    pub door_rect: Rect,
    pub door_open_y: f32, // where door slides to
}

impl SharedMechanism {
    pub fn new(
        id: usize,
        switch_a: (f32, f32),
        switch_b: (f32, f32),
        door_rect: Rect,
        door_open_y: f32,
    ) -> Self {
        Self {
            id,
            switch_a,
            switch_b,
            player_a: None,
            player_b: None,
            activation_progress: 0.0,
            is_open: false,
            door_rect,
            door_open_y,
        }
    }

    pub fn switch_a_bounds(&self) -> Rect {
        Rect::new(self.switch_a.0 - 24.0, self.switch_a.1 - 20.0, 48.0, 40.0)
    }

    pub fn switch_b_bounds(&self) -> Rect {
        Rect::new(self.switch_b.0 - 24.0, self.switch_b.1 - 20.0, 48.0, 40.0)
    }

    pub fn update(&mut self, dt: f32) {
        if self.is_open {
            // Smoothly slide door open
            if self.door_rect.y > self.door_open_y {
                self.door_rect.y = (self.door_rect.y - 120.0 * dt).max(self.door_open_y);
            }
            return;
        }

        // Both players holding levers simultaneously?
        if self.player_a.is_some() && self.player_b.is_some() {
            self.activation_progress += dt / 1.2; // takes 1.2s of joint holding
            if self.activation_progress >= 1.0 {
                self.activation_progress = 1.0;
                self.is_open = true;
            }
        } else {
            // Decay progress slowly if let go
            self.activation_progress = (self.activation_progress - dt * 0.8).max(0.0);
        }
    }
}


/// An object players carry to a target socket.
///
/// Light objects (`carriers_needed == 1`) are carried by one player. Heavy
/// objects (`carriers_needed == 2`) only move while two players hold them
/// together, at a controlled speed. An object nobody carries falls straight
/// down onto the nearest platform.
#[derive(Debug, Clone)]
pub struct CarryObject {
    pub id: usize,
    #[allow(dead_code)]
    pub name: String,
    pub section: usize,
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub width: f32,
    pub height: f32,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub carriers_needed: usize,
    pub carried_by: Vec<usize>,
    pub is_placed: bool,
}

impl CarryObject {
    pub fn new(
        id: usize,
        name: &str,
        section: usize,
        x: f32,
        y: f32,
        target_x: f32,
        target_y: f32,
    ) -> Self {
        Self {
            id,
            name: name.to_string(),
            section,
            x,
            y,
            vy: 0.0,
            width: 36.0,
            height: 36.0,
            spawn_x: x,
            spawn_y: y,
            target_x,
            target_y,
            carriers_needed: 1,
            carried_by: Vec::new(),
            is_placed: false,
        }
    }

    /// Marks the object as heavy: two players must carry it together.
    pub fn heavy(mut self) -> Self {
        self.carriers_needed = 2;
        self
    }

    pub fn is_heavy(&self) -> bool {
        self.carriers_needed > 1
    }

    /// True when enough players hold the object for it to move.
    pub fn is_lifted(&self) -> bool {
        !self.carried_by.is_empty() && self.carried_by.len() >= self.carriers_needed
    }

    /// Light objects nobody is holding can be pushed by players and by other
    /// objects. Heavy and placed objects stay put and block instead.
    pub fn can_be_pushed(&self) -> bool {
        !self.is_placed && !self.is_heavy() && self.carried_by.is_empty()
    }

    /// True when another player may still take hold of the object.
    pub fn has_free_grip(&self) -> bool {
        !self.is_placed && self.carried_by.len() < self.carriers_needed
    }

    pub fn bounds(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    #[allow(dead_code)]
    pub fn target_bounds(&self) -> Rect {
        Rect::new(self.target_x - 10.0, self.target_y - 10.0, self.width + 20.0, self.height + 20.0)
    }

    /// Moves the object towards a point, at most `max_x` / `max_y` px per second.
    pub fn move_towards(&mut self, x: f32, y: f32, max_x: f32, max_y: f32, dt: f32) {
        let step_x = (x - self.x).clamp(-max_x * dt, max_x * dt);
        let step_y = (y - self.y).clamp(-max_y * dt, max_y * dt);
        self.x += step_x;
        self.y += step_y;
    }

    /// Lets an object nobody carries fall straight down and land on the
    /// highest solid surface below it.
    pub fn fall(&mut self, dt: f32, solids: &[Rect]) {
        self.vy = (self.vy + GRAVITY * dt).min(MAX_FALL_SPEED);
        let prev_bottom = self.y + self.height;
        let next_y = self.y + self.vy * dt;
        let next_bottom = next_y + self.height;

        // Objects may start a few pixels inside their platform; allow for that.
        let landing = solids
            .iter()
            .filter(|s| self.x < s.x + s.w && self.x + self.width > s.x)
            .filter(|s| prev_bottom <= s.y + 10.0 && next_bottom >= s.y)
            .map(|s| s.y)
            .fold(None, |best: Option<f32>, top| Some(best.map_or(top, |b| b.min(top))));

        match landing {
            Some(top) => {
                self.y = top - self.height;
                self.vy = 0.0;
            }
            None => self.y = next_y,
        }
    }

    /// Puts a lost object (fell into water or out of the world) back at its start.
    pub fn reset_to_spawn(&mut self) {
        self.x = self.spawn_x;
        self.y = self.spawn_y;
        self.vy = 0.0;
        self.carried_by.clear();
    }

    pub fn check_target_placement(&mut self) -> bool {
        if self.is_placed {
            return true;
        }
        let dist = ((self.x - self.target_x).powi(2) + (self.y - self.target_y).powi(2)).sqrt();
        if dist < CARRY_SNAP_DISTANCE {
            self.x = self.target_x;
            self.y = self.target_y;
            self.vy = 0.0;
            self.is_placed = true;
            self.carried_by.clear();
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_gate() -> SharedMechanism {
        SharedMechanism::new(
            0,
            (100.0, 200.0),
            (500.0, 200.0),
            Rect::new(280.0, 100.0, 140.0, 120.0),
            0.0,
        )
    }

    fn hold_for(mech: &mut SharedMechanism, seconds: f32) {
        let steps = (seconds / 0.01).round() as usize;
        for _ in 0..steps {
            mech.update(0.01);
        }
    }

    #[test]
    fn one_player_on_lever_does_not_open_gate() {
        let mut gate = test_gate();
        gate.player_a = Some(0);

        hold_for(&mut gate, 3.0);

        assert_eq!(gate.activation_progress, 0.0);
        assert!(!gate.is_open);
    }

    #[test]
    fn gate_opens_after_joint_hold_of_1_2_seconds() {
        let mut gate = test_gate();
        gate.player_a = Some(0);
        gate.player_b = Some(1);

        hold_for(&mut gate, 1.25);

        assert!(gate.is_open);
    }

    #[test]
    fn gate_stays_closed_before_1_2_seconds() {
        let mut gate = test_gate();
        gate.player_a = Some(0);
        gate.player_b = Some(1);

        hold_for(&mut gate, 1.0);

        assert!(!gate.is_open);
        assert!(gate.activation_progress > 0.8);
    }

    #[test]
    fn progress_decays_when_one_player_lets_go() {
        let mut gate = test_gate();
        gate.player_a = Some(0);
        gate.player_b = Some(1);
        hold_for(&mut gate, 0.6);
        let progress = gate.activation_progress;

        gate.player_b = None;
        hold_for(&mut gate, 0.3);

        assert!(gate.activation_progress < progress);
        assert!(!gate.is_open);
    }

    #[test]
    fn open_gate_slides_up_and_stays_open() {
        let mut gate = test_gate();
        gate.player_a = Some(0);
        gate.player_b = Some(1);
        hold_for(&mut gate, 1.25);

        gate.player_a = None;
        gate.player_b = None;
        hold_for(&mut gate, 2.0);

        assert!(gate.is_open);
        assert_eq!(gate.door_rect.y, gate.door_open_y);
    }

    #[test]
    fn object_snaps_to_target_within_45px() {
        let mut obj = CarryObject::new(0, "test", 1, 430.0, 230.0, 450.0, 200.0);

        assert!(obj.check_target_placement());
        assert!(obj.is_placed);
        assert_eq!((obj.x, obj.y), (450.0, 200.0));
    }

    #[test]
    fn object_not_placed_outside_45px() {
        let mut obj = CarryObject::new(0, "test", 1, 400.0, 200.0, 450.0, 200.0);

        assert!(!obj.check_target_placement());
        assert!(!obj.is_placed);
    }

    #[test]
    fn heavy_object_needs_two_carriers() {
        let mut obj = CarryObject::new(0, "stone", 2, 0.0, 0.0, 100.0, 0.0).heavy();

        obj.carried_by.push(0);
        assert!(!obj.is_lifted());
        assert!(obj.has_free_grip());

        obj.carried_by.push(1);
        assert!(obj.is_lifted());
        assert!(!obj.has_free_grip());
    }

    #[test]
    fn dropped_object_falls_onto_platform() {
        let platform = Rect::new(0.0, 300.0, 200.0, 20.0);
        let mut obj = CarryObject::new(0, "test", 1, 50.0, 100.0, 0.0, 0.0);

        for _ in 0..120 {
            obj.fall(1.0 / 60.0, &[platform]);
        }

        assert_eq!(obj.y, 300.0 - obj.height);
        assert_eq!(obj.vy, 0.0);
    }

    #[test]
    fn heavy_object_moves_at_controlled_speed() {
        let mut obj = CarryObject::new(0, "stone", 2, 0.0, 0.0, 0.0, 0.0).heavy();

        obj.move_towards(1000.0, 0.0, 160.0, 700.0, 0.5);

        assert_eq!(obj.x, 80.0);
    }
}
