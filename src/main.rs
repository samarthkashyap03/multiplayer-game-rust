mod bot;
mod constants;
mod history;
mod input;
mod interaction;
mod level;
mod mechanisms;
mod network;
mod player;
#[allow(dead_code)]
mod protocol;
mod render;

use std::collections::HashMap;

use macroquad::input::{is_key_pressed, KeyCode};
use macroquad::texture::Texture2D;
use macroquad::time::get_frame_time;
use macroquad::window::{next_frame, Conf};

use constants::{
    CHECKPOINT_1_Y, CHECKPOINT_2_Y, CHECKPOINT_3_Y, SCREEN_HEIGHT, SCREEN_WIDTH,
    SECTION_1_START_Y, WORLD_BOTTOM_Y,
};
use history::get_checkpoint_quizzes;
use input::{Controls, PhoneButtons, MAX_PLAYERS};
use level::Level;
use network::{NetworkEvent, NetworkManager};
use player::Player;

#[derive(Debug, PartialEq, Eq)]
enum GameState {
    Lobby,
    Playing,
    AtCheckpoint { checkpoint_index: usize },
    Victory,
}

fn window_conf() -> Conf {
    Conf {
        window_title: "KaiserClimb - The Imperial Palace of Kaiserslautern".to_string(),
        window_width: SCREEN_WIDTH as i32,
        window_height: SCREEN_HEIGHT as i32,
        window_resizable: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut state = GameState::Lobby;
    let mut level = Level::build_kaiserpfalz();
    let quizzes = get_checkpoint_quizzes();

    // Initialize 4 players safely on the courtyard
    let slots = ["p1", "p2", "p3", "p4"];
    let mut players = Vec::new();
    for (i, &slot) in slots.iter().enumerate() {
        let spawn_x = 80.0 + (i as f32 * 60.0);
        players.push(Player::new(i, slot, spawn_x, SECTION_1_START_Y));
    }
    // TODO(multiplayer): For now, player 0 starts enabled so the game is
    // playable with just one phone (or keyboard-only). Update this once a
    // proper lobby "ready-up" flow is implemented.
    players[0].connected = true;

    // Start background network manager (connecting to relay or fallback)
    let net = match NetworkManager::start() {
        Ok(mgr) => Some(mgr),
        Err(e) => {
            eprintln!("Relay connection unavailable ({e}); running in local mode.");
            None
        }
    };

    // Also print every phone link in full, in case a QR code does not scan.
    if let Some(ref net_mgr) = net {
        println!("Phone controller links:");
        for slot in slots {
            if let Some(url) = net_mgr.slot_links.get(slot) {
                println!("  {slot}: {url}");
            }
        }
    }

    // Build QR code textures from raw image data produced by the network manager
    let qr_textures: HashMap<String, Texture2D> = if let Some(ref net_mgr) = net {
        net_mgr
            .qr_images
            .iter()
            .map(|(slot, qr_data)| {
                let tex = Texture2D::from_rgba8(
                    qr_data.width as u16,
                    qr_data.width as u16,
                    &qr_data.rgba,
                );
                tex.set_filter(macroquad::texture::FilterMode::Nearest);
                (slot.clone(), tex)
            })
            .collect()
    } else {
        HashMap::new()
    };

    let mut camera_y = SECTION_1_START_Y - SCREEN_HEIGHT * 0.6;
    let mut current_section = 1;
    let mut checkpoint_timer = 15.0;
    let mut game_time = 0.0;
    let mut phone_buttons = PhoneButtons::default();
    let mut prev_controls = [Controls::default(); MAX_PLAYERS];

    loop {
        let dt = get_frame_time().min(0.05); // Cap delta time to prevent physics tunneling
        game_time += dt;

        // 1. Process Network Events from Smartphones
        if let Some(ref net_mgr) = net {
            for event in net_mgr.poll_events() {
                match event {
                    NetworkEvent::Connected { slot } => {
                        if let Some(p) = players.iter_mut().find(|p| p.slot == slot) {
                            p.connected = true;
                            p.is_bot = false;
                            p.disconnect_timer = None;
                        }
                    }
                    NetworkEvent::Disconnected { slot } => {
                        if let Some(idx) = players.iter().position(|p| p.slot == slot) {
                            players[idx].connected = false;
                            players[idx].disconnect_timer = Some(5.0);
                            phone_buttons.release_all(idx);
                        }
                    }
                    NetworkEvent::StartGame => {
                        if state == GameState::Lobby {
                            state = GameState::Playing;
                        }
                    }
                    NetworkEvent::ButtonEdge { slot, button, down } => {
                        if let Some(idx) = players.iter().position(|p| p.slot == slot) {
                            phone_buttons.set(idx, button, down);
                            if down && matches!(state, GameState::AtCheckpoint { .. })
                                && let Some(answer) = input::quiz_answer_for_button(button) {
                                    players[idx].current_answer = Some(answer);
                                }
                        }
                    }
                }
            }
        }

        // 2. Player 2 can join on the PC keyboard (J/L/I/K/O)
        if !players[1].connected && !players[1].is_bot && input::keyboard_player2_pressed() {
            players[1].connected = true;
        }

        // 3. State Machine Logic
        match state {
            GameState::Lobby => {
                let links = net.as_ref().map(|n| &n.slot_links).cloned().unwrap_or_default();
                render::render_lobby(&players, &links, &qr_textures);

                // TODO(multiplayer): Currently starts with any number of players.
                // Add a minimum-player gate here once the lobby UI shows a
                // ready-up count (e.g., require at least 2 connected phones).
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    state = GameState::Playing;
                }
            }

            GameState::Playing => {
                // Gather every player's controls (phone + keyboard, or bot),
                // then apply them all in one place.
                let controls = gather_controls(&players, &level, &phone_buttons, current_section);
                interaction::update_playing(&mut players, &mut level, &controls, &prev_controls, dt);
                prev_controls = controls;
                bot::update_disconnect_timers(&mut players, dt);

                // Smooth camera following team upwards
                let active_ys: Vec<f32> = players
                    .iter()
                    .filter(|p| p.connected || p.is_bot)
                    .map(|p| p.y)
                    .collect();
                if !active_ys.is_empty() {
                    let avg_y = active_ys.iter().sum::<f32>() / active_ys.len() as f32;
                    let target_cam_y = (avg_y - SCREEN_HEIGHT * 0.55)
                        .clamp(0.0, WORLD_BOTTOM_Y - SCREEN_HEIGHT);
                    camera_y += (target_cam_y - camera_y) * 4.0 * dt;
                }

                // Check Section Progress and Checkpoint Triggers
                if current_section == 1 {
                    let team_at_gate = players
                        .iter()
                        .filter(|p| p.connected || p.is_bot)
                        .all(|p| p.y < CHECKPOINT_1_Y + 120.0);
                    if team_at_gate && level.mechanisms[0].is_open {
                        state = GameState::AtCheckpoint { checkpoint_index: 0 };
                        checkpoint_timer = 15.0;
                        current_section = 2;
                    }
                } else if current_section == 2 {
                    let team_at_gate = players
                        .iter()
                        .filter(|p| p.connected || p.is_bot)
                        .all(|p| p.y < CHECKPOINT_2_Y + 120.0);
                    if team_at_gate && level.mechanisms[1].is_open {
                        state = GameState::AtCheckpoint { checkpoint_index: 1 };
                        checkpoint_timer = 15.0;
                        current_section = 3;
                    }
                } else if current_section == 3 {
                    let team_at_summit = players
                        .iter()
                        .filter(|p| p.connected || p.is_bot)
                        .any(|p| p.y < CHECKPOINT_3_Y + 100.0);
                    if team_at_summit && level.mechanisms[2].is_open {
                        state = GameState::AtCheckpoint { checkpoint_index: 2 };
                        checkpoint_timer = 15.0;
                    }
                }

                // Render current game world
                render::render_world(&level, &players, camera_y, game_time, current_section);
            }

            GameState::AtCheckpoint { checkpoint_index } => {
                checkpoint_timer -= dt;
                let quiz = &quizzes[checkpoint_index];
                if let Some(answer) = input::keyboard_quiz_answer() {
                    players[0].current_answer = Some(answer);
                }

                render::render_world(&level, &players, camera_y, game_time, current_section);
                render::render_checkpoint_modal(quiz, checkpoint_timer, &players);

                // Auto-advance after 15s or when answer is confirmed
                if checkpoint_timer <= 0.0 || is_key_pressed(KeyCode::Enter) {
                    if checkpoint_index == 2 {
                        state = GameState::Victory;
                    } else {
                        state = GameState::Playing;
                    }
                }
            }

            GameState::Victory => {
                render::render_victory_screen();
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    // Reset game
                    state = GameState::Lobby;
                    level = Level::build_kaiserpfalz();
                    current_section = 1;
                    camera_y = SECTION_1_START_Y - SCREEN_HEIGHT * 0.6;
                    for (i, p) in players.iter_mut().enumerate() {
                        let spawn_x = 220.0 + (i as f32 * 140.0);
                        p.x = spawn_x;
                        p.y = SECTION_1_START_Y;
                        p.vx = 0.0;
                        p.vy = 0.0;
                        // The level is rebuilt, so drop every link into the old one.
                        p.last_safe_pos = (p.x, p.y);
                        p.carrying_object = None;
                        p.holding_switch = None;
                        p.detach_from_rope();
                    }
                    prev_controls = [Controls::default(); MAX_PLAYERS];
                }
            }
        }

        next_frame().await;
    }
}

/// Builds this frame's controls for every player. A connected player is
/// controlled by their phone and, for P1/P2, also by the PC keyboard; a bot
/// decides for a disconnected player; anyone else holds nothing.
fn gather_controls(
    players: &[Player],
    level: &Level,
    phone_buttons: &PhoneButtons,
    current_section: usize,
) -> [Controls; MAX_PLAYERS] {
    let mut controls = [Controls::default(); MAX_PLAYERS];
    for (i, p) in players.iter().enumerate().take(MAX_PLAYERS) {
        controls[i] = if p.is_bot {
            bot::bot_controls(players, level, current_section, i)
        } else if p.connected {
            phone_buttons.controls(i).merge(input::keyboard_controls(i))
        } else {
            Controls::default()
        };
    }
    controls
}
