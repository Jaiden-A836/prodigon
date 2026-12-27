//! Plays the real game from a command file, for checking it without touching
//! the person's mouse, keyboard or screen. There is no window and no sound.
//!
//! Each line appended to `<dir>/commands` is run in order:
//! `key W 60` (hold for 60 frames), `mouse left 10`, `look DX DY`,
//! `click X Y`, `wait N`, `face X Z`, `warp X Z`, `prop KIND`, `aim`,
//! `shot NAME`, `state`,
//! `quit`.

use std::{collections::VecDeque, fmt::Write as _, path::PathBuf};

use bevy::{
    input::{
        ButtonState, InputSystems,
        keyboard::{Key, KeyboardInput},
        mouse::{MouseButtonInput, MouseMotion},
    },
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
};
use bevy_egui::{EguiInput, EguiPreUpdateSet, egui};
use prodigon_sim::{
    arena::{Arena, Block, BlockKind},
    enemy::{Body, Enemy},
    mission::Mission,
    player::Player,
    props::Prop,
};

use crate::{controls::Look, flow::Screen, render::OffscreenOutput};

/// Present while the game is being driven.
#[derive(Resource)]
pub struct Driven {
    pub dir: PathBuf,
}

#[derive(Default)]
struct Queue {
    read: usize,
    lines: VecDeque<String>,
    wait: u32,
    keys: Vec<(KeyCode, u32)>,
    buttons: Vec<(MouseButton, u32)>,
    /// A click in progress: where, and whether the button has gone down.
    click: Option<(Vec2, bool)>,
}

pub struct DrivePlugin;

impl Plugin for DrivePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, drive.before(InputSystems))
            .add_systems(
                PreUpdate,
                pointer
                    .after(EguiPreUpdateSet::ProcessInput)
                    .before(EguiPreUpdateSet::BeginPass),
            )
            .init_resource::<Pointer>();
    }
}

/// What the interface should see of the mouse this frame.
#[derive(Resource, Default)]
struct Pointer(Vec<egui::Event>);

fn pointer(mut pointer: ResMut<Pointer>, mut inputs: Query<&mut EguiInput>) {
    for mut input in &mut inputs {
        input.0.events.append(&mut pointer.0);
    }
}

fn key_code(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    Some(match name {
        "W" => KeyW,
        "A" => KeyA,
        "S" => KeyS,
        "D" => KeyD,
        "E" => KeyE,
        "F" => KeyF,
        "G" => KeyG,
        "Q" => KeyQ,
        "R" => KeyR,
        "C" => KeyC,
        "V" => KeyV,
        "Space" => Space,
        "Shift" => ShiftLeft,
        "Ctrl" => ControlLeft,
        "Escape" => Escape,
        "Enter" => Enter,
        "Tab" => Tab,
        "1" => Digit1,
        "2" => Digit2,
        "3" => Digit3,
        "4" => Digit4,
        _ => return None,
    })
}

