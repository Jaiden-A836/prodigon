//! Sound: effects placed around the listener and a soundtrack that follows the
//! fight. Everything is synthesised; no audio files are shipped.

pub mod mixer;
pub mod music;
pub mod synth;

use std::{collections::HashMap, fs, io, path::Path, sync::Arc};

use bevy::{audio::AddAudioSource, prelude::*};
use prodigon_sim::{
    arena::Arena,
    base::{Base, Dummy},
    director::{Director, Mutator},
    enemy::{Attack, Body, Enemy, Nap, Role, Species},
    events::SimEvent,
    player::Player,
    region::Region,
    weapons::Frame,
};

use crate::{
    flow::{Screen, SettingsOrigin},
    render::monsters::{Kind, rig, voice_rate},
    settings::Settings,
};
use mixer::{Command, Inbox, Mixer, MixerStream};
use music::{Intensity, Music, Theme};
use synth::{RATE, render};

pub use synth::Sfx;

/// A request to play a sound at the listener.
#[derive(Message, Clone, Copy)]
pub struct Play(pub Sfx);

/// The prepared takes of every effect.
#[derive(Resource)]
struct Bank(HashMap<Sfx, Vec<Arc<[f32]>>>);

/// The way to the audio thread.
#[derive(Resource)]
struct Link(Inbox);

/// One sound waiting to start.
#[derive(Clone, Copy)]
struct Cue {
    sfx: Sfx,
    /// World position, or none for the player's own sounds.
    at: Option<Vec3>,
    gain: f32,
    rate: f32,
    delay: f32,
}

#[derive(Resource, Default)]
struct Cues(Vec<Cue>);

impl Cues {
    fn own(&mut self, sfx: Sfx, gain: f32) {
        self.push(sfx, None, gain);
    }

    fn at(&mut self, sfx: Sfx, at: Vec3, gain: f32) {
        self.push(sfx, Some(at), gain);
    }

    /// A monster's cry, pitched to its species.
    fn voice(&mut self, sfx: Sfx, species: Species, at: Vec3, gain: f32) {
        self.at(sfx, at, gain);
        if let Some(cue) = self.0.last_mut() {
            cue.rate *= voice_rate(species);
        }
    }

    /// Queues a sound with a slightly varied pitch.
    fn push(&mut self, sfx: Sfx, at: Option<Vec3>, gain: f32) {
        self.0.push(Cue {
            sfx,
            at,
            gain,
            rate: 0.95 + fastrand::f32() * 0.1,
            delay: 0.0,
        });
    }
}

/// Plays effects and the soundtrack.
pub struct SoundPlugin {
    pub enabled: bool,
}

impl Plugin for SoundPlugin {
    /// Registers synthesis and playback.
    fn build(&self, app: &mut App) {
        app.add_message::<Play>();
        if !self.enabled {
            return;
        }
        app.add_audio_source::<MixerStream>()
            .init_resource::<Cues>()
            .add_systems(Startup, start)
            .add_systems(
                Update,
                (from_events, requests, surroundings, send, direct).chain(),
            )
            .add_systems(OnEnter(Screen::GameOver), |mut cues: ResMut<Cues>| {
                cues.own(Sfx::Impact, 0.8);
            });
    }
}

/// Synthesizes every effect and opens the stream they are mixed into.
fn start(mut commands: Commands, mut streams: ResMut<Assets<MixerStream>>) {
    let bank = Sfx::all()
        .into_iter()
        .map(|sfx| {
            let takes = (0..sfx.takes())
                .map(|take| render(sfx, take).into())
                .collect();
            (sfx, takes)
        })
        .collect();
    commands.insert_resource(Bank(bank));
    let inbox = Inbox::default();
    commands.spawn(AudioPlayer(streams.add(MixerStream(inbox.clone()))));
    commands.insert_resource(Link(inbox));
}

