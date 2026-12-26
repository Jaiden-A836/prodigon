//! A small sequencer that composes the soundtrack as it plays, following the
//! danger on screen. There is no loop and no sustained drone.

use std::sync::Arc;

use super::synth::{self, Noise, Phase, RATE, drive, env, finish, hall, layer, low, tone};

const BPM: f32 = 112.0;
const STEPS_PER_BAR: u32 = 16;
/// Bars before the riffs and patterns are written afresh.
const PHRASE: u32 = 4;
/// Calm seconds before the music steps down.
const COOL_OFF: f32 = 3.0;
/// Headroom, so that a full band never clips before the effects are added.
const LEVEL: f32 = 0.55;
/// Semitones of the Phrygian mode, for a dark, heavy colour.
const SCALE: [i32; 7] = [0, 1, 3, 5, 7, 8, 10];

/// How dangerous the moment is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Intensity {
    /// Menus, cleared sectors: sparse and quiet.
    #[default]
    Calm,
    /// Something is stirring.
    Alert,
    Combat,
    /// An anchor or a crowd.
    Frenzy,
}

impl Intensity {
    fn step_down(self) -> Self {
        match self {
            Self::Frenzy => Self::Combat,
            Self::Combat => Self::Alert,
            _ => Self::Calm,
        }
    }
}

/// The sampled instruments.
struct Kit {
    kick: Arc<[f32]>,
    snare: Arc<[f32]>,
    hat: Arc<[f32]>,
    anvil: Arc<[f32]>,
    tom: Arc<[f32]>,
    bass: Arc<[f32]>,
    chug: Arc<[f32]>,
    pad: Arc<[f32]>,
    bell: Arc<[f32]>,
    crash: Arc<[f32]>,
}

/// The pitch every tuned instrument is sampled at, in hertz.
const ROOT: f32 = 82.41;

impl Kit {
    fn new() -> Self {
        let mut noise = Noise::new(4242);
        let mut kick_phase = Phase::default();
        let kick = tone(0.32, |t| {
            kick_phase.sine(42.0 + 120.0 * (-t * 34.0).exp()) * env(t, 0.001, 11.0)
        });

        let mut snare = tone(0.26, |t| noise.next() * env(t, 0.001, 19.0));
        let mut body = Phase::default();
        let ping = tone(0.16, |t| body.sine(196.0) * env(t, 0.001, 30.0));
        layer(&mut snare, &ping, 0.0, 0.7);

        let hat = synth::high(tone(0.06, |t| noise.next() * env(t, 0.001, 85.0)), 6500.0);

        let strike = tone(0.5, |t| noise.next() * env(t, 0.0005, 300.0));
        let mut anvil = Vec::new();
        for (hz, gain) in [(523.0, 1.0), (1367.0, 0.7), (2210.0, 0.45)] {
            let mode = synth::through(
                strike.clone(),
                fundsp::prelude32::resonator_hz(hz, hz * 0.008),
            );
            layer(&mut anvil, &mode, 0.0, gain);
        }

        let mut tom_phase = Phase::default();
        let tom = tone(0.4, |t| {
            tom_phase.sine(70.0 + 60.0 * (-t * 12.0).exp()) * env(t, 0.002, 9.0)
                + noise.next() * env(t, 0.001, 60.0) * 0.3
        });

        let (mut a, mut b) = (Phase::default(), Phase::default());
        let pluck = tone(0.42, |t| {
            (a.square(ROOT) * 0.5 + b.saw(ROOT * 1.004)) * env(t, 0.004, 7.0)
        });
        let bass = drive(low(pluck, 620.0), 2.4);

        // A palm muted power chord: root, fifth and octave, heavily driven.
        let mut voices: [Phase; 4] = Default::default();
        let chord = tone(0.3, |t| {
            let [a, b, c, d] = &mut voices;
            (a.saw(ROOT)
                + b.saw(ROOT * 1.498)
                + c.saw(ROOT * 2.0)
                + d.saw(ROOT * 1.006)
                + noise.next() * 0.3)
                * env(t, 0.002, 11.0)
        });
        let chug = low(drive(chord, 4.0), 2300.0);

        let mut voices: [Phase; 4] = Default::default();
        let swell = tone(2.6, |t| {
            let [a, b, c, d] = &mut voices;
            let shape = (t / 2.6 * std::f32::consts::PI).sin().powi(2);
            (a.saw(ROOT * 2.0) + b.saw(ROOT * 2.012) + c.saw(ROOT * 2.997) + d.saw(ROOT * 4.008))
                * shape
        });
        let pad = hall(&low(swell, 950.0), 22.0, 2.4, 0.5);

        let (mut carrier, mut modulator) = (Phase::default(), Phase::default());
        let chime = tone(0.9, |t| {
            let shift = modulator.sine(ROOT * 4.0 * 3.53) * 900.0 * env(t, 0.001, 9.0);
            carrier.sine(ROOT * 4.0 + shift) * env(t, 0.003, 5.0)
        });
        let bell = hall(&chime, 18.0, 1.8, 0.6);

        let wash = tone(1.4, |t| noise.next() * env(t, 0.002, 3.2));
        let crash = synth::high(wash, 3800.0);

        let ready = |buffer: Vec<f32>| -> Arc<[f32]> { finish(buffer, 0.9).into() };
        Self {
            kick: ready(drive(kick, 1.8)),
            snare: ready(drive(snare, 1.6)),
            hat: ready(hat),
            anvil: ready(anvil),
            tom: ready(tom),
            bass: ready(bass),
            chug: ready(chug),
            pad: ready(pad),
            bell: ready(bell),
            crash: ready(crash),
        }
    }
}

