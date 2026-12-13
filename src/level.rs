use macroquad::math::Rect;

use crate::constants::{
    CHECKPOINT_1_Y, CHECKPOINT_2_Y, CHECKPOINT_3_Y, WORLD_BOTTOM_Y, WORLD_WIDTH,
};
use crate::mechanisms::{CarryObject, RopeAnchor, SharedMechanism};

pub struct Level {
    pub platforms: Vec<Rect>,
    pub hazards: Vec<Rect>,
    pub ropes: Vec<RopeAnchor>,
    pub mechanisms: Vec<SharedMechanism>,
    pub carry_objects: Vec<CarryObject>,
}

impl Level {
    pub fn build_kaiserpfalz() -> Self {
        let mut platforms = Vec::new();
        let mut hazards = Vec::new();
        let mut ropes = Vec::new();
        let mut mechanisms = Vec::new();
        let mut carry_objects = Vec::new();

        // Outer Palace Walls (left & right borders)
        platforms.push(Rect::new(-50.0, 0.0, 50.0, WORLD_BOTTOM_Y + 100.0));
        platforms.push(Rect::new(WORLD_WIDTH, 0.0, 50.0, WORLD_BOTTOM_Y + 100.0));

        // Ground Floor (Section 1 Courtyard Base)
        // Left Courtyard bank
        platforms.push(Rect::new(0.0, WORLD_BOTTOM_Y - 50.0, 420.0, 70.0));
        // Right Courtyard bank
        platforms.push(Rect::new(700.0, WORLD_BOTTOM_Y - 50.0, WORLD_WIDTH - 700.0, 70.0));

        // ---------------------------------------------------------------------
        // SECTION 1: PALACE GROUNDS (Y: 3000 to 2050)
        // ---------------------------------------------------------------------
        // Hazard: Deep water pond gap between banks
        hazards.push(Rect::new(420.0, WORLD_BOTTOM_Y - 20.0, 280.0, 50.0));

        // Stepping stone platforms across pond
        platforms.push(Rect::new(480.0, WORLD_BOTTOM_Y - 70.0, 160.0, 20.0));
        platforms.push(Rect::new(200.0, 2850.0, 160.0, 20.0));
        platforms.push(Rect::new(720.0, 2850.0, 160.0, 20.0));

        // Central terrace over fishpond (the rope from the high terrace reaches down to it)
        platforms.push(Rect::new(380.0, 2760.0, 340.0, 22.0));

        // Left & Right Palace scaffolding climbing paths
        platforms.push(Rect::new(100.0, 2680.0, 180.0, 20.0));
        platforms.push(Rect::new(820.0, 2680.0, 180.0, 20.0));

        platforms.push(Rect::new(280.0, 2580.0, 200.0, 20.0));
        platforms.push(Rect::new(620.0, 2580.0, 200.0, 20.0));

        // High terrace with Rope Anchor 1. It is 130 px above the platforms
        // below, higher than anyone can jump: the team needs the rope.
        platforms.push(Rect::new(420.0, 2450.0, 260.0, 22.0));
        ropes.push(RopeAnchor::new(0, 550.0, 2450.0, 300.0));

        // Lead-climber route: narrow wooden pegs on the right side. One player
        // climbs them alone to reach the scaffold and the high terrace, then
        // lowers the rope for the rest of the team.
        platforms.push(Rect::new(1040.0, 2600.0, 60.0, 16.0));
        platforms.push(Rect::new(1140.0, 2520.0, 60.0, 16.0));
        platforms.push(Rect::new(1000.0, 2440.0, 50.0, 16.0));

        // Scaffolds with the two gate levers (switch A left, switch B right)
        platforms.push(Rect::new(160.0, 2370.0, 240.0, 20.0));
        platforms.push(Rect::new(700.0, 2370.0, 240.0, 20.0));

        // Steps up to the gate, which sits in the gap of the floor above
        platforms.push(Rect::new(410.0, 2300.0, 60.0, 16.0));
        platforms.push(Rect::new(630.0, 2300.0, 60.0, 16.0));
        platforms.push(Rect::new(490.0, 2210.0, 120.0, 18.0));

        // Checkpoint 1 floor. Its only opening (x 480..620) is closed by the gate.
        platforms.push(Rect::new(0.0, CHECKPOINT_1_Y + 70.0, 480.0, 25.0));
        platforms.push(Rect::new(620.0, CHECKPOINT_1_Y + 70.0, WORLD_WIDTH - 620.0, 25.0));

        // Shared Mechanism 1: two players hold the levers on the scaffolds to
        // open the portcullis into the Domus.
        mechanisms.push(SharedMechanism::new(
            0,
            (250.0, 2365.0),
            (850.0, 2365.0),
            Rect::new(480.0, CHECKPOINT_1_Y - 30.0, 140.0, 120.0),
            CHECKPOINT_1_Y - 140.0,
        ));

        // Historical Markers in Section 1 (Wall, Fishpond, Wildlife Park),
        // placed in sockets on the checkpoint floor. The wall stone is heavy:
        // two players must carry it together.
        let marker_socket_y = CHECKPOINT_1_Y + 70.0 - 36.0;
        carry_objects.push(
            CarryObject::new(0, "1. Wehrhafte Ringmauer", 1, 120.0, 2650.0, 300.0, marker_socket_y)
                .heavy(),
        );
        carry_objects.push(CarryObject::new(
            1,
            "2. Kaiserwoog Teich",
            1,
            900.0,
            2650.0,
            360.0,
            marker_socket_y,
        ));
        carry_objects.push(CarryObject::new(
            2,
            "3. Staufischer Hirschpark",
            1,
            460.0,
            2730.0,
            420.0,
            marker_socket_y,
        ));

        // ---------------------------------------------------------------------
        // SECTION 2: THE DOMUS (Y: 2050 to 1050)
        // ---------------------------------------------------------------------
        // The Great Imperial Residential Palace (25m x 19m x 19m)
        platforms.push(Rect::new(200.0, 1940.0, 220.0, 22.0));
        platforms.push(Rect::new(680.0, 1940.0, 220.0, 22.0));

        platforms.push(Rect::new(420.0, 1820.0, 260.0, 22.0));

        platforms.push(Rect::new(120.0, 1700.0, 200.0, 20.0));
        platforms.push(Rect::new(780.0, 1700.0, 200.0, 20.0));

        // Winch platform & high ledge with Rope Anchor 2
        platforms.push(Rect::new(340.0, 1580.0, 420.0, 24.0));
        ropes.push(RopeAnchor::new(1, 400.0, 1580.0, 220.0));

        platforms.push(Rect::new(160.0, 1450.0, 240.0, 20.0));
        platforms.push(Rect::new(700.0, 1450.0, 240.0, 20.0));

        platforms.push(Rect::new(400.0, 1340.0, 300.0, 22.0));
        platforms.push(Rect::new(200.0, 1220.0, 240.0, 20.0));
        platforms.push(Rect::new(660.0, 1220.0, 240.0, 20.0));

        // Checkpoint 2 Entrance floor
        platforms.push(Rect::new(0.0, CHECKPOINT_2_Y + 70.0, 480.0, 25.0));
        platforms.push(Rect::new(620.0, CHECKPOINT_2_Y + 70.0, WORLD_WIDTH - 620.0, 25.0));

        // Shared Mechanism 2: Domus Great Hall Gate
        mechanisms.push(SharedMechanism::new(
            1,
            (260.0, CHECKPOINT_2_Y + 65.0),
            (840.0, CHECKPOINT_2_Y + 65.0),
            Rect::new(480.0, CHECKPOINT_2_Y - 30.0, 140.0, 120.0),
            CHECKPOINT_2_Y - 140.0,
        ));

        // Stone Foundation Blocks to position in Domus
        // Stone blocks are heavy: two players carry each one together.
        carry_objects.push(
            CarryObject::new(3, "Domus Quader 25m Nord", 2, 140.0, 1670.0, 490.0, CHECKPOINT_2_Y + 45.0)
                .heavy(),
        );
        carry_objects.push(
            CarryObject::new(4, "Domus Quader 19m Süd", 2, 800.0, 1670.0, 570.0, CHECKPOINT_2_Y + 45.0)
                .heavy(),
        );

        // ---------------------------------------------------------------------
        // SECTION 3: THE LATER PALACE CHAPEL (Y: 1050 to 180)
        // ---------------------------------------------------------------------
        // Double Chapel under Frederick II (13th Century)
        platforms.push(Rect::new(240.0, 940.0, 200.0, 22.0));
        platforms.push(Rect::new(660.0, 940.0, 200.0, 22.0));

        platforms.push(Rect::new(420.0, 830.0, 260.0, 22.0));

        platforms.push(Rect::new(140.0, 710.0, 220.0, 20.0));
        platforms.push(Rect::new(740.0, 710.0, 220.0, 20.0));

        // Chapel balcony & Rope Anchor 3
        platforms.push(Rect::new(360.0, 590.0, 380.0, 24.0));
        ropes.push(RopeAnchor::new(2, 680.0, 590.0, 220.0));

        platforms.push(Rect::new(160.0, 470.0, 240.0, 20.0));
        platforms.push(Rect::new(700.0, 470.0, 240.0, 20.0));

        platforms.push(Rect::new(380.0, 350.0, 340.0, 22.0));

        // Summit of Kaiserpfalz: Royal Balcony & Observation Deck
        platforms.push(Rect::new(0.0, CHECKPOINT_3_Y + 70.0, 480.0, 25.0));
        platforms.push(Rect::new(620.0, CHECKPOINT_3_Y + 70.0, WORLD_WIDTH - 620.0, 25.0));

        // Shared Mechanism 3: Royal Bell Altar to trigger final victory
        mechanisms.push(SharedMechanism::new(
            2,
            (250.0, CHECKPOINT_3_Y + 65.0),
            (850.0, CHECKPOINT_3_Y + 65.0),
            Rect::new(480.0, CHECKPOINT_3_Y - 30.0, 140.0, 120.0),
            CHECKPOINT_3_Y - 140.0,
        ));

        // Architectural Fragments (Chapel vs Domus building phases)
        carry_objects.push(CarryObject::new(
            5,
            "Kapellen-Rundbogen (13. Jh.)",
            3,
            160.0,
            680.0,
            500.0,
            CHECKPOINT_3_Y + 45.0,
        ));
        carry_objects.push(CarryObject::new(
            6,
            "Staufer-Säule Friedrich II.",
            3,
            760.0,
            680.0,
            580.0,
            CHECKPOINT_3_Y + 45.0,
        ));

        Self {
            platforms,
            hazards,
            ropes,
            mechanisms,
            carry_objects,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::constants::{PLAYER_HEIGHT, PLAYER_WIDTH};
    use crate::interaction::solid_rects;
    use crate::player::Player;

    /// The Raspberry Pi may run slower than a PC; lower frame rates give
    /// slightly lower jumps, so check reachability at 30 FPS.
    const DT: f32 = 1.0 / 30.0;

    fn platform(level: &Level, x: f32, y: f32) -> Rect {
        *level
            .platforms
            .iter()
            .find(|p| p.x == x && p.y == y)
            .unwrap_or_else(|| panic!("no platform at ({x}, {y})"))
    }

    /// Simulates a player with the real physics: standing on `from`, jumping
    /// once and steering towards `to`. True if they end up standing on `to`.
    fn can_reach(solids: &[Rect], from: Rect, to: Rect) -> bool {
        let lo = from.x + 1.0;
        let hi = from.x + from.w - PLAYER_WIDTH - 1.0;
        // Start at the spot of `from` that is closest to `to` without being
        // underneath it (where the player would hit their head).
        let start_x = [lo, hi, to.x - PLAYER_WIDTH - 1.0, to.x + to.w + 1.0]
            .into_iter()
            .map(|x| x.clamp(lo, hi))
            .filter(|&x| x + PLAYER_WIDTH <= to.x || x >= to.x + to.w)
            .min_by(|a, b| {
                let dist = |x: f32| (x + PLAYER_WIDTH / 2.0 - (to.x + to.w / 2.0)).abs();
                dist(*a).total_cmp(&dist(*b))
            })
            .unwrap_or(lo);

        let mut p = Player::new(0, "p1", start_x, from.y - PLAYER_HEIGHT);
        p.on_ground = true;
        // Jump up to a higher platform; just walk off the edge to a lower one.
        if to.y < from.y {
            p.jump();
        }
        for _ in 0..90 {
            let center = p.x + PLAYER_WIDTH / 2.0;
            let dir = if center < to.x + 12.0 {
                1.0
            } else if center > to.x + to.w - 12.0 {
                -1.0
            } else {
                0.0
            };
            // Like a real player: while still below the target, do not move
            // underneath it (that only bumps the head); rise first.
            let next_x = p.x + dir * 8.0;
            let would_be_under = next_x + PLAYER_WIDTH > to.x && next_x < to.x + to.w;
            if dir == 0.0 || (would_be_under && p.y + PLAYER_HEIGHT > to.y) {
                p.stop_horizontal();
            } else {
                p.move_horizontal(dir);
            }
            p.update_physics(DT, solids, &[]);
            if p.on_ground && (p.y + PLAYER_HEIGHT - to.y).abs() < 0.5 {
                let center = p.x + PLAYER_WIDTH / 2.0;
                return center > to.x && center < to.x + to.w;
            }
        }
        false
    }

    fn assert_route(level: &Level, route: &[(f32, f32)]) {
        let solids = solid_rects(level);
        for step in route.windows(2) {
            let from = platform(level, step[0].0, step[0].1);
            let to = platform(level, step[1].0, step[1].1);
            assert!(
                can_reach(&solids, from, to),
                "cannot get from {:?} to {:?}",
                step[0],
                step[1]
            );
        }
    }

    #[test]
    fn section_1_team_route_to_the_rope_is_climbable() {
        let level = Level::build_kaiserpfalz();
        // Courtyard -> stepping platform -> central terrace (rope bottom).
        assert_route(&level, &[(0.0, 2950.0), (200.0, 2850.0), (380.0, 2760.0)]);
    }

    #[test]
    fn section_1_lead_climber_route_reaches_the_rope_anchor() {
        let level = Level::build_kaiserpfalz();
        assert_route(
            &level,
            &[
                (380.0, 2760.0),  // central terrace
                (820.0, 2680.0),  // right scaffold
                (1040.0, 2600.0), // peg 1
                (1140.0, 2520.0), // peg 2
                (1000.0, 2440.0), // peg 3
                (700.0, 2370.0),  // lever scaffold B
                (420.0, 2450.0),  // high terrace with the rope anchor
            ],
        );
    }

    #[test]
    fn section_1_route_from_rope_anchor_to_gate_is_climbable() {
        let level = Level::build_kaiserpfalz();
        assert_route(
            &level,
            &[
                (420.0, 2450.0), // high terrace
                (160.0, 2370.0), // lever scaffold A
                (410.0, 2300.0), // step
                (490.0, 2210.0), // landing under the gate
            ],
        );
    }

    #[test]
    fn rope_anchor_terrace_cannot_be_reached_by_jumping() {
        let level = Level::build_kaiserpfalz();
        let solids = solid_rects(&level);
        let terrace = platform(&level, 420.0, 2450.0);

        for below in [(280.0, 2580.0), (620.0, 2580.0), (380.0, 2760.0)] {
            assert!(
                !can_reach(&solids, platform(&level, below.0, below.1), terrace),
                "terrace reachable without the rope from {below:?}"
            );
        }
    }

    #[test]
    fn rope_reaches_down_to_the_central_terrace() {
        let level = Level::build_kaiserpfalz();
        let rope = &level.ropes[0];
        let terrace = platform(&level, 380.0, 2760.0);

        // A player standing on the terrace under the rope touches it.
        let player = Rect::new(rope.x - PLAYER_WIDTH / 2.0, terrace.y - PLAYER_HEIGHT, PLAYER_WIDTH, PLAYER_HEIGHT);
        assert!(player.overlaps(&rope.rope_bounds()));
    }

    #[test]
    fn closed_gate_blocks_the_way_to_checkpoint_1() {
        let level = Level::build_kaiserpfalz();
        let solids = solid_rects(&level);
        let landing = platform(&level, 490.0, 2210.0);

        for floor in [(0.0, CHECKPOINT_1_Y + 70.0), (620.0, CHECKPOINT_1_Y + 70.0)] {
            assert!(!can_reach(&solids, landing, platform(&level, floor.0, floor.1)));
        }
    }

    #[test]
    fn open_gate_lets_the_team_reach_checkpoint_1() {
        let mut level = Level::build_kaiserpfalz();
        level.mechanisms[0].is_open = true;
        let solids = solid_rects(&level);
        let landing = platform(&level, 490.0, 2210.0);

        for floor in [(0.0, CHECKPOINT_1_Y + 70.0), (620.0, CHECKPOINT_1_Y + 70.0)] {
            assert!(can_reach(&solids, landing, platform(&level, floor.0, floor.1)));
        }
    }

    #[test]
    fn gate_levers_stand_on_the_scaffolds_below_the_gate() {
        let level = Level::build_kaiserpfalz();
        let gate = &level.mechanisms[0];
        for (switch, scaffold) in [(gate.switch_a, (160.0, 2370.0)), (gate.switch_b, (700.0, 2370.0))] {
            let s = platform(&level, scaffold.0, scaffold.1);
            assert!(switch.0 > s.x && switch.0 < s.x + s.w);
            assert!(s.y > gate.door_rect.y + gate.door_rect.h, "lever must be below the gate");
        }
    }

    #[test]
    fn level_has_one_gate_and_one_rope_per_section() {
        let level = Level::build_kaiserpfalz();
        assert_eq!(level.mechanisms.len(), 3);
        assert_eq!(level.ropes.len(), 3);
    }

    #[test]
    fn carry_object_ids_match_their_position() {
        let level = Level::build_kaiserpfalz();
        for (i, obj) in level.carry_objects.iter().enumerate() {
            assert_eq!(obj.id, i);
        }
    }

    #[test]
    fn wall_stone_and_domus_blocks_need_two_carriers() {
        let level = Level::build_kaiserpfalz();
        let heavy: Vec<usize> = level
            .carry_objects
            .iter()
            .filter(|o| o.is_heavy())
            .map(|o| o.id)
            .collect();
        assert_eq!(heavy, vec![0, 3, 4]);
    }
}
