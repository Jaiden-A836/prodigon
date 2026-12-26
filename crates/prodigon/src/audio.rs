//! Every sound is synthesised at startup; no audio files are shipped.

use std::collections::HashMap;

use bevy::{
    audio::{AudioSink, AudioSinkPlayback, Volume},
    prelude::*,
};
use fundsp::prelude32::*;
use prodigon_sim::{enemy::Role, events::SimEvent, weapons::Weapon};

use crate::{flow::Screen, settings::Settings};

const RATE: f64 = 32_000.0;

/// Every sound effect in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    Riveter,
    Boiler,
    Lance,
    Hit,
    Kill,
    PlatingHit,
    HealthHit,
    RegenStart,
    Chime,
    Heal,
    Burst,
    Swing,
    Bash,
    Throw,
    Explosion,
    FodderWindup,
    DuelistWindup,
    AnchorWindup,
    Strike,
    Hover,
    Click,
    Impact,
    Slam,
    Clunk,
    Alarm,
    Hiss,
    Breath,
    Groan,
    Rise,
    Clear,
    Gate,
    Slide,
    Jump,
}

/// A one-shot request to play a sound.
#[derive(Message, Clone, Copy)]
pub struct Play(pub Sfx);

#[derive(Resource)]
struct Bank(HashMap<Sfx, Handle<AudioSource>>);

/// The looping industrial hum.
#[derive(Component)]
struct Hum;

/// Plays effects and the ambient hum.
pub struct SoundPlugin {
    pub enabled: bool,
}

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Play>();
        if self.enabled {
            app.add_systems(Startup, build_bank)
                .add_systems(Update, (from_events, play, hum).chain())
                .add_systems(
                    OnEnter(Screen::GameOver),
                    |mut play: MessageWriter<Play>| {
                        play.write(Play(Sfx::Impact));
                    },
                );
        }
    }
}

/// Renders a synthesized sound into a playable clip.
fn wave(duration: f64, mut node: impl AudioUnit) -> AudioSource {
    let mut wave = Wave::render(RATE, duration, &mut node);
    let peak = wave.amplitude();
    if peak > 1.0 {
        wave.amplify(1.0 / peak);
    }
    let mut bytes = Vec::new();
    // Writing into memory cannot fail.
    let _ = wave.write_wav16(&mut bytes);
    AudioSource {
        bytes: bytes.into(),
    }
}

/// Exponential decay envelope.
fn decay(rate: f32) -> An<impl AudioNode<Inputs = U0, Outputs = U1>> {
    envelope(move |t: f32| (-t * rate).exp())
}

/// A sine sweeping from one pitch toward another.
fn sweep(from: f32, to: f32, speed: f32) -> An<impl AudioNode<Inputs = U0, Outputs = U1>> {
    lfo(move |t: f32| to + (from - to) * (-t * speed).exp()) >> sine()
}

