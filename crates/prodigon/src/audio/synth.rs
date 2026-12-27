//! Every sound effect, built from noise, oscillators, filters and reverb.

use std::f32::consts::TAU;

use fundsp::prelude32::{
    AudioUnit, bandpass_hz, highpass_hz, lowpass_hz, resonator_hz, reverb_stereo,
};

use prodigon_sim::weapons::Frame;

use crate::{heft::Heft, render::monsters::Kind};

/// Samples per second of every sound.
pub const RATE: u32 = 32_000;

/// Every sound effect in the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    /// A weapon going off.
    Gun(Frame),
    /// A round meeting flesh.
    Hit,
    /// The thud that confirms a kill.
    Kill,
    Gib,
    Ricochet,
    PlatingHit,
    HealthHit,
    Death,
    Heartbeat,
    RegenStart,
    Chime,
    Heal,
    Burst,
    Swing,
    Bash,
    Throw,
    Bounce,
    Explosion,
    Shove,
    Sight(Kind),
    Windup(Kind),
    Pain(Kind),
    Die(Kind),
    Bite,
    Spit,
    Cannon,
    Slash,
    Slam,
    Teleport,
    Step,
    Land,
    Slide,
    Splash,
    Jump,
    Click,
    Hover,
    Impact,
    Clunk,
    Alarm,
    Hiss,
    Breath,
    Groan,
    Drip,
    Rise,
    Clear,
    Gate,
    /// Stone and iron grinding, as a door moves.
    Door,
}

impl Sfx {
    /// Every effect, so that all of them can be prepared up front.
    pub fn all() -> Vec<Self> {
        use Sfx::*;
        let mut all = vec![
            Hit, Kill, Gib, Ricochet, PlatingHit, HealthHit, Death, Heartbeat, RegenStart, Chime,
            Heal, Burst, Swing, Bash, Throw, Bounce, Explosion, Shove, Bite, Spit, Cannon, Slash,
            Slam, Teleport, Step, Land, Slide, Splash, Jump, Click, Hover, Impact, Clunk, Alarm, Hiss,
            Breath, Groan, Drip, Rise, Clear, Gate, Door,
        ];
        all.extend(Frame::ALL.iter().map(|&frame| Gun(frame)));
        for kind in Kind::ALL {
            all.extend([Sight(kind), Windup(kind), Pain(kind), Die(kind)]);
        }
        all
    }

    /// How many differently seeded takes are worth keeping.
    pub fn takes(self) -> u64 {
        use Sfx::*;
        match self {
            Gun(Frame::Riveter | Frame::Furnace | Frame::ArcCoil) | Hit | Step => 5,
            Gun(_) | Ricochet | Gib | PlatingHit | HealthHit | Explosion | Pain(_) | Die(_) => 3,
            Sight(_) | Windup(_) | Drip => 2,
            _ => 1,
        }
    }
}

/// White noise with a fixed seed, so that a build always sounds the same.
pub struct Noise(fastrand::Rng);

impl Noise {
    pub fn new(seed: u64) -> Self {
        Self(fastrand::Rng::with_seed(seed))
    }

    /// The next value between -1 and 1.
    pub fn next(&mut self) -> f32 {
        self.0.f32() * 2.0 - 1.0
    }

    /// A value between `low` and `high`.
    pub fn between(&mut self, low: f32, high: f32) -> f32 {
        low + self.0.f32() * (high - low)
    }
}