fn drive(world: &mut World, mut queue: Local<Queue>) {
    let dir = world.resource::<Driven>().dir.clone();
    // There is no window to name.
    let window = Entity::PLACEHOLDER;
    let key = |world: &mut World, code, state| {
        world.write_message(KeyboardInput {
            key_code: code,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window,
        });
    };
    let button = |world: &mut World, button, state| {
        world.write_message(MouseButtonInput {
            button,
            state,
            window,
        });
    };

    // Let go of anything whose time is up.
    for (code, frames) in &mut queue.keys {
        *frames -= 1;
        if *frames == 0 {
            key(world, *code, ButtonState::Released);
        }
    }
    queue.keys.retain(|k| k.1 > 0);
    for (which, frames) in &mut queue.buttons {
        *frames -= 1;
        if *frames == 0 {
            button(world, *which, ButtonState::Released);
        }
    }
    queue.buttons.retain(|b| b.1 > 0);

    if let Some((at, down)) = queue.click {
        let at = egui::pos2(at.x, at.y);
        world.resource_mut::<Pointer>().0.extend([
            egui::Event::PointerMoved(at),
            egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed: !down,
                modifiers: egui::Modifiers::NONE,
            },
        ]);
        queue.click = (!down).then_some((Vec2::new(at.x, at.y), true));
        return;
    }

    let text = std::fs::read_to_string(dir.join("commands")).unwrap_or_default();
    let complete = text.rfind('\n').map_or("", |end| &text[..end]);
    let fresh: Vec<String> = complete.lines().skip(queue.read).map(Into::into).collect();
    queue.read += fresh.len();
    queue.lines.extend(fresh);

    if queue.wait > 0 {
        queue.wait -= 1;
        return;
    }
    let Some(line) = queue.lines.pop_front() else {
        return;
    };
    let words: Vec<&str> = line.split_whitespace().collect();
    let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok());
    match words.first().copied() {
        Some("key") => {
            if let Some(code) = words.get(1).and_then(|w| key_code(w)) {
                key(world, code, ButtonState::Pressed);
                queue
                    .keys
                    .push((code, number(2).unwrap_or(2.0).max(1.0) as u32));
            }
        }
        Some("mouse") => {
            let which = match words.get(1) {
                Some(&"right") => MouseButton::Right,
                _ => MouseButton::Left,
            };
            button(world, which, ButtonState::Pressed);
            queue
                .buttons
                .push((which, number(2).unwrap_or(2.0).max(1.0) as u32));
        }
        Some("look") => {
            let delta = Vec2::new(number(1).unwrap_or(0.0), number(2).unwrap_or(0.0));
            world.write_message(MouseMotion { delta });
        }
        Some("click") => {
            if let (Some(x), Some(y)) = (number(1), number(2)) {
                queue.click = Some((Vec2::new(x, y), false));
            }
        }
        Some("wait") => queue.wait = number(1).unwrap_or(1.0) as u32,
        Some("face") => {
            if let (Some(x), Some(z)) = (number(1), number(2)) {
                let from = world.resource::<Player>().pos;
                face(world, Vec3::new(x, from.y + 1.5, z));
            }
        }
        Some("aim") => aim(world),
        // Puts the player within sight of the nearest enemy, wherever it is.
        Some("near") => near(world),
        // Stands the player a few steps from a kind of prop, to look at it.
        Some("prop") => {
            let wanted = words.get(1).copied().unwrap_or_default();
            let found = world
                .query::<&Prop>()
                .iter(world)
                .find(|p| format!("{:?}", p.kind).eq_ignore_ascii_case(wanted))
                .map(|p| p.pos);
            if let Some(target) = found {
                let arena = world.resource::<Arena>();
                let at = (0..8u8)
                    .map(|turn| {
                        let angle = f32::from(turn) * std::f32::consts::FRAC_PI_4;
                        let mut at = target + Quat::from_rotation_y(angle) * Vec3::X * 3.5;
                        at.y = arena.floor_at(at.with_y(target.y + 0.5));
                        at
                    })
                    .find(|&at| arena.tile(at).open())
                    .unwrap_or(target);
                let mut player = world.resource_mut::<Player>();
                player.pos = at;
                player.previous_pos = at;
                player.velocity = Vec3::ZERO;
                face(world, target);
            }
        }
        // Puts the player somewhere, to look at a particular thing.
        Some("warp") => {
            if let (Some(x), Some(z)) = (number(1), number(2)) {
                let at = Vec3::new(x, 4.0, z);
                let floor = world.resource::<Arena>().floor_at(at);
                let mut player = world.resource_mut::<Player>();
                player.pos = Vec3::new(x, floor, z);
                player.previous_pos = player.pos;
                player.velocity = Vec3::ZERO;
            }
        }
        // Stands the player a few steps from the mission's key, or from the
        // door it opens.
        Some("seek") => {
            let arena = world.resource::<Arena>();
            let found = if words.get(1) == Some(&"door") {
                arena.doors.iter().find(|d| d.keyed).map(|d| {
                    let middle = (d.block.min + d.block.max) / 2.0;
                    let foot = Vec3::new(middle.x, d.block.min.y, middle.z);
                    (foot, arena.rooms[d.room].center())
                })
            } else {
                arena
                    .key_room
                    .zip(world.get_resource::<Mission>().and_then(|m| m.key))
                    .map(|(room, key)| (key, arena.rooms[room].center()))
            };
            if let Some((target, from)) = found {
                // The first spot round the target with a clear view of it.
                let toward = (from - target).with_y(0.0).normalize_or(Vec3::X);
                let eye = Vec3::Y * 1.6;
                let at = [4.5, 3.0, 2.0]
                    .into_iter()
                    .flat_map(|far| (0..8u8).map(move |turn| (far, f32::from(turn))))
                    .map(|(far, turn)| {
                        let angle = turn * std::f32::consts::FRAC_PI_4;
                        let mut at = target + Quat::from_rotation_y(angle) * toward * far;
                        at.y = arena.floor_at(at.with_y(target.y + 0.5));
                        at
                    })
                    .find(|&at| {
                        arena.tile(at).open()
                            && arena.line_of_sight(at + eye, target.lerp(at, 0.3) + eye)
                    })
                    .unwrap_or(target);
                let mut player = world.resource_mut::<Player>();
                player.pos = at;
                player.previous_pos = at;
                player.velocity = Vec3::ZERO;
                face(world, target + Vec3::Y * 1.3);
            }
        }
        // Stands the player at the far side of a mission's room, looking across it.
        Some("room") => {
            let arena = world.resource::<Arena>();
            let index = number(1).unwrap_or(0.0) as usize;
            if let Some(room) = arena.rooms.get(index) {
                let centre = room.center();
                // A spawn spot is known to be clear; take the farthest one.
                let at = room
                    .spawns
                    .iter()
                    .copied()
                    .max_by(|a, b| a.distance(centre).total_cmp(&b.distance(centre)))
                    .unwrap_or(centre);
                info!("drive: {} {:?} floor {}", room.name, room.kind, room.floor);
                let mut player = world.resource_mut::<Player>();
                player.pos = at;
                player.previous_pos = at;
                player.velocity = Vec3::ZERO;
                face(world, centre + Vec3::Y * 1.5);
            }
        }
        // Stands the player under the first walkway, looking along it.
        Some("deck") => {
            let arena = world.resource::<Arena>();
            let wide = |b: &&Block| b.kind == BlockKind::Deck && b.max.x - b.min.x > 3.0;
            let deck = arena
                .blocks
                .iter()
                .filter(wide)
                .nth(number(1).unwrap_or(0.0) as usize);
            if let Some(deck) = deck.copied() {
                let mid = (deck.min + deck.max) / 2.0;
                let beside = Vec3::new(mid.x + 4.0, mid.y, deck.max.z + 9.0);
                let at = beside.with_y(arena.floor_at(beside.with_y(deck.min.y - 1.0)));
                let mut player = world.resource_mut::<Player>();
                player.pos = at;
                player.previous_pos = at;
                player.velocity = Vec3::ZERO;
                face(world, mid);
            }
        }
        Some("shot") => {
            let name = words.get(1).copied().unwrap_or("shot");
            let output = world.resource::<OffscreenOutput>().0.clone();
            world
                .commands()
                .spawn(Screenshot::image(output))
                .observe(save_to_disk(dir.join(format!("{name}.png"))));
        }
        Some("state") => report(world, &dir),
        Some("quit") => {
            world.write_message(AppExit::Success);
        }
        _ => warn!("drive: unknown command {line}"),
    }
}