/// Cues the sounds that go with each simulation event.
fn from_events(
    mut events: MessageReader<SimEvent>,
    mut cues: ResMut<Cues>,
    enemies: Query<&Enemy>,
    director: Res<Director>,
    mut kinds: Local<HashMap<Entity, Species>>,
) {
    // No bells under the silence mutator.
    let bells = director.mutator != Some(Mutator::Silence);
    for event in events.read() {
        match *event {
            SimEvent::Fired { frame } => cues.own(Sfx::Gun(frame), 0.85),
            SimEvent::Shot {
                frame, to, surface, ..
            } => {
                let chance = match frame {
                    Frame::Boiler => 0.15,
                    Frame::Lance => 1.0,
                    _ => 0.3,
                };
                if surface.is_some() && fastrand::f32() < chance {
                    cues.at(Sfx::Ricochet, to, 0.7);
                }
            }
            SimEvent::Arc { to, .. } => {
                if fastrand::f32() < 0.25 {
                    cues.at(Sfx::Ricochet, to, 0.5);
                }
            }
            SimEvent::EnemySpawned {
                entity,
                species,
                pos,
            } => {
                kinds.insert(entity, species);
                cues.at(Sfx::Teleport, pos, 0.8);
                if fastrand::f32() < 0.6 {
                    cues.voice(Sfx::Sight(rig(species)), species, pos, 0.9);
                    if let Some(cue) = cues.0.last_mut() {
                        cue.delay = 0.25 + fastrand::f32() * 0.4;
                    }
                }
            }
            SimEvent::EnemyHit {
                entity,
                species,
                pos,
                ..
            } => {
                cues.at(Sfx::Hit, pos, 1.0);
                if enemies.get(entity).is_ok_and(|e| e.flinch > 0.0) {
                    cues.voice(Sfx::Pain(rig(species)), species, pos, 0.8);
                }
            }
            SimEvent::EnemyKilled {
                entity,
                species,
                pos,
                gib,
                ..
            } => {
                kinds.remove(&entity);
                let fodder = species.role() == Role::Fodder;
                cues.own(Sfx::Kill, if fodder { 0.55 } else { 0.9 });
                if gib {
                    cues.at(Sfx::Gib, pos, 1.2);
                }
                cues.voice(Sfx::Die(rig(species)), species, pos, 1.1);
            }
            SimEvent::EnemyWindup { species, pos, .. } => {
                cues.voice(Sfx::Windup(rig(species)), species, pos, 1.0);
            }
            SimEvent::EnemyExecute { attack, pos, .. } => {
                let sfx = match attack {
                    Attack::Bite => Sfx::Bite,
                    Attack::Spit | Attack::Glob => Sfx::Spit,
                    Attack::Bolt
                    | Attack::Barrage
                    | Attack::Volley
                    | Attack::Spiral
                    | Attack::Sweep => Sfx::Cannon,
                    Attack::Snipe => Sfx::Gun(Frame::Lance),
                    Attack::Lunge | Attack::Hook => Sfx::Slash,
                    Attack::Shockwave | Attack::Slam | Attack::Charge | Attack::Leap => Sfx::Slam,
                    Attack::Rain | Attack::Flood => Sfx::Explosion,
                    Attack::Summon => Sfx::Rise,
                    Attack::Burst => Sfx::Explosion,
                    Attack::Raise => Sfx::Rise,
                    Attack::Hatch => Sfx::Gib,
                };
                cues.at(sfx, pos, 1.1);
            }
            SimEvent::Hooked { from } => cues.at(Sfx::Shove, from, 1.2),
            SimEvent::Raised { pos, .. } => cues.at(Sfx::Teleport, pos, 1.0),
            SimEvent::RoomSealed => {
                cues.own(Sfx::Gate, 1.0);
                if bells {
                    cues.own(Sfx::Alarm, 0.5);
                }
            }
            SimEvent::RoomCleared => cues.own(Sfx::Clunk, 1.0),
            SimEvent::ObjectiveStep => cues.own(Sfx::Chime, 0.9),
            SimEvent::ObjectiveComplete => {
                cues.own(Sfx::Clear, 1.0);
                if bells {
                    cues.own(Sfx::Alarm, 0.8);
                }
            }
            SimEvent::Extracted => cues.own(Sfx::Clear, 1.0),
            SimEvent::GateEntered => cues.own(Sfx::Clear, 0.8),
            SimEvent::Said { .. } => cues.own(Sfx::Click, 0.5),
            SimEvent::Arrived => cues.own(Sfx::Chime, 1.0),
            SimEvent::PlatingHit => cues.own(Sfx::PlatingHit, 0.8),
            SimEvent::HealthHit => cues.own(Sfx::HealthHit, 0.9),
            SimEvent::PlatingRegenStarted => cues.own(Sfx::RegenStart, 0.7),
            SimEvent::PlatingRegenComplete => cues.own(Sfx::Chime, 0.7),
            SimEvent::Healed { burst: true, .. } => cues.own(Sfx::Burst, 0.8),
            SimEvent::Healed { burst: false, .. } => cues.own(Sfx::Heal, 0.45),
            SimEvent::Melee { hit } => cues.own(if hit { Sfx::Bash } else { Sfx::Swing }, 0.9),
            SimEvent::GrenadeThrown => cues.own(Sfx::Throw, 0.8),
            SimEvent::BoltCaught => cues.own(Sfx::Bounce, 0.8),
            SimEvent::GrenadeBounced { pos } => cues.at(Sfx::Bounce, pos, 0.8),
            SimEvent::Explosion { pos } => cues.at(Sfx::Explosion, pos, 2.2),
            SimEvent::Ridden { pos, .. } => cues.at(Sfx::Shove, pos, 1.4),
            SimEvent::Reaction { pos, .. } => cues.at(Sfx::Gun(Frame::Bellows), pos, 1.4),
            SimEvent::Burst { kind, pos } => {
                use prodigon_sim::weapons::Nade;
                let sfx = match kind {
                    Nade::Bell => Sfx::Gun(Frame::Toll),
                    Nade::Cold | Nade::Ward => Sfx::Gun(Frame::Bellows),
                    Nade::Web | Nade::Blink => Sfx::Gun(Frame::ArcCoil),
                    Nade::Slag => Sfx::Gun(Frame::Mortar),
                    _ => Sfx::Explosion,
                };
                cues.at(sfx, pos, 1.6);
            }
            SimEvent::BarrelShoved { pos } => cues.at(Sfx::Shove, pos, 1.0),
            SimEvent::SectorStarted { .. } => {
                kinds.clear();
                cues.own(Sfx::Alarm, 0.7);
            }
            SimEvent::SectorCleared => cues.own(Sfx::Clear, 0.9),
            SimEvent::GateOpened { .. } => cues.own(Sfx::Gate, 0.9),
            SimEvent::Jumped => cues.own(Sfx::Jump, 0.6),
            SimEvent::Landed { speed } => cues.own(Sfx::Land, (speed / 14.0).min(1.0)),
            SimEvent::Slid => cues.own(Sfx::Slide, 0.8),
            SimEvent::Splash { pos } => cues.at(Sfx::Splash, pos, 1.0),
            SimEvent::WeaponSwitched => cues.own(Sfx::Click, 0.8),
            SimEvent::PlayerDied => cues.own(Sfx::Death, 1.0),
            SimEvent::PropWorked { pos, .. } => cues.at(Sfx::Clunk, pos, 1.0),
            SimEvent::CorpseGibbed { pos, .. } => cues.at(Sfx::Gib, pos, 1.0),
            SimEvent::PartLost { pos, .. } | SimEvent::Slammed { pos } => {
                cues.at(Sfx::Gib, pos, 0.7)
            }
            SimEvent::DoorMoved { pos } => cues.at(Sfx::Door, pos, 1.2),
            SimEvent::DoorStopped { pos } => cues.at(Sfx::Clunk, pos, 1.1),
            SimEvent::PadThrew { pos } => cues.at(Sfx::Gate, pos, 0.7),
            SimEvent::StageCleared => cues.own(Sfx::Chime, 1.0),
            SimEvent::Recalled => cues.own(Sfx::Gate, 1.0),
            SimEvent::SideDone { .. } | SimEvent::Surprised { .. } => cues.own(Sfx::Chime, 0.8),
            SimEvent::KeyTaken => {
                cues.own(Sfx::Chime, 1.0);
                cues.own(Sfx::Gate, 0.6);
            }
            SimEvent::IronFound { .. } => {
                cues.own(Sfx::Click, 1.0);
                cues.own(Sfx::Chime, 0.5);
            }
            SimEvent::StationUsed(_) => cues.own(Sfx::Clunk, 0.8),
            SimEvent::Hurt { .. } => {}
        }
    }
}