/// One instrument note in flight.
struct Note {
    data: Arc<[f32]>,
    at: f32,
    rate: f32,
    left: f32,
    right: f32,
}

/// Composes and mixes the soundtrack sample by sample.
pub struct Music {
    kit: Kit,
    rng: fastrand::Rng,
    notes: Vec<Note>,
    /// What the game is asking for.
    wanted: Intensity,
    /// What is being played.
    playing: Intensity,
    /// Semitones the whole piece is shifted by.
    key: i32,
    step: u32,
    until_step: f32,
    calm_for: f32,
    bar: u32,
    /// Sixteen step riff as scale degrees; `None` rests.
    riff: [Option<i32>; 16],
    groove: usize,
    crash_due: bool,
}

/// Kick and snare patterns, one bit per sixteenth, first step on the left.
const GROOVES: [(u16, u16); 4] = [
    (0b1000_0010_1000_0000, 0b0000_1000_0000_1000),
    (0b1010_0000_0010_0100, 0b0000_1000_0000_1000),
    (0b1000_0100_1001_0000, 0b0000_1000_0000_1001),
    (0b1001_0010_0100_1000, 0b0000_1000_0010_1000),
];

/// The same for the frenzy, with driving double kicks.
const FRENZY: [(u16, u16); 2] = [
    (0b1011_0011_1011_0011, 0b0000_1000_0000_1000),
    (0b1111_0010_1111_0010, 0b0000_1000_0000_1011),
];

fn hit(pattern: u16, step: u32) -> bool {
    pattern & (0x8000 >> step) != 0
}

impl Music {
    pub fn new(seed: u64) -> Self {
        let mut music = Self {
            kit: Kit::new(),
            rng: fastrand::Rng::with_seed(seed),
            notes: Vec::new(),
            wanted: Intensity::Calm,
            playing: Intensity::Calm,
            key: 0,
            step: 0,
            until_step: 0.0,
            calm_for: 0.0,
            bar: 0,
            riff: [None; 16],
            groove: 0,
            crash_due: false,
        };
        music.compose();
        music
    }

    /// Sets the danger level and the key to play in.
    pub fn direct(&mut self, wanted: Intensity, key: i32) {
        self.wanted = wanted;
        self.key = key;
    }

    /// The level currently being played.
    #[cfg(test)]
    pub fn playing(&self) -> Intensity {
        self.playing
    }

    /// Writes a new riff and picks a new groove.
    fn compose(&mut self) {
        let mut riff = [None; 16];
        // Half a bar of motif, then a variation of it, so it is memorable.
        for i in 0..8 {
            let on_beat = i % 4 == 0;
            if on_beat || self.rng.f32() < 0.45 {
                let degree = if on_beat && self.rng.bool() {
                    0
                } else {
                    [0, 0, 1, 2, 4, 5, 6, 3][self.rng.usize(..8)]
                };
                riff[i] = Some(degree);
                riff[i + 8] = Some(degree);
            }
        }
        for _ in 0..2 {
            let i = self.rng.usize(8..16);
            riff[i] = Some(self.rng.i32(0..7));
        }
        self.riff = riff;
        self.groove = self.rng.usize(..GROOVES.len());
    }