/// Samples a function of time for a number of seconds.
pub fn tone(seconds: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> {
    let count = (seconds * RATE as f32) as usize;
    (0..count).map(|i| f(i as f32 / RATE as f32)).collect()
}

/// An oscillator whose pitch may change over time.
#[derive(Default)]
pub struct Phase(f32);

impl Phase {
    fn advance(&mut self, hz: f32) -> f32 {
        self.0 = (self.0 + hz / RATE as f32).fract();
        self.0
    }

    /// The next sample of a sine wave.
    pub fn sine(&mut self, hz: f32) -> f32 {
        (self.advance(hz) * TAU).sin()
    }

    /// The next sample of a sawtooth wave.
    pub fn saw(&mut self, hz: f32) -> f32 {
        self.advance(hz) * 2.0 - 1.0
    }

    /// The next sample of a square wave.
    pub fn square(&mut self, hz: f32) -> f32 {
        if self.advance(hz) < 0.5 { 1.0 } else { -1.0 }
    }
}

/// Attack then exponential decay.
pub fn env(t: f32, attack: f32, decay: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else if t < attack {
        t / attack
    } else {
        (-(t - attack) * decay).exp()
    }
}

/// Runs a buffer through a filter or other mono node.
pub fn through(mut buffer: Vec<f32>, mut node: impl AudioUnit) -> Vec<f32> {
    node.set_sample_rate(f64::from(RATE));
    for sample in &mut buffer {
        *sample = node.filter_mono(*sample);
    }
    buffer
}

/// Removes what lies above a frequency.
pub fn low(buffer: Vec<f32>, hz: f32) -> Vec<f32> {
    through(buffer, lowpass_hz(hz, 0.7))
}

/// Removes what lies below a frequency.
pub fn high(buffer: Vec<f32>, hz: f32) -> Vec<f32> {
    through(buffer, highpass_hz(hz, 0.7))
}

/// Keeps what lies around a frequency.
pub fn band(buffer: Vec<f32>, hz: f32, q: f32) -> Vec<f32> {
    through(buffer, bandpass_hz(hz, q))
}

/// A ringing metal mode struck by the buffer.
fn ring(buffer: &[f32], hz: f32, width: f32) -> Vec<f32> {
    through(buffer.to_vec(), resonator_hz(hz, width))
}

/// Adds a layer onto a base from a point in time, growing the base as needed.
pub fn layer(base: &mut Vec<f32>, add: &[f32], at: f32, gain: f32) {
    let start = (at * RATE as f32) as usize;
    if base.len() < start + add.len() {
        base.resize(start + add.len(), 0.0);
    }
    for (out, sample) in base[start..].iter_mut().zip(add) {
        *out += sample * gain;
    }
}

/// Soft clipping, which makes a sound thick and aggressive.
pub fn drive(mut buffer: Vec<f32>, amount: f32) -> Vec<f32> {
    for sample in &mut buffer {
        *sample = (*sample * amount).tanh();
    }
    buffer
}

/// Scales the loudest sample to `peak` and fades the last few milliseconds.
pub fn finish(mut buffer: Vec<f32>, peak: f32) -> Vec<f32> {
    let loudest = buffer.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if loudest > 0.0001 {
        for sample in &mut buffer {
            *sample *= peak / loudest;
        }
    }
    let fade = (RATE / 200) as usize;
    let length = buffer.len();
    for (i, sample) in buffer.iter_mut().rev().take(fade.min(length)).enumerate() {
        *sample *= i as f32 / fade as f32;
    }
    buffer
}

/// Places a sound in a hall of the given size and decay time.
pub fn hall(buffer: &[f32], room: f32, time: f32, wet: f32) -> Vec<f32> {
    let mut reverb = reverb_stereo(room, time, 0.6);
    reverb.set_sample_rate(f64::from(RATE));
    let tail = (time * 0.8 * RATE as f32) as usize;
    (0..buffer.len() + tail)
        .map(|i| {
            let dry = buffer.get(i).copied().unwrap_or(0.0);
            let (left, right) = reverb.filter_stereo(dry, dry);
            dry + (left + right) * 0.5 * wet
        })
        .collect()
}

/// A short burst of filtered noise.
fn burst(noise: &mut Noise, seconds: f32, decay: f32, cutoff: f32) -> Vec<f32> {
    low(
        tone(seconds, |t| noise.next() * env(t, 0.001, decay)),
        cutoff,
    )
}

/// A sine that drops in pitch: the weight of a shot, blow or blast.
fn thump(seconds: f32, from: f32, to: f32, fall: f32, decay: f32) -> Vec<f32> {
    let mut phase = Phase::default();
    tone(seconds, |t| {
        phase.sine(to + (from - to) * (-t * fall).exp()) * env(t, 0.002, decay)
    })
}

/// Struck iron: a click exciting a few inharmonic modes.
fn clang(noise: &mut Noise, seconds: f32, base: f32, decay: f32) -> Vec<f32> {
    let click = tone(seconds, |t| noise.next() * env(t, 0.0005, 260.0));
    let mut out = Vec::new();
    for (ratio, gain) in [(1.0, 1.0), (2.76, 0.7), (5.4, 0.45), (8.9, 0.25)] {
        let mode = ring(&click, base * ratio, base * ratio * 0.012);
        layer(&mut out, &mode, 0.0, gain);
    }
    let out: Vec<f32> = out
        .iter()
        .enumerate()
        .map(|(i, s)| s * (-(i as f32 / RATE as f32) * decay).exp())
        .collect();
    finish(out, 1.0)
}

/// Wet, tearing meat.
fn splat(noise: &mut Noise, seconds: f32) -> Vec<f32> {
    let mut wobble = Phase::default();
    let rate = noise.between(28.0, 55.0);
    let body = tone(seconds, |t| {
        let squelch = 0.55 + 0.45 * wobble.sine(rate * (1.0 - t));
        noise.next() * squelch * env(t, 0.004, 4.0 / seconds)
    });
    let mut out = low(body.clone(), noise.between(700.0, 1100.0));
    layer(
        &mut out,
        &band(body, noise.between(1900.0, 2800.0), 3.0),
        0.0,
        0.7,
    );
    out
}

/// How a throat is shaped.
struct Voice {
    pitch: f32,
    /// Resonances of the mouth and chest.
    formants: [f32; 3],
    /// Share of breath noise in the source.
    breath: f32,
    /// Depth of the gurgling flutter.
    growl: f32,
}

/// The throat of one kind of monster.
fn voice(kind: Kind) -> Voice {
    match kind {
        Kind::Gnasher => Voice {
            pitch: 190.0,
            formants: [620.0, 1500.0, 2900.0],
            breath: 0.55,
            growl: 0.7,
        },
        Kind::Retcher => Voice {
            pitch: 118.0,
            formants: [330.0, 780.0, 1900.0],
            breath: 0.35,
            growl: 1.0,
        },
        Kind::Warden => Voice {
            pitch: 96.0,
            formants: [480.0, 1100.0, 2300.0],
            breath: 0.2,
            growl: 0.45,
        },
        Kind::Hulk => Voice {
            pitch: 56.0,
            formants: [260.0, 610.0, 1400.0],
            breath: 0.45,
            growl: 0.8,
        },
    }
}

/// A creature's cry following a pitch contour given as multiples of its pitch.
fn cry(noise: &mut Noise, kind: Kind, seconds: f32, contour: [f32; 3]) -> Vec<f32> {
    let voice = voice(kind);
    let pitch = voice.pitch * noise.between(0.9, 1.12);
    let flutter_rate = noise.between(23.0, 41.0);
    let mut throat = Phase::default();
    let mut second = Phase::default();
    let mut flutter = Phase::default();
    let mut jitter = 0.0f32;
    let source = tone(seconds, |t| {
        let u = t / seconds;
        let bend = if u < 0.3 {
            contour[0] + (contour[1] - contour[0]) * (u / 0.3)
        } else {
            contour[1] + (contour[2] - contour[1]) * ((u - 0.3) / 0.7)
        };
        jitter = jitter * 0.995 + noise.next() * 0.012;
        let hz = pitch * bend * (1.0 + jitter);
        let buzz = throat.saw(hz) * 0.7 + second.square(hz * 0.503) * 0.3;
        let gurgle = 1.0 - voice.growl * (0.5 + 0.5 * flutter.sine(flutter_rate));
        let shape = (u / 0.08).min(1.0) * (1.0 - u).powf(0.7);
        (buzz * (1.0 - voice.breath) + noise.next() * voice.breath) * (0.35 + gurgle) * shape
    });
    let mut out = Vec::new();
    for (formant, gain) in voice.formants.into_iter().zip([1.0, 0.75, 0.4]) {
        layer(&mut out, &band(source.clone(), formant, 4.0), 0.0, gain);
    }
    layer(&mut out, &low(source, voice.formants[0]), 0.0, 0.4);
    drive(finish(out, 1.0), 2.2)
}

/// A short effort or pain sound of the player.
fn grunt(noise: &mut Noise, seconds: f32, from: f32, to: f32) -> Vec<f32> {
    let mut throat = Phase::default();
    let source = tone(seconds, |t| {
        let u = t / seconds;
        let hz = from + (to - from) * u + noise.next() * 3.0;
        (throat.saw(hz) * 0.8 + noise.next() * 0.25) * (u / 0.05).min(1.0) * (1.0 - u)
    });
    let mut out = band(source.clone(), 650.0, 3.0);
    layer(&mut out, &band(source.clone(), 1100.0, 4.0), 0.0, 0.7);
    layer(&mut out, &low(source, 400.0), 0.0, 0.8);
    drive(finish(out, 1.0), 1.8)
}

/// Builds one take of one effect.
/// A shot built from a crack, a falling thump and a ring of iron.
#[allow(clippy::too_many_arguments)]
fn report(
    out: &mut Vec<f32>,
    noise: &mut Noise,
    vary: f32,
    crack: f32,
    pitch: f32,
    weight: f32,
    ring: f32,
    tail: f32,
    grit: f32,
    level: f32,
) -> (f32, Option<(f32, f32, f32)>) {
    let burst = burst(
        noise,
        0.04 + weight * 0.3,
        40.0 / (0.4 + weight),
        crack * vary,
    );
    layer(out, &burst, 0.0, 0.9);
    let boom = thump(weight + 0.04, pitch * vary, pitch * 0.3, 30.0, 4.0 / weight);
    layer(out, &boom, 0.0, 1.1);
    layer(
        out,
        &clang(noise, tail + 0.05, ring * vary, 6.0 / tail),
        0.005,
        0.4,
    );
    *out = drive(std::mem::take(out), grit);
    (level, Some((6.0 + weight * 12.0, 0.3 + weight, 0.22)))
}

pub fn render(sfx: Sfx, take: u64) -> Vec<f32> {
    let mut noise = Noise::new(take * 977 + 13);
    let n = &mut noise;
    let vary = n.between(0.92, 1.09);
    let mut out = Vec::new();
    let (peak, room) = match sfx {
        Sfx::Gun(Frame::Riveter) => {
            layer(&mut out, &burst(n, 0.05, 90.0, 7000.0), 0.0, 0.9);
            layer(
                &mut out,
                &thump(0.16, 240.0 * vary, 62.0, 45.0, 26.0),
                0.0,
                1.1,
            );
            layer(&mut out, &clang(n, 0.1, 900.0 * vary, 45.0), 0.004, 0.35);
            layer(&mut out, &clang(n, 0.06, 2100.0 * vary, 70.0), 0.055, 0.18);
            out = drive(out, 1.9);
            (0.62, Some((6.0, 0.35, 0.22)))
        }
        Sfx::Gun(Frame::Boiler) => {
            layer(&mut out, &burst(n, 0.4, 15.0, 5200.0 * vary), 0.0, 1.0);
            layer(
                &mut out,
                &thump(0.55, 170.0 * vary, 36.0, 22.0, 8.0),
                0.0,
                1.5,
            );
            layer(
                &mut out,
                &high(burst(n, 0.04, 80.0, 9000.0), 2500.0),
                0.0,
                0.8,
            );
            out = drive(out, 2.6);
            // Pumping the next charge.
            layer(&mut out, &clang(n, 0.1, 520.0, 40.0), 0.4, 0.3);
            layer(&mut out, &clang(n, 0.12, 390.0, 35.0), 0.52, 0.35);
            (0.95, Some((9.0, 0.8, 0.3)))
        }
        Sfx::Gun(Frame::Lance) => {
            let mut zap = Phase::default();
            let mut modulator = Phase::default();
            let arc = tone(0.55, |t| {
                let wobble = modulator.sine(190.0) * 900.0 * env(t, 0.001, 7.0);
                zap.saw(120.0 + 2400.0 * (-t * 13.0).exp() + wobble) * env(t, 0.002, 7.0)
            });
            layer(&mut out, &arc, 0.0, 0.8);
            layer(
                &mut out,
                &high(burst(n, 0.12, 40.0, 12000.0), 1800.0),
                0.0,
                0.9,
            );
            layer(&mut out, &thump(0.4, 300.0, 40.0, 26.0, 9.0), 0.0, 1.4);
            out = drive(out, 2.2);
            layer(&mut out, &clang(n, 0.8, 660.0, 6.0), 0.02, 0.25);
            (0.9, Some((14.0, 1.4, 0.4)))
        }
        Sfx::Gun(Frame::Stub) => {
            layer(&mut out, &burst(n, 0.14, 40.0, 6000.0 * vary), 0.0, 1.0);
            layer(
                &mut out,
                &thump(0.3, 200.0 * vary, 48.0, 30.0, 14.0),
                0.0,
                1.3,
            );
            layer(&mut out, &clang(n, 0.2, 700.0 * vary, 30.0), 0.02, 0.25);
            out = drive(out, 2.0);
            (0.75, Some((8.0, 0.6, 0.25)))
        }
        Sfx::Gun(Frame::Twinspit) => report(
            &mut out, n, vary, 8000.0, 270.0, 0.12, 1500.0, 0.08, 1.7, 0.58,
        ),
        Sfx::Gun(Frame::Flare) => {
            report(&mut out, n, vary, 2600.0, 190.0, 0.2, 700.0, 0.3, 1.3, 0.6)
        }
        Sfx::Gun(Frame::Coachlock) => {
            report(&mut out, n, vary, 4200.0, 110.0, 0.6, 240.0, 0.5, 2.4, 0.95)
        }
        Sfx::Gun(Frame::Punch) => report(
            &mut out, n, vary, 6000.0, 340.0, 0.1, 1900.0, 0.18, 1.4, 0.55,
        ),
        Sfx::Gun(Frame::Thresher) => report(
            &mut out, n, vary, 5200.0, 200.0, 0.09, 620.0, 0.06, 2.0, 0.55,
        ),
        Sfx::Gun(Frame::Drill) => report(
            &mut out, n, vary, 3400.0, 150.0, 0.12, 2400.0, 0.1, 2.2, 0.5,
        ),
        Sfx::Gun(Frame::Doorknocker) => report(
            &mut out, n, vary, 4800.0, 95.0, 0.55, 170.0, 0.35, 2.5, 0.95,
        ),
        Sfx::Gun(Frame::Fan) => report(
            &mut out, n, vary, 7000.0, 140.0, 0.35, 1100.0, 0.3, 2.0, 0.85,
        ),
        Sfx::Gun(Frame::Bellows) => report(
            &mut out, n, vary, 1200.0, 90.0, 0.16, 3200.0, 0.12, 1.1, 0.4,
        ),
        Sfx::Gun(Frame::Hopper) => report(
            &mut out, n, vary, 1800.0, 130.0, 0.25, 420.0, 0.12, 1.8, 0.7,
        ),
        Sfx::Gun(Frame::Longnail) => report(
            &mut out, n, vary, 9000.0, 160.0, 0.4, 1250.0, 0.7, 1.9, 0.85,
        ),
        Sfx::Gun(Frame::Arbalest) => report(
            &mut out, n, vary, 900.0, 210.0, 0.12, 330.0, 0.25, 1.0, 0.35,
        ),
        Sfx::Gun(Frame::Prism) => report(
            &mut out, n, vary, 9500.0, 520.0, 0.08, 2800.0, 0.2, 1.1, 0.45,
        ),
        Sfx::Gun(Frame::Stovepipe) => {
            report(&mut out, n, vary, 1500.0, 80.0, 0.6, 200.0, 0.25, 1.9, 0.85)
        }
        Sfx::Gun(Frame::Anvil) => {
            report(&mut out, n, vary, 2000.0, 70.0, 0.5, 130.0, 0.9, 1.8, 0.9)
        }
        Sfx::Gun(Frame::Spiker) => {
            layer(
                &mut out,
                &high(burst(n, 0.07, 60.0, 9000.0), 1500.0),
                0.0,
                0.8,
            );
            layer(
                &mut out,
                &thump(0.14, 320.0 * vary, 90.0, 60.0, 30.0),
                0.0,
                0.8,
            );
            layer(&mut out, &clang(n, 0.3, 1350.0 * vary, 18.0), 0.0, 0.5);
            (0.62, Some((6.0, 0.4, 0.2)))
        }
        Sfx::Gun(Frame::Mortar) => {
            layer(
                &mut out,
                &thump(0.45, 130.0 * vary, 40.0, 18.0, 9.0),
                0.0,
                1.5,
            );
            layer(&mut out, &splat(n, 0.25), 0.02, 0.6);
            layer(&mut out, &clang(n, 0.2, 260.0 * vary, 22.0), 0.0, 0.35);
            out = drive(out, 1.8);
            (0.85, Some((8.0, 0.6, 0.25)))
        }
        Sfx::Gun(Frame::Ripsaw) => {
            let mut whine = Phase::default();
            let spin = tone(0.5, |t| {
                let teeth = 0.6 + 0.4 * (t * 260.0 * TAU).sin();
                whine.saw((300.0 + 900.0 * (t * 6.0).min(1.0)) * vary) * teeth * env(t, 0.02, 5.0)
            });
            layer(&mut out, &band(spin, 1600.0, 1.5), 0.0, 1.0);
            layer(&mut out, &thump(0.2, 180.0, 60.0, 30.0, 20.0), 0.0, 0.9);
            layer(&mut out, &clang(n, 0.3, 1100.0 * vary, 20.0), 0.0, 0.25);
            (0.7, Some((7.0, 0.5, 0.2)))
        }
        Sfx::Gun(Frame::ArcCoil) => {
            let mut hum = Phase::default();
            let crackle = tone(0.18, |t| {
                let spit = if n.next() > 0.72 { n.next() } else { 0.0 };
                (spit + hum.square(110.0 * vary) * 0.35) * env(t, 0.002, 14.0)
            });
            layer(&mut out, &high(crackle, 500.0), 0.0, 1.0);
            layer(&mut out, &thump(0.1, 400.0, 110.0, 50.0, 30.0), 0.0, 0.6);
            (0.5, Some((5.0, 0.3, 0.15)))
        }
        Sfx::Gun(Frame::Harpoon) => {
            layer(&mut out, &burst(n, 0.12, 45.0, 4000.0), 0.0, 0.9);
            layer(
                &mut out,
                &thump(0.3, 160.0 * vary, 45.0, 25.0, 14.0),
                0.0,
                1.3,
            );
            // The cable paying out.
            let mut ratchet = Phase::default();
            let cable = tone(0.4, |t| {
                let tick = if ratchet.saw(55.0) > 0.6 {
                    n.next()
                } else {
                    0.0
                };
                tick * env(t, 0.01, 5.0)
            });
            layer(&mut out, &band(cable, 2400.0, 2.0), 0.06, 0.6);
            (0.75, Some((8.0, 0.6, 0.2)))
        }
        Sfx::Gun(Frame::Ram) => {
            layer(
                &mut out,
                &high(burst(n, 0.3, 14.0, 8000.0), 900.0),
                0.0,
                0.5,
            );
            layer(
                &mut out,
                &thump(0.4, 140.0 * vary, 32.0, 20.0, 10.0),
                0.08,
                1.7,
            );
            layer(&mut out, &clang(n, 0.35, 190.0 * vary, 16.0), 0.09, 0.7);
            out = drive(out, 2.4);
            (0.9, Some((8.0, 0.6, 0.25)))
        }
        Sfx::Gun(Frame::Furnace) => {
            let roar = tone(0.22, |t| n.next() * env(t, 0.03, 10.0));
            layer(&mut out, &low(roar, 900.0 * vary), 0.0, 1.0);
            layer(
                &mut out,
                &thump(0.16, 90.0 * vary, 55.0, 20.0, 18.0),
                0.0,
                0.5,
            );
            (0.45, Some((5.0, 0.3, 0.12)))
        }
        Sfx::Gun(Frame::Lodestone) => {
            let mut hum = Phase::default();
            let pull = tone(0.3, |t| {
                hum.square((70.0 + 600.0 * t) * vary) * env(t, 0.01, 10.0)
            });
            layer(&mut out, &low(pull, 1800.0), 0.0, 0.7);
            layer(&mut out, &clang(n, 0.25, 430.0 * vary, 22.0), 0.05, 0.8);
            layer(&mut out, &thump(0.2, 210.0, 60.0, 30.0, 20.0), 0.05, 1.0);
            (0.7, Some((7.0, 0.5, 0.2)))
        }
        Sfx::Gun(Frame::Limpet) => {
            layer(
                &mut out,
                &thump(0.18, 260.0 * vary, 80.0, 40.0, 24.0),
                0.0,
                1.1,
            );
            layer(&mut out, &splat(n, 0.1), 0.01, 0.35);
            layer(&mut out, &clang(n, 0.08, 1700.0 * vary, 60.0), 0.09, 0.3);
            (0.6, Some((6.0, 0.4, 0.2)))
        }
        Sfx::Gun(Frame::Toll) => {
            layer(&mut out, &thump(0.6, 120.0, 45.0, 12.0, 6.0), 0.0, 1.4);
            layer(&mut out, &clang(n, 2.2, 196.0 * vary, 1.8), 0.0, 1.0);
            layer(&mut out, &clang(n, 1.8, 233.0 * vary, 2.4), 0.005, 0.5);
            out = drive(out, 1.5);
            (0.95, Some((18.0, 2.4, 0.45)))
        }
        Sfx::Gun(Frame::Choir) => {
            let mut low_voice = Phase::default();
            let mut high_voice = Phase::default();
            let wail = tone(0.6, |t| {
                let bend = 1.0 + 0.12 * (t * 9.0 * TAU).sin();
                (low_voice.saw(210.0 * vary * bend) + high_voice.saw(317.0 * vary * bend))
                    * 0.5
                    * env(t, 0.05, 5.0)
            });
            layer(&mut out, &band(wail, 900.0, 1.4), 0.0, 1.0);
            layer(&mut out, &clang(n, 0.2, 800.0, 30.0), 0.0, 0.3);
            (0.6, Some((12.0, 1.4, 0.4)))
        }
        Sfx::Gun(Frame::Crucible) => {
            let roar = tone(1.2, |t| n.next() * env(t, 0.05, 2.6));
            layer(&mut out, &low(roar, 700.0), 0.0, 1.0);
            layer(&mut out, &thump(1.0, 110.0, 28.0, 7.0, 3.5), 0.0, 1.8);
            layer(&mut out, &clang(n, 1.2, 150.0, 3.0), 0.02, 0.5);
            out = drive(out, 2.8);
            (1.0, Some((18.0, 2.2, 0.4)))
        }
        Sfx::Hit => {
            layer(&mut out, &splat(n, 0.13), 0.0, 1.0);
            layer(
                &mut out,
                &thump(0.09, 180.0 * vary, 80.0, 50.0, 40.0),
                0.0,
                0.8,
            );
            (0.55, Some((4.0, 0.25, 0.12)))
        }
        Sfx::Kill => {
            layer(&mut out, &thump(0.3, 150.0, 42.0, 30.0, 14.0), 0.0, 1.2);
            layer(&mut out, &splat(n, 0.25), 0.02, 0.8);
            layer(&mut out, &clang(n, 0.2, 1320.0, 24.0), 0.0, 0.2);
            (0.75, Some((8.0, 0.6, 0.2)))
        }
        Sfx::Gib => {
            for i in 0..5 {
                let at = i as f32 * n.between(0.02, 0.09);
                let chunk = n.between(0.15, 0.3);
                layer(&mut out, &splat(n, chunk), at, n.between(0.5, 1.0));
            }
            layer(&mut out, &thump(0.4, 130.0, 34.0, 25.0, 10.0), 0.0, 1.2);
            // Bone cracking.
            for i in 0..3 {
                let snap = high(burst(n, 0.03, 160.0, 6000.0), 900.0);
                layer(&mut out, &snap, 0.01 + i as f32 * 0.035, 0.8);
            }
            out = drive(out, 1.6);
            (0.9, Some((8.0, 0.6, 0.2)))
        }
        Sfx::Ricochet => {
            let mut phase = Phase::default();
            let from = n.between(2400.0, 4200.0);
            let whine = tone(0.22, |t| {
                phase.sine(from * (-t * 2.2).exp()) * env(t, 0.004, 17.0)
            });
            layer(&mut out, &whine, 0.01, 0.4);
            layer(&mut out, &clang(n, 0.12, 1700.0 * vary, 34.0), 0.0, 0.8);
            (0.3, Some((7.0, 0.5, 0.25)))
        }
        Sfx::PlatingHit => {
            layer(&mut out, &clang(n, 0.35, 340.0 * vary, 13.0), 0.0, 1.0);
            layer(&mut out, &burst(n, 0.08, 50.0, 3000.0), 0.0, 0.7);
            (0.7, Some((5.0, 0.4, 0.2)))
        }
        Sfx::HealthHit => {
            layer(&mut out, &splat(n, 0.18), 0.0, 0.7);
            layer(&mut out, &grunt(n, 0.24, 165.0 * vary, 108.0), 0.01, 0.9);
            (0.75, None)
        }
        Sfx::Death => {
            layer(&mut out, &grunt(n, 1.1, 190.0, 58.0), 0.0, 1.0);
            layer(&mut out, &splat(n, 0.4), 0.0, 0.6);
            layer(&mut out, &thump(0.5, 90.0, 28.0, 9.0, 5.0), 0.85, 0.9);
            (0.9, Some((14.0, 1.6, 0.35)))
        }
        Sfx::Heartbeat => {
            layer(&mut out, &thump(0.2, 72.0, 38.0, 20.0, 18.0), 0.0, 1.0);
            layer(&mut out, &thump(0.2, 64.0, 34.0, 20.0, 20.0), 0.22, 0.7);
            (0.7, None)
        }
        Sfx::RegenStart => {
            let mut a = Phase::default();
            let hum = tone(0.45, |t| a.square(180.0 + t * 900.0) * env(t, 0.1, 5.0));
            layer(&mut out, &low(hum, 2400.0), 0.0, 1.0);
            (0.28, Some((6.0, 0.6, 0.3)))
        }
        Sfx::Chime | Sfx::Heal | Sfx::Burst => {
            let (notes, spacing, decay): (&[f32], f32, f32) = match sfx {
                Sfx::Chime => (&[660.0, 990.0], 0.07, 12.0),
                Sfx::Heal => (&[440.0, 660.0], 0.04, 18.0),
                Sfx::Burst => (&[330.0, 495.0, 660.0, 990.0], 0.05, 8.0),
                _ => (&[165.0, 247.0, 330.0, 495.0, 660.0], 0.06, 4.0),
            };
            for (i, &hz) in notes.iter().enumerate() {
                let mut a = Phase::default();
                let mut b = Phase::default();
                let note = tone(0.5, |t| {
                    (a.square(hz) * 0.35 + b.sine(hz * 2.001)) * env(t, 0.004, decay)
                });
                layer(&mut out, &low(note, 3600.0), i as f32 * spacing, 1.0);
            }
            let peak = 0.3;
            (peak, Some((9.0, 0.9, 0.35)))
        }
        Sfx::Swing => {
            let air = tone(0.22, |t| n.next() * (t / 0.22 * std::f32::consts::PI).sin());
            layer(&mut out, &band(air, 900.0, 1.6), 0.0, 1.0);
            (0.4, None)
        }
        Sfx::Bash => {
            layer(&mut out, &thump(0.25, 140.0, 50.0, 30.0, 16.0), 0.0, 1.2);
            layer(&mut out, &clang(n, 0.2, 430.0, 20.0), 0.0, 0.5);
            layer(&mut out, &splat(n, 0.16), 0.0, 0.8);
            out = drive(out, 2.0);
            (0.85, Some((6.0, 0.4, 0.18)))
        }
        Sfx::Throw => {
            layer(&mut out, &clang(n, 0.08, 1500.0, 60.0), 0.0, 0.6);
            let air = tone(0.2, |t| n.next() * env(t, 0.05, 20.0));
            layer(&mut out, &band(air, 700.0, 1.4), 0.03, 1.0);
            (0.4, None)
        }
        Sfx::Bounce => {
            layer(&mut out, &clang(n, 0.18, 620.0, 28.0), 0.0, 1.0);
            (0.45, Some((6.0, 0.4, 0.22)))
        }
        Sfx::Explosion => {
            layer(&mut out, &burst(n, 1.2, 3.6, 2600.0 * vary), 0.0, 1.0);
            layer(
                &mut out,
                &thump(1.3, 110.0 * vary, 24.0, 6.0, 3.0),
                0.0,
                1.8,
            );
            layer(&mut out, &burst(n, 0.08, 40.0, 9000.0), 0.0, 1.0);
            out = drive(out, 3.0);
            // Falling debris.
            for _ in 0..9 {
                let at = n.between(0.25, 1.1);
                let pitch = n.between(500.0, 2600.0);
                layer(
                    &mut out,
                    &clang(n, 0.08, pitch, 50.0),
                    at,
                    n.between(0.03, 0.12),
                );
            }
            (1.0, Some((18.0, 2.0, 0.35)))
        }
        Sfx::Shove => {
            layer(&mut out, &clang(n, 0.5, 190.0, 8.0), 0.0, 1.0);
            let scrape = tone(0.5, |t| n.next() * env(t, 0.1, 5.0));
            layer(&mut out, &band(scrape, 1300.0, 5.0), 0.05, 0.5);
            (0.6, Some((8.0, 0.7, 0.25)))
        }
        Sfx::Sight(kind) => {
            let length = if kind == Kind::Hulk { 1.3 } else { 0.7 };
            out = cry(n, kind, length, [0.8, 1.5, 0.9]);
            (0.75, Some((12.0, 1.2, 0.35)))
        }
        Sfx::Windup(kind) => {
            let length = match kind {
                Kind::Gnasher | Kind::Retcher => 0.32,
                Kind::Warden => 0.6,
                Kind::Hulk => 1.3,
            };
            out = cry(n, kind, length, [0.9, 1.1, 1.8]);
            if kind == Kind::Warden {
                // The cannon charging under the bark.
                let mut a = Phase::default();
                let whine = tone(0.9, |t| a.saw(200.0 + t * t * 900.0) * (t / 0.9));
                layer(&mut out, &low(whine, 2600.0), 0.0, 0.5);
            }
            (0.7, Some((10.0, 0.9, 0.3)))
        }
        Sfx::Pain(kind) => {
            let length = if kind == Kind::Hulk { 0.55 } else { 0.28 };
            out = cry(n, kind, length, [1.7, 1.5, 0.9]);
            (0.65, Some((8.0, 0.6, 0.25)))
        }
        Sfx::Die(kind) => {
            let length = if kind == Kind::Hulk { 1.8 } else { 0.85 };
            out = cry(n, kind, length, [1.4, 1.2, 0.4]);
            let thud = thump(0.3, 100.0, 36.0, 24.0, 13.0);
            layer(&mut out, &thud, length * 0.75, 0.9);
            (0.8, Some((12.0, 1.3, 0.35)))
        }
        Sfx::Bite => {
            layer(
                &mut out,
                &high(burst(n, 0.03, 150.0, 7000.0), 1200.0),
                0.0,
                1.0,
            );
            layer(&mut out, &thump(0.12, 260.0, 90.0, 50.0, 35.0), 0.0, 0.9);
            layer(
                &mut out,
                &high(burst(n, 0.03, 150.0, 6000.0), 900.0),
                0.06,
                0.8,
            );
            (0.6, Some((5.0, 0.3, 0.2)))
        }
        Sfx::Spit => {
            layer(&mut out, &splat(n, 0.22), 0.0, 1.0);
            let mut phase = Phase::default();
            let gulp = tone(0.18, |t| {
                phase.sine(420.0 - t * 1500.0) * env(t, 0.01, 18.0)
            });
            layer(&mut out, &gulp, 0.0, 0.7);
            (0.6, Some((6.0, 0.4, 0.22)))
        }
        Sfx::Cannon => {
            layer(&mut out, &thump(0.5, 220.0, 44.0, 18.0, 9.0), 0.0, 1.3);
            layer(&mut out, &burst(n, 0.3, 18.0, 3500.0), 0.0, 0.9);
            let mut phase = Phase::default();
            let crack = tone(0.3, |t| {
                phase.square(90.0 + 1100.0 * (-t * 16.0).exp()) * env(t, 0.001, 14.0)
            });
            layer(&mut out, &crack, 0.0, 0.5);
            out = drive(out, 2.4);
            (0.85, Some((14.0, 1.3, 0.35)))
        }
        Sfx::Slash => {
            let air = tone(0.3, |t| n.next() * env(t, 0.09, 16.0));
            layer(&mut out, &band(air, 2200.0, 2.0), 0.0, 1.0);
            layer(&mut out, &clang(n, 0.3, 1900.0, 18.0), 0.08, 0.3);
            (0.6, Some((8.0, 0.6, 0.25)))
        }
        Sfx::Slam => {
            layer(&mut out, &thump(1.0, 120.0, 22.0, 9.0, 4.0), 0.0, 1.8);
            layer(&mut out, &burst(n, 0.7, 6.0, 900.0), 0.0, 1.2);
            layer(&mut out, &clang(n, 0.5, 130.0, 8.0), 0.0, 0.4);
            out = drive(out, 2.4);
            (1.0, Some((16.0, 1.6, 0.35)))
        }
        Sfx::Teleport => {
            for i in 0..3 {
                let mut a = Phase::default();
                let base = 220.0 * 1.5f32.powi(i);
                let shimmer = tone(0.7, |t| {
                    let trill = 1.0 + (t * 46.0).sin() * 0.04;
                    a.sine(base * (1.0 + t * 2.4) * trill) * env(t, 0.12, 6.0)
                });
                layer(&mut out, &shimmer, i as f32 * 0.03, 0.5);
            }
            let rush = tone(0.6, |t| n.next() * env(t, 0.2, 9.0));
            layer(&mut out, &high(rush, 3000.0), 0.0, 0.5);
            (0.55, Some((14.0, 1.4, 0.45)))
        }
        Sfx::Step => {
            layer(&mut out, &burst(n, 0.09, 55.0, 650.0 * vary), 0.0, 1.0);
            layer(
                &mut out,
                &thump(0.08, 110.0 * vary, 55.0, 40.0, 45.0),
                0.0,
                0.7,
            );
            layer(&mut out, &clang(n, 0.06, 760.0 * vary, 80.0), 0.008, 0.12);
            (0.3, Some((6.0, 0.35, 0.18)))
        }
        Sfx::Land => {
            layer(&mut out, &thump(0.22, 120.0, 40.0, 30.0, 18.0), 0.0, 1.0);
            layer(&mut out, &burst(n, 0.16, 25.0, 900.0), 0.0, 0.8);
            (0.55, Some((6.0, 0.4, 0.2)))
        }
        Sfx::Slide => {
            let grit = tone(0.65, |t| n.next() * env(t, 0.03, 4.5));
            layer(&mut out, &band(grit, 850.0, 1.1), 0.0, 1.0);
            (0.45, None)
        }
        Sfx::Splash => {
            let spray = tone(0.55, |t| n.next() * env(t, 0.008, 8.0));
            layer(&mut out, &band(spray, 1400.0 * vary, 0.8), 0.0, 1.0);
            layer(&mut out, &thump(0.2, 180.0, 60.0, 30.0, 16.0), 0.0, 0.7);
            (0.5, Some((5.0, 0.35, 0.2)))
        }
        Sfx::Jump => {
            out = grunt(n, 0.13, 130.0, 170.0);
            (0.3, None)
        }
        Sfx::Click => {
            layer(&mut out, &clang(n, 0.07, 1250.0, 70.0), 0.0, 1.0);
            layer(&mut out, &clang(n, 0.07, 820.0, 70.0), 0.07, 0.8);
            (0.4, None)
        }
        Sfx::Hover => {
            layer(&mut out, &clang(n, 0.05, 2000.0, 90.0), 0.0, 1.0);
            (0.18, None)
        }
        Sfx::Impact => {
            layer(&mut out, &thump(1.6, 90.0, 26.0, 4.0, 2.4), 0.0, 1.4);
            layer(&mut out, &clang(n, 1.4, 110.0, 3.0), 0.0, 0.5);
            layer(&mut out, &burst(n, 0.3, 14.0, 1800.0), 0.0, 0.8);
            out = drive(out, 2.0);
            (0.9, Some((20.0, 2.4, 0.4)))
        }
        Sfx::Clunk => {
            layer(&mut out, &clang(n, 0.4, 210.0, 12.0), 0.0, 1.0);
            layer(&mut out, &thump(0.2, 130.0, 60.0, 30.0, 22.0), 0.0, 0.8);
            (0.7, Some((12.0, 1.0, 0.3)))
        }
        Sfx::Alarm => {
            let mut a = Phase::default();
            let siren = tone(1.2, |t| {
                let hz = if (t * 2.5).fract() < 0.5 {
                    440.0
                } else {
                    330.0
                };
                a.square(hz) * env(t, 0.02, 0.8)
            });
            layer(&mut out, &low(siren, 1600.0), 0.0, 1.0);
            (0.35, Some((16.0, 1.6, 0.4)))
        }
        Sfx::Hiss => {
            let steam = tone(1.1, |t| n.next() * env(t, 0.25, 3.0));
            layer(&mut out, &high(steam, 2200.0), 0.0, 1.0);
            (0.3, Some((9.0, 0.9, 0.3)))
        }
        Sfx::Breath => {
            let air = tone(1.0, |t| {
                n.next() * (t * std::f32::consts::PI).sin().max(0.0)
            });
            layer(&mut out, &band(air, 520.0, 1.2), 0.0, 1.0);
            (0.25, None)
        }
        Sfx::Groan => {
            let mut a = Phase::default();
            let mut b = Phase::default();
            let from = n.between(52.0, 74.0);
            let creak = tone(1.8, |t| {
                let bend = 1.0 + (t * 2.1).sin() * 0.14;
                let rub = 0.6 + 0.4 * b.sine(17.0 + t * 9.0);
                a.saw(from * bend) * rub * (t / 1.8 * std::f32::consts::PI).sin()
            });
            layer(&mut out, &band(creak, 340.0, 6.0), 0.0, 1.0);
            (0.3, Some((20.0, 2.6, 0.6)))
        }
        Sfx::Drip => {
            let mut a = Phase::default();
            let pitch = n.between(900.0, 1500.0);
            let drop = tone(0.09, |t| a.sine(pitch + t * 9000.0) * env(t, 0.002, 60.0));
            layer(&mut out, &drop, 0.0, 1.0);
            (0.18, Some((16.0, 1.8, 0.7)))
        }
        Sfx::Rise => {
            let mut a = Phase::default();
            let swell = tone(1.6, |t| a.saw(40.0 + t * t * 90.0) * (t / 1.6));
            layer(&mut out, &low(swell, 900.0), 0.0, 1.0);
            let air = tone(1.6, |t| n.next() * (t / 1.6).powi(3));
            layer(&mut out, &high(air, 1500.0), 0.0, 0.5);
            (0.55, Some((14.0, 1.2, 0.3)))
        }
        Sfx::Clear => {
            for (i, hz) in [165.0, 247.0, 330.0].into_iter().enumerate() {
                let mut a = Phase::default();
                let mut b = Phase::default();
                let horn = tone(1.4, |t| (a.saw(hz) + b.saw(hz * 1.006)) * env(t, 0.05, 2.0));
                layer(&mut out, &low(horn, 1500.0), i as f32 * 0.14, 0.6);
            }
            (0.5, Some((18.0, 2.0, 0.45)))
        }
        Sfx::Door => {
            // A latch, then a slow grind under a straining motor.
            layer(&mut out, &clang(n, 0.12, 150.0, 30.0), 0.0, 0.7);
            let mut motor = Phase::default();
            let drive = tone(0.75, |t| motor.saw(38.0 + t * 10.0) * env(t, 0.05, 1.8));
            layer(&mut out, &low(drive, 300.0), 0.04, 0.9);
            layer(&mut out, &low(burst(n, 0.75, 2.5, 900.0), 700.0), 0.04, 0.8);
            (0.6, Some((10.0, 0.9, 0.3)))
        }
        Sfx::Gate => {
            layer(&mut out, &clang(n, 1.2, 82.0, 3.5), 0.0, 1.0);
            let mut a = Phase::default();
            let motor = tone(1.1, |t| a.square(48.0 + t * 24.0) * env(t, 0.15, 2.4));
            layer(&mut out, &low(motor, 420.0), 0.1, 0.8);
            layer(&mut out, &thump(0.5, 90.0, 34.0, 16.0, 8.0), 0.9, 1.0);
            (0.65, Some((18.0, 1.8, 0.4)))
        }
    };
    // Every report sits on a low thump as heavy as the weapon.
    if let Sfx::Gun(frame) = sfx {
        let (gain, length) = Heft::of(frame).thump();
        let boom = thump(length, 130.0 * vary, 36.0, 22.0, 1.6 / length);
        layer(&mut out, &boom, 0.0, gain);
        out = drive(out, 1.25);
    }
    let dry = finish(out, 1.0);
    match room {
        Some((size, time, wet)) => finish(hall(&dry, size, time, wet), peak),
        None => finish(dry, peak),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every effect makes a sound and never clips.
    #[test]
    fn every_effect_is_audible_and_within_range() {
        for sfx in Sfx::all() {
            let samples = render(sfx, 0);
            let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!(samples.len() > RATE as usize / 40, "{sfx:?} is too short");
            assert!(samples.iter().all(|s| s.is_finite()), "{sfx:?} is broken");
            assert!((0.1..=1.0).contains(&peak), "{sfx:?} peaks at {peak}");
        }
    }
}