/// The synthesized clip for one effect.
fn build(sfx: Sfx) -> AudioSource {
    match sfx {
        Sfx::Riveter => wave(
            0.14,
            ((noise() * decay(45.0)) >> lowpass_hz(3500.0, 0.8)) * 0.6
                + sweep(320.0, 70.0, 40.0) * decay(30.0) * 0.6,
        ),
        Sfx::Boiler => wave(
            0.5,
            ((noise() * decay(11.0)) >> lowpass_hz(1400.0, 0.7)) * 0.9
                + sweep(150.0, 40.0, 14.0) * decay(9.0) * 0.8,
        ),
        Sfx::Lance => wave(
            0.7,
            sweep(1900.0, 90.0, 9.0) * decay(6.0) * 0.6
                + ((noise() * decay(18.0)) >> highpass_hz(2000.0, 0.7)) * 0.4,
        ),
        Sfx::Hit => wave(0.07, sweep(900.0, 300.0, 60.0) * decay(50.0) * 0.5),
        Sfx::Kill => wave(
            0.3,
            ((noise() * decay(16.0)) >> bandpass_hz(500.0, 1.5)) * 1.2
                + sweep(200.0, 50.0, 20.0) * decay(14.0) * 0.5,
        ),
        // Metallic spark, clearly lighter than a health hit.
        Sfx::PlatingHit => wave(
            0.22,
            (sine_hz(2350.0) + sine_hz(3720.0) + sine_hz(5110.0)) * decay(28.0) * 0.18
                + ((noise() * decay(60.0)) >> highpass_hz(3000.0, 1.0)) * 0.4,
        ),
        Sfx::HealthHit => wave(
            0.35,
            sweep(130.0, 45.0, 18.0) * decay(10.0) * 0.9
                + ((noise() * decay(30.0)) >> lowpass_hz(600.0, 0.7)) * 0.8,
        ),
        Sfx::RegenStart => wave(
            0.6,
            sweep(90.0, 240.0, 3.0)
                * envelope(|t: f32| (t * 4.0).min(1.0) * (-t * 3.0).exp())
                * 0.4,
        ),
        // Shared by the intro lock-in and the plating refill.
        Sfx::Chime => wave(
            0.6,
            (sine_hz(1318.0) + sine_hz(1976.0) * 0.6 + sine_hz(2637.0) * 0.3) * decay(8.0) * 0.3,
        ),
        Sfx::Heal => wave(0.18, sweep(440.0, 880.0, 20.0) * decay(18.0) * 0.35),
        Sfx::Burst => wave(
            0.7,
            (sweep(220.0, 660.0, 8.0) + sweep(330.0, 990.0, 6.0)) * decay(5.0) * 0.35,
        ),
        Sfx::Swing => wave(
            0.2,
            ((noise() * envelope(|t: f32| (t * 16.0).min(1.0) * (-t * 18.0).exp()))
                >> bandpass_hz(900.0, 0.8))
                * 1.2,
        ),
        Sfx::Bash => wave(
            0.25,
            sweep(180.0, 55.0, 30.0) * decay(16.0) * 0.9
                + ((noise() * decay(35.0)) >> lowpass_hz(1800.0, 0.7)) * 0.6,
        ),
        Sfx::Throw => wave(0.2, sweep(200.0, 500.0, 10.0) * decay(20.0) * 0.4),
        Sfx::Explosion => wave(
            1.2,
            ((noise() * decay(4.0)) >> lowpass_hz(700.0, 0.7)) * 1.4
                + sweep(90.0, 30.0, 5.0) * decay(3.5) * 0.8,
        ),
        Sfx::FodderWindup => wave(
            0.2,
            ((saw_hz(520.0) * envelope(|t: f32| (t * 9.0).fract() * (-t * 10.0).exp()))
                >> lowpass_hz(2400.0, 1.0))
                * 0.35,
        ),
        // Cuts through the fodder noise: a high, rising two-tone.
        Sfx::DuelistWindup => wave(
            0.7,
            (lfo(|t: f32| if t < 0.25 { 1250.0 } else { 1870.0 } + t * 300.0) >> square())
                * envelope(|t: f32| (t * 20.0).min(1.0) * (-t * 2.5).exp())
                * 0.2,
        ),
        Sfx::AnchorWindup => wave(
            1.6,
            (lfo(|t: f32| 48.0 + t * 30.0) >> saw() >> lowpass_hz(420.0, 2.0))
                * envelope(|t: f32| (t * 2.0).min(1.0) * (1.6 - t).clamp(0.0, 1.0))
                * 0.9,
        ),
        Sfx::Strike => wave(
            0.3,
            ((noise() * decay(14.0)) >> bandpass_hz(1500.0, 1.2)) * 1.0
                + sweep(700.0, 150.0, 18.0) * decay(14.0) * 0.3,
        ),
        Sfx::Hover => wave(0.05, sine_hz(1500.0) * decay(90.0) * 0.15),
        Sfx::Click => wave(
            0.1,
            sweep(700.0, 200.0, 70.0) * decay(45.0) * 0.4
                + ((noise() * decay(90.0)) >> highpass_hz(2500.0, 0.7)) * 0.3,
        ),
        Sfx::Impact => wave(
            0.9,
            sweep(100.0, 30.0, 8.0) * decay(4.5) * 1.0
                + ((noise() * decay(20.0)) >> lowpass_hz(500.0, 0.7)) * 0.9,
        ),
        // The blast door: low boom, ringing iron and a long tail.
        Sfx::Slam => wave(
            2.6,
            sweep(75.0, 28.0, 4.0) * decay(1.8) * 0.8
                + (sine_hz(117.0) + sine_hz(183.0) + sine_hz(311.0)) * decay(2.2) * 0.18
                + ((noise() * decay(3.0)) >> lowpass_hz(900.0, 0.6)) * 0.7,
        ),
        Sfx::Clunk => wave(
            0.4,
            ((noise() * decay(40.0)) >> lowpass_hz(1200.0, 0.7)) * 1.2
                + sweep(220.0, 60.0, 25.0) * decay(12.0) * 0.8,
        ),
        Sfx::Alarm => wave(
            1.2,
            (lfo(|t: f32| if t < 0.45 { 620.0 } else { 465.0 })
                >> square()
                >> lowpass_hz(1800.0, 1.0))
                * envelope(|t: f32| if t < 0.9 { 0.28 } else { (1.2 - t).max(0.0) }),
        ),
        Sfx::Hiss => wave(
            0.8,
            ((noise() * envelope(|t: f32| (t * 30.0).min(1.0) * (-t * 4.5).exp()))
                >> highpass_hz(3500.0, 0.7))
                * 0.6,
        ),
        Sfx::Breath => wave(
            1.3,
            ((noise() * envelope(|t: f32| (t * std::f32::consts::PI / 1.3).sin().max(0.0)))
                >> bandpass_hz(420.0, 1.4))
                * 0.7,
        ),
        Sfx::Groan => wave(
            3.0,
            (lfo(|t: f32| 62.0 + (t * 2.1).sin() * 9.0) >> saw() >> lowpass_hz(240.0, 3.0))
                * envelope(|t: f32| (t * std::f32::consts::PI / 3.0).sin().max(0.0))
                * 0.6,
        ),
        Sfx::Rise => wave(
            3.0,
            (lfo(|t: f32| 40.0 + t * t * 28.0) >> saw() >> lowpass_hz(900.0, 1.5))
                * envelope(|t: f32| (t / 2.6).min(1.0) * (3.0 - t).clamp(0.0, 1.0))
                * 0.5,
        ),
        Sfx::Clear => wave(
            1.0,
            (sine_hz(392.0) + sine_hz(523.0) + sine_hz(784.0)) * decay(3.5) * 0.25,
        ),
        Sfx::Gate => wave(
            0.9,
            (lfo(|t: f32| 55.0 + t * 20.0) >> square() >> lowpass_hz(350.0, 2.0))
                * decay(3.0)
                * 0.6,
        ),
        Sfx::Slide => wave(
            0.6,
            ((noise() * decay(5.0)) >> lowpass_hz(800.0, 0.7)) * 0.7,
        ),
        Sfx::Jump => wave(0.12, sweep(120.0, 220.0, 20.0) * decay(30.0) * 0.4),
    }
}