    /// Playback rate that moves a sample to a scale degree and octave.
    fn pitch(&self, degree: i32, octave: i32) -> f32 {
        let octaves = degree.div_euclid(7) + octave;
        let semitones = SCALE[degree.rem_euclid(7) as usize] + self.key + 12 * octaves;
        2.0f32.powf(semitones as f32 / 12.0)
    }

    fn play(&mut self, data: &Arc<[f32]>, rate: f32, gain: f32, pan: f32) {
        self.notes.push(Note {
            data: data.clone(),
            at: 0.0,
            rate,
            left: gain * (1.0 - pan.max(0.0)),
            right: gain * (1.0 + pan.min(0.0)),
        });
    }

    /// Follows the game: rises on the next beat, falls slowly.
    fn follow(&mut self, step: u32) {
        if self.wanted > self.playing && step.is_multiple_of(4) {
            let jump = self.playing < Intensity::Combat && self.wanted >= Intensity::Combat;
            self.playing = self.wanted;
            self.calm_for = 0.0;
            if jump {
                self.crash_due = true;
                self.bar = 0;
                self.compose();
            }
        } else if self.wanted < self.playing && step == 0 && self.calm_for >= COOL_OFF {
            self.playing = self.playing.step_down().max(self.wanted);
            self.calm_for = 0.0;
        }
    }

    /// Schedules the notes of one sixteenth.
    fn sequence(&mut self) {
        let step = self.step % STEPS_PER_BAR;
        if step == 0 && self.step > 0 {
            self.bar += 1;
            if self.bar.is_multiple_of(PHRASE) {
                self.compose();
            }
        }
        self.follow(step);
        let last_bar = self.bar % PHRASE == PHRASE - 1;
        let kit_kick = self.kit.kick.clone();
        let snare = self.kit.snare.clone();
        let hat = self.kit.hat.clone();
        let anvil = self.kit.anvil.clone();
        let tom = self.kit.tom.clone();
        let bass = self.kit.bass.clone();
        let chug = self.kit.chug.clone();
        let pad = self.kit.pad.clone();
        let bell = self.kit.bell.clone();
        let crash = self.kit.crash.clone();

        if self.crash_due {
            self.crash_due = false;
            self.play(&crash, 1.0, 0.3, 0.0);
            self.play(&anvil, self.pitch(0, -1), 0.3, 0.0);
        }
        match self.playing {
            Intensity::Calm => {
                // A breathing chord now and then, a few bells, much silence.
                if step == 0 && self.bar.is_multiple_of(2) && self.rng.f32() < 0.6 {
                    let degree = [0, 5, 3, 6][self.rng.usize(..4)];
                    self.play(&pad, self.pitch(degree, 0), 0.13, -0.3);
                    self.play(&pad, self.pitch(degree + 2, 0), 0.09, 0.3);
                }
                if step.is_multiple_of(4) && self.rng.f32() < 0.09 {
                    let degree = self.rng.i32(0..10);
                    let pan = self.rng.f32() * 1.4 - 0.7;
                    self.play(&bell, self.pitch(degree, 0), 0.1, pan);
                }
                if step == 8 && self.rng.f32() < 0.12 {
                    self.play(&tom, self.pitch(0, -1), 0.18, 0.0);
                }
            }
            Intensity::Alert => {
                if step == 0 || step == 10 {
                    self.play(&kit_kick, 1.0, 0.34, 0.0);
                }
                if step % 4 == 2 {
                    self.play(&hat, 1.0, 0.09, 0.4);
                }
                if step.is_multiple_of(8) || (step == 14 && self.rng.bool()) {
                    self.play(&bass, self.pitch(0, 0), 0.26, 0.0);
                }
                if step == 12 && self.bar % 2 == 1 {
                    self.play(&anvil, self.pitch(4, -1), 0.14, -0.5);
                }
                if step == 0 && self.bar % PHRASE == 2 {
                    self.play(&pad, self.pitch(1, 0), 0.1, 0.0);
                }
            }
            Intensity::Combat | Intensity::Frenzy => {
                let frenzy = self.playing == Intensity::Frenzy;
                let (kick_line, snare_line) = if frenzy {
                    FRENZY[self.groove % FRENZY.len()]
                } else {
                    GROOVES[self.groove]
                };
                // The last beat of a phrase rolls into the next.
                if last_bar && step >= 12 {
                    self.play(&tom, 1.6 - (step - 12) as f32 * 0.25, 0.4, 0.2);
                } else {
                    if hit(kick_line, step) {
                        self.play(&kit_kick, 1.0, 0.55, 0.0);
                    }
                    if hit(snare_line, step) {
                        self.play(&snare, 1.0, 0.38, 0.05);
                    }
                }
                if step.is_multiple_of(2) || (frenzy && self.rng.f32() < 0.5) {
                    let gain = if step.is_multiple_of(4) { 0.13 } else { 0.08 };
                    self.play(&hat, 1.0, gain, 0.35);
                }
                if let Some(degree) = self.riff[step as usize] {
                    self.play(&bass, self.pitch(degree, 0), 0.34, 0.0);
                    if frenzy || step % 8 < 4 || self.bar % PHRASE >= 2 {
                        self.play(&chug, self.pitch(degree, 0), 0.2, -0.35);
                        self.play(&chug, self.pitch(degree, 0) * 1.008, 0.2, 0.35);
                    }
                }
                if step == 4 && self.bar.is_multiple_of(2) {
                    self.play(&anvil, self.pitch(0, 0), 0.12, -0.6);
                }
                if frenzy && step.is_multiple_of(4) && self.bar % PHRASE >= 2 {
                    let degree = self.riff[((step + 6) % 16) as usize].unwrap_or(4);
                    self.play(&bell, self.pitch(degree + 7, 0), 0.1, 0.4);
                }
                if frenzy && step == 0 && self.bar.is_multiple_of(2) {
                    self.play(&crash, 1.0, 0.14, 0.0);
                }
            }
        }
    }