fn requests(mut requests: MessageReader<Play>, mut cues: ResMut<Cues>) {
    for &Play(sfx) in requests.read() {
        cues.own(sfx, 0.9);
    }
}

#[derive(Default)]
struct Pacing {
    walked: f32,
    heart: f32,
    ambience: f32,
    growl: f32,
}

/// Footsteps, heartbeat, stray noises of the facility and monsters breathing.
fn surroundings(
    time: Res<Time>,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    player: Res<Player>,
    // The range's targets are not alive enough to snarl.
    enemies: Query<(&Enemy, &Body), Without<Dummy>>,
    mut cues: ResMut<Cues>,
    mut pacing: Local<Pacing>,
) {
    let dt = time.delta_secs();
    let playing = *state.get() == Screen::InGame;
    if playing && player.grounded && player.slide <= 0.0 {
        pacing.walked += player.velocity.xz().length() * dt;
        if pacing.walked > 2.3 {
            pacing.walked = 0.0;
            cues.own(Sfx::Step, 0.55);
        }
    }
    pacing.heart -= dt;
    if playing && player.alive() && player.vitals.health < 35.0 && pacing.heart <= 0.0 {
        pacing.heart = 0.55 + player.vitals.health / 70.0;
        cues.own(Sfx::Heartbeat, 0.9);
    }
    pacing.ambience -= dt;
    let paused = theme_for(*state.get(), origin.0, false, false) == Theme::Paused;
    if pacing.ambience <= 0.0 && !paused {
        pacing.ambience = 2.5 + fastrand::f32() * 6.0;
        let sfx = [Sfx::Drip, Sfx::Drip, Sfx::Groan, Sfx::Hiss, Sfx::Clunk][fastrand::usize(..5)];
        let angle = fastrand::f32() * std::f32::consts::TAU;
        let far = 5.0 + fastrand::f32() * 9.0;
        let at = player.pos + Vec3::new(angle.cos() * far, 2.0, angle.sin() * far);
        cues.at(sfx, at, 0.6);
    }
    pacing.growl -= dt;
    if playing && pacing.growl <= 0.0 {
        pacing.growl = 1.2 + fastrand::f32() * 2.6;
        let near: Vec<_> = enemies
            .iter()
            .filter(|(e, b)| {
                !e.dead
                    && !matches!(e.nap, Some(Nap::Asleep | Nap::Due(_)))
                    && b.pos.distance(player.pos) < 24.0
            })
            .collect();
        if !near.is_empty() {
            let (enemy, body) = near[fastrand::usize(..near.len())];
            let species = enemy.species;
            cues.voice(Sfx::Sight(rig(species)), species, body.center(), 0.45);
        }
    }
}