const ALL: [Sfx; 33] = [
    Sfx::Riveter,
    Sfx::Boiler,
    Sfx::Lance,
    Sfx::Hit,
    Sfx::Kill,
    Sfx::PlatingHit,
    Sfx::HealthHit,
    Sfx::RegenStart,
    Sfx::Chime,
    Sfx::Heal,
    Sfx::Burst,
    Sfx::Swing,
    Sfx::Bash,
    Sfx::Throw,
    Sfx::Explosion,
    Sfx::FodderWindup,
    Sfx::DuelistWindup,
    Sfx::AnchorWindup,
    Sfx::Strike,
    Sfx::Hover,
    Sfx::Click,
    Sfx::Impact,
    Sfx::Slam,
    Sfx::Clunk,
    Sfx::Alarm,
    Sfx::Hiss,
    Sfx::Breath,
    Sfx::Groan,
    Sfx::Rise,
    Sfx::Clear,
    Sfx::Gate,
    Sfx::Slide,
    Sfx::Jump,
];

/// Prepares every clip and starts the hum.
fn build_bank(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let bank = ALL
        .into_iter()
        .map(|sfx| (sfx, sources.add(build(sfx))))
        .collect();
    commands.insert_resource(Bank(bank));

    // A low hollow hum with slow beating, looped seamlessly over whole cycles.
    let hum = wave(
        4.0,
        (sine_hz(50.0) * 0.5 + sine_hz(75.25) * 0.25 + sine_hz(100.5) * 0.12)
            + (noise() >> lowpass_hz(160.0, 0.7)) * 0.25,
    );
    commands.spawn((
        Hum,
        AudioPlayer(sources.add(hum)),
        PlaybackSettings::LOOP.with_volume(Volume::SILENT),
    ));
}