    /// The next stereo frame.
    pub fn frame(&mut self) -> (f32, f32) {
        if self.until_step <= 0.0 {
            self.sequence();
            self.step = self.step.wrapping_add(1);
            self.until_step += RATE as f32 * 60.0 / BPM / 4.0;
        }
        self.until_step -= 1.0;
        if self.wanted < self.playing {
            self.calm_for += 1.0 / RATE as f32;
        } else {
            self.calm_for = 0.0;
        }
        let (mut left, mut right) = (0.0, 0.0);
        self.notes.retain_mut(|note| {
            let i = note.at as usize;
            let Some(&a) = note.data.get(i) else {
                return false;
            };
            let b = note.data.get(i + 1).copied().unwrap_or(0.0);
            let sample = a + (b - a) * note.at.fract();
            left += sample * note.left;
            right += sample * note.right;
            note.at += note.rate;
            true
        });
        (left * LEVEL, right * LEVEL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(music: &mut Music, seconds: f32) -> Vec<f32> {
        (0..(seconds * RATE as f32) as usize)
            .map(|_| music.frame().0)
            .collect()
    }

    /// Danger raises the music at once and calm lowers it only gradually.
    #[test]
    fn the_score_follows_the_danger() {
        let mut music = Music::new(1);
        music.direct(Intensity::Combat, 0);
        play(&mut music, 1.0);
        assert_eq!(music.playing(), Intensity::Combat);
        music.direct(Intensity::Calm, 0);
        play(&mut music, 2.0);
        assert_eq!(music.playing(), Intensity::Combat);
        play(&mut music, 20.0);
        assert_eq!(music.playing(), Intensity::Calm);
    }

    /// The quiet score must breathe: no drone holding on for seconds on end.
    #[test]
    fn the_calm_score_leaves_silence() {
        let mut music = Music::new(3);
        let samples = play(&mut music, 40.0);
        let quiet = samples
            .chunks(RATE as usize / 4)
            .filter(|c| c.iter().all(|s| s.abs() < 0.004))
            .count();
        assert!(quiet > 20, "only {quiet} quiet quarter seconds");
    }
}