/// Stands the player a few metres from the closest enemy, facing it.
fn near(world: &mut World) {
    let from = world.resource::<Player>().pos;
    let mut enemies = world.query::<(&Enemy, &Body)>();
    let Some(target) = enemies
        .iter(world)
        .filter(|(enemy, _)| !enemy.dead)
        .map(|(_, body)| body.center())
        .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
    else {
        return;
    };
    let arena = world.resource::<Arena>();
    let spot = (0..16)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::TAU / 16.0;
            let mut at = target + Vec3::new(angle.cos(), 0.0, angle.sin()) * 5.0;
            at.y = arena.floor_at(at);
            at
        })
        .find(|&at| arena.line_of_sight(at + Vec3::Y * 1.6, target));
    let Some(spot) = spot else {
        return;
    };
    let mut player = world.resource_mut::<Player>();
    player.pos = spot;
    player.previous_pos = spot;
    player.velocity = Vec3::ZERO;
    face(world, target);
}

/// Turns the view toward a point.
fn face(world: &mut World, at: Vec3) {
    let player = world.resource::<Player>();
    let to = at - (player.pos + Vec3::Y * 1.6);
    let mut look = world.resource_mut::<Look>();
    look.yaw = (-to.x).atan2(-to.z).rem_euclid(std::f32::consts::TAU);
    look.pitch = to.y.atan2(to.xz().length());
}

/// Turns toward the nearest enemy in sight.
fn aim(world: &mut World) {
    let from = world.resource::<Player>().pos + Vec3::Y * 1.6;
    let enemies: Vec<Vec3> = world
        .query::<(&Enemy, &Body)>()
        .iter(world)
        .filter(|(e, _)| !e.dead)
        .map(|(_, b)| b.pos + Vec3::Y * 0.9)
        .collect();
    let arena = world.resource::<Arena>();
    let seen = enemies
        .into_iter()
        .filter(|at| {
            Dir3::new_and_length(*at - from)
                .is_ok_and(|(dir, length)| arena.raycast(from, dir, length).is_none())
        })
        .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)));
    if let Some(at) = seen {
        face(world, at);
    }
}

/// Writes what a player would know, and a little more, to `<dir>/state`.
fn report(world: &mut World, dir: &std::path::Path) {
    let mut out = String::new();
    let screen = *world.resource::<State<Screen>>().get();
    let player = world.resource::<Player>();
    let (pos, health) = (player.pos, player.vitals.health);
    let yaw = world.resource::<Look>().yaw;
    let arena = world.resource::<Arena>().name;
    let _ = writeln!(
        out,
        "screen {screen:?}\narena {arena}\nplayer {:.1} {:.1} {:.1} yaw {yaw:.2} health {health:.0}",
        pos.x, pos.y, pos.z
    );
    for (enemy, body) in world.query::<(&Enemy, &Body)>().iter(world) {
        let _ = writeln!(
            out,
            "enemy {:?} {:.1} {:.1} {:.1} dist {:.1} {:?}",
            enemy.species,
            body.pos.x,
            body.pos.y,
            body.pos.z,
            body.pos.distance(pos),
            enemy.state
        );
    }
    let _ = std::fs::write(dir.join("state"), out);
}