/// Requests the sound that goes with each simulation event.
fn from_events(mut events: MessageReader<SimEvent>, mut out: MessageWriter<Play>) {
    for event in events.read() {
        let sfx = match *event {
            SimEvent::PlatingHit => Sfx::PlatingHit,
            SimEvent::HealthHit => Sfx::HealthHit,
            SimEvent::PlatingRegenStarted => Sfx::RegenStart,
            SimEvent::PlatingRegenComplete => Sfx::Chime,
            SimEvent::Healed { burst: true, .. } => Sfx::Burst,
            SimEvent::Healed { burst: false, .. } => Sfx::Heal,
            SimEvent::Shot { weapon, .. } => match weapon {
                Weapon::Riveter => Sfx::Riveter,
                Weapon::Boiler => Sfx::Boiler,
                Weapon::Lance => Sfx::Lance,
            },
            SimEvent::EnemyHit { .. } => Sfx::Hit,
            SimEvent::Melee { hit: true } => Sfx::Bash,
            SimEvent::Melee { hit: false } => Sfx::Swing,
            SimEvent::GrenadeThrown => Sfx::Throw,
            SimEvent::Explosion { .. } => Sfx::Explosion,
            SimEvent::EnemyWindup { role, .. } => match role {
                Role::Fodder => Sfx::FodderWindup,
                Role::Duelist => Sfx::DuelistWindup,
                Role::Anchor => Sfx::AnchorWindup,
            },
            SimEvent::EnemyExecute { role, .. } if role != Role::Fodder => Sfx::Strike,
            SimEvent::EnemyKilled { .. } => Sfx::Kill,
            SimEvent::SectorCleared => Sfx::Clear,
            SimEvent::GateOpened | SimEvent::SectorStarted { .. } => Sfx::Gate,
            SimEvent::Jumped => Sfx::Jump,
            SimEvent::Slid => Sfx::Slide,
            SimEvent::WeaponSwitched => Sfx::Click,
            SimEvent::EnemyExecute { .. } | SimEvent::PlayerDied => continue,
        };
        out.write(Play(sfx));
    }
}

/// Plays the requested sounds at the chosen volume.
fn play(
    mut commands: Commands,
    mut requests: MessageReader<Play>,
    bank: Option<Res<Bank>>,
    settings: Res<Settings>,
) {
    let Some(bank) = bank else {
        return;
    };
    let volume = settings.sfx_volume();
    // Identical sounds in one frame would only add loudness.
    let mut played = Vec::new();
    for &Play(sfx) in requests.read() {
        if volume <= 0.0 || played.contains(&sfx) {
            continue;
        }
        played.push(sfx);
        commands.spawn((
            AudioPlayer(bank.0[&sfx].clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
        ));
    }
}

/// Sets the hum's volume for the current screen.
fn hum(
    settings: Res<Settings>,
    state: Res<State<Screen>>,
    mut sinks: Query<&mut AudioSink, With<Hum>>,
) {
    let level = match state.get() {
        Screen::Paused | Screen::Settings => 0.5,
        Screen::GameOver => 0.3,
        _ => 1.0,
    };
    for mut sink in &mut sinks {
        sink.set_volume(Volume::Linear(settings.ambient_volume() * level));
    }
}