/// Loudness of each ear for a sound at a distance and bearing.
fn place(at: Option<Vec3>, player: &Player) -> (f32, f32) {
    let Some(at) = at else {
        return (1.0, 1.0);
    };
    let to = at - player.eye();
    let gain = 1.0 / (1.0 + (to.length() / 11.0).powf(1.6));
    let right = Vec3::new(player.yaw.cos(), 0.0, -player.yaw.sin());
    let pan = to.normalize_or_zero().dot(right) * 0.75;
    (
        gain * (1.0 - pan).sqrt() * 1.15,
        gain * (1.0 + pan).sqrt() * 1.15,
    )
}

/// Hands the due cues to the mixer.
fn send(
    time: Res<Time>,
    bank: Res<Bank>,
    link: Res<Link>,
    player: Res<Player>,
    settings: Res<Settings>,
    mut cues: ResMut<Cues>,
    mut last_volume: Local<(f32, f32)>,
) {
    let Ok(mut inbox) = link.0.lock() else {
        return;
    };
    let volume = (settings.sfx_volume(), settings.music_volume());
    if volume != *last_volume {
        *last_volume = volume;
        inbox.push(Command::Volume {
            effects: volume.0,
            music: volume.1,
        });
    }
    let dt = time.delta_secs();
    mixer::trim(&mut inbox);
    // Identical sounds starting together would only add loudness, so only the
    // loudest of each is played.
    let mut due: Vec<(Sfx, f32, f32, f32)> = Vec::new();
    cues.0.retain_mut(|cue| {
        cue.delay -= dt;
        if cue.delay > 0.0 {
            return true;
        }
        let (left, right) = place(cue.at, &player);
        keep_loudest(
            &mut due,
            (cue.sfx, left * cue.gain, right * cue.gain, cue.rate),
        );
        false
    });
    for (sfx, left, right, rate) in due {
        if let Some(takes) = bank.0.get(&sfx)
            && !takes.is_empty()
        {
            inbox.push(Command::Play {
                data: takes[fastrand::usize(..takes.len())].clone(),
                left,
                right,
                rate,
            });
        }
    }
}

/// Adds a sound as (effect, left, right, rate), unless the same effect is
/// already due at least as loud.
fn keep_loudest(due: &mut Vec<(Sfx, f32, f32, f32)>, new: (Sfx, f32, f32, f32)) {
    match due.iter_mut().find(|old| old.0 == new.0) {
        Some(old) if new.1 + new.2 > old.1 + old.2 => *old = new,
        Some(_) => {}
        None => due.push(new),
    }
}

/// How hard the film's battle music drives at a moment.
fn film_intensity(t: f32) -> Intensity {
    match t {
        ..48.0 => Intensity::Combat,
        ..72.0 => Intensity::Alert,
        _ => Intensity::Frenzy,
    }
}

/// The piece that belongs to a screen; Settings keeps that of its origin.
fn theme_for(screen: Screen, origin: Screen, cleared: bool, home: bool) -> Theme {
    let at_home = matches!(screen, Screen::InGame | Screen::Station | Screen::Paused)
        || (matches!(screen, Screen::Settings | Screen::Saves) && origin != Screen::MainMenu);
    if home && at_home {
        return Theme::Base;
    }
    match screen {
        Screen::MainMenu => Theme::Menu,
        Screen::Intro => Theme::Intro,
        Screen::InGame if cleared => Theme::Cleared,
        Screen::InGame => Theme::Battle,
        Screen::Debrief => Theme::Cleared,
        Screen::Paused | Screen::Station => Theme::Paused,
        Screen::Settings | Screen::Saves if origin == Screen::MainMenu => Theme::Menu,
        Screen::Settings | Screen::Saves => Theme::Paused,
        Screen::GameOver => Theme::Death,
    }
}

/// Tells the soundtrack which piece to play and how dangerous things are.
fn direct(
    time: Res<Time>,
    state: Res<State<Screen>>,
    origin: Res<SettingsOrigin>,
    director: Res<Director>,
    arena: Res<Arena>,
    player: Res<Player>,
    enemies: Query<(&Enemy, &Body)>,
    link: Res<Link>,
    base: Option<Res<Base>>,
    film: Res<crate::intro::IntroClock>,
    mut told: Local<Option<(Theme, Intensity, i32)>>,
    mut refresh: Local<f32>,
) {
    *refresh -= time.delta_secs();
    let mut theme = theme_for(*state.get(), origin.0, director.cleared, base.is_some());
    // The film turns to battle music once its fighting starts.
    if theme == Theme::Intro && (35.0..82.0).contains(&film.t) {
        theme = Theme::Battle;
    }
    let intensity = if theme != Theme::Battle {
        Intensity::Calm
    } else if *state.get() == Screen::Intro {
        // The film has no fight of its own to measure.
        film_intensity(film.t)
    } else {
        let mut alive = 0;
        let mut close = 0;
        let mut anchor = false;
        for (enemy, body) in &enemies {
            if enemy.dead || enemy.nap.is_some() {
                continue;
            }
            alive += 1;
            anchor |= enemy.role == Role::Anchor;
            close += u32::from(body.pos.distance(player.pos) < 14.0);
        }
        if alive == 0 {
            Intensity::Calm
        } else if close >= 6 || (anchor && alive >= 3) {
            Intensity::Frenzy
        } else if close > 0 || alive >= 4 || player.vitals.undamaged < 3.0 {
            Intensity::Combat
        } else {
            Intensity::Alert
        }
    };
    // Each region has its own key; arena runs change it by sector.
    let key = match Region::ALL.into_iter().find(|r| r.name() == arena.name) {
        Some(Region::Foundry) => 0,
        Some(Region::Pumpworks) => -3,
        Some(Region::ColdStore) => 5,
        Some(Region::Undercroft) => -5,
        Some(Region::Cathedral) => -7,
        Some(Region::AshFields) => 2,
        Some(Region::Hospital) => -3,
        None => [0, -2, 3, -4][(director.sector.max(1) as usize - 1) % 4],
    };
    if (*told != Some((theme, intensity, key)) || *refresh <= 0.0)
        && let Ok(mut inbox) = link.0.lock()
    {
        *told = Some((theme, intensity, key));
        *refresh = 1.0;
        inbox.push(Command::Score {
            theme,
            intensity,
            key,
        });
    }
}

/// Writes interleaved samples as a 16 bit WAV file.
fn write_wav(path: &Path, channels: u16, samples: &[f32]) -> io::Result<()> {
    let data = samples.len() as u32 * 2;
    let block = channels * 2;
    let mut bytes = Vec::with_capacity(data as usize + 44);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * u32::from(block)).to_le_bytes());
    bytes.extend_from_slice(&block.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for &sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * 32767.0) as i16;
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    fs::write(path, bytes)
}

/// Renders the effects, the score and a mixed skirmish to files, without
/// opening an audio device.
pub fn preview(dir: &Path) -> io::Result<()> {
    let effects = dir.join("sfx");
    fs::create_dir_all(&effects)?;
    for sfx in Sfx::all() {
        let name = format!("{sfx:?}").replace(['(', ')'], "_");
        write_wav(&effects.join(format!("{name}.wav")), 1, &render(sfx, 0))?;
    }

    let mut music = Music::new(7);
    let mut score = Vec::new();
    for (intensity, seconds) in [
        (Intensity::Calm, 12.0),
        (Intensity::Alert, 9.0),
        (Intensity::Combat, 18.0),
        (Intensity::Frenzy, 14.0),
        (Intensity::Calm, 20.0),
    ] {
        music.direct(Theme::Battle, intensity, 0);
        for _ in 0..(seconds * RATE as f32) as usize {
            let (left, right) = music.frame();
            score.extend([left, right]);
        }
    }
    write_wav(&dir.join("music.wav"), 2, &score)?;

    for theme in Theme::ALL.into_iter().filter(|&t| t != Theme::Battle) {
        let mut music = Music::new(7);
        music.direct(theme, Intensity::Calm, 0);
        let mut piece = Vec::new();
        for _ in 0..(30.0 * RATE as f32) as usize {
            let (left, right) = music.frame();
            piece.extend([left, right]);
        }
        let name = format!("music-{theme:?}.wav").to_lowercase();
        write_wav(&dir.join(name), 2, &piece)?;
    }

    let inbox = Inbox::default();
    let mut mixer = Mixer::new(inbox.clone());
    let clip = |sfx| -> Arc<[f32]> { render(sfx, 0).into() };
    let script = [
        (0.0, Sfx::Alarm),
        (0.8, Sfx::Teleport),
        (1.2, Sfx::Sight(Kind::Gnasher)),
        (2.4, Sfx::Gun(Frame::Riveter)),
        (2.52, Sfx::Gun(Frame::Riveter)),
        (2.55, Sfx::Hit),
        (2.66, Sfx::Gun(Frame::Riveter)),
        (2.7, Sfx::Pain(Kind::Gnasher)),
        (2.8, Sfx::Gun(Frame::Riveter)),
        (2.85, Sfx::Die(Kind::Gnasher)),
        (3.6, Sfx::Gun(Frame::Boiler)),
        (3.65, Sfx::Gib),
        (4.8, Sfx::Windup(Kind::Hulk)),
        (6.1, Sfx::Slam),
        (6.3, Sfx::PlatingHit),
        (7.2, Sfx::Gun(Frame::Lance)),
        (8.0, Sfx::Throw),
        (8.9, Sfx::Explosion),
        (9.4, Sfx::Die(Kind::Hulk)),
        (11.5, Sfx::Clear),
    ];
    if let Ok(mut queue) = inbox.lock() {
        queue.push(Command::Volume {
            effects: 0.8,
            music: 0.55,
        });
        queue.push(Command::Score {
            theme: Theme::Battle,
            intensity: Intensity::Combat,
            key: 0,
        });
    }
    let mut fight = Vec::new();
    let mut next = 0;
    for frame in 0..(14.0 * RATE as f32) as usize {
        let now = frame as f32 / RATE as f32;
        while next < script.len() && script[next].0 <= now {
            if let Ok(mut queue) = inbox.lock() {
                queue.push(Command::Play {
                    data: clip(script[next].1),
                    left: 1.0,
                    right: 1.0,
                    rate: 1.0,
                });
            }
            next += 1;
        }
        let (left, right) = mixer.frame();
        fight.extend([left, right]);
    }
    write_wav(&dir.join("fight.wav"), 2, &fight)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loudest_of_one_effect_is_the_one_played() {
        let mut due = Vec::new();
        keep_loudest(&mut due, (Sfx::Slam, 0.1, 0.1, 1.0));
        keep_loudest(&mut due, (Sfx::Slam, 0.6, 0.4, 1.0));
        keep_loudest(&mut due, (Sfx::Slam, 0.2, 0.2, 1.0));
        keep_loudest(&mut due, (Sfx::Gib, 0.1, 0.1, 1.0));
        assert_eq!(due, [(Sfx::Slam, 0.6, 0.4, 1.0), (Sfx::Gib, 0.1, 0.1, 1.0)]);
    }
}
