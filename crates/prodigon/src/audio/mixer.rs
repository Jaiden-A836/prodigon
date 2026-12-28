//! One real time stereo stream that mixes every effect with the soundtrack.

use std::{
    num::NonZero,
    sync::{Arc, Mutex},
    time::Duration,
};

use bevy::{
    audio::{Decodable, Source},
    prelude::*,
    reflect::TypePath,
};

use super::{
    music::{Intensity, Music, Theme},
    synth::RATE,
};

/// Most effects sounding at once before the quietest is dropped.
const MAX_VOICES: usize = 32;
/// Frames between looks at the command queue.
const POLL: u32 = 128;
/// Most commands left waiting; only a missing audio device lets them pile up.
const MAX_QUEUED: usize = 256;

/// An instruction for the mixer.
pub enum Command {
    Play {
        data: Arc<[f32]>,
        left: f32,
        right: f32,
        /// Playback speed, which also shifts the pitch.
        rate: f32,
    },
    Score {
        theme: Theme,
        intensity: Intensity,
        key: i32,
    },
    Volume {
        effects: f32,
        music: f32,
    },
}

/// The queue shared between the game and the audio thread.
pub type Inbox = Arc<Mutex<Vec<Command>>>;

/// Forgets stale sounds and scores from a queue that is not being read. The
/// score is resent every second; volume is only sent when it changes.
pub fn trim(queue: &mut Vec<Command>) {
    if queue.len() >= MAX_QUEUED {
        queue.retain(|command| matches!(command, Command::Volume { .. }));
    }
}

struct Voice {
    data: Arc<[f32]>,
    at: f32,
    rate: f32,
    left: f32,
    right: f32,
}

/// Turns commands into samples.
pub struct Mixer {
    inbox: Inbox,
    voices: Vec<Voice>,
    music: Music,
    effects_volume: f32,
    music_volume: f32,
    until_poll: u32,
    pending: Option<f32>,
}

/// Keeps loud moments loud without harsh clipping.
fn limit(sample: f32) -> f32 {
    let magnitude = sample.abs();
    if magnitude <= 0.7 {
        sample
    } else {
        sample.signum() * (0.7 + 0.29 * ((magnitude - 0.7) / 0.29).tanh())
    }
}

impl Mixer {
    pub fn new(inbox: Inbox) -> Self {
        Self {
            inbox,
            voices: Vec::new(),
            music: Music::new(fastrand::u64(..)),
            effects_volume: 0.0,
            music_volume: 0.0,
            until_poll: 0,
            pending: None,
        }
    }

    /// Takes in the commands sent by the game.
    fn poll(&mut self) {
        // Never wait on the game thread; the queue is read again shortly.
        let Ok(mut inbox) = self.inbox.try_lock() else {
            return;
        };
        for command in inbox.drain(..) {
            match command {
                Command::Play {
                    data,
                    left,
                    right,
                    rate,
                } => {
                    if self.voices.len() >= MAX_VOICES {
                        // The oldest of the quietest makes way.
                        let loud = |v: &Voice| v.left.max(v.right);
                        let quietest = (0..self.voices.len()).min_by(|&a, &b| {
                            loud(&self.voices[a]).total_cmp(&loud(&self.voices[b]))
                        });
                        if let Some(index) = quietest {
                            self.voices.remove(index);
                        }
                    }
                    self.voices.push(Voice {
                        data,
                        at: 0.0,
                        rate,
                        left,
                        right,
                    });
                }
                Command::Score {
                    theme,
                    intensity,
                    key,
                } => self.music.direct(theme, intensity, key),
                Command::Volume { effects, music } => {
                    self.effects_volume = effects;
                    self.music_volume = music;
                }
            }
        }
    }

    /// The next stereo frame.
    pub fn frame(&mut self) -> (f32, f32) {
        if self.until_poll == 0 {
            self.until_poll = POLL;
            self.poll();
        }
        self.until_poll -= 1;
        let (music_left, music_right) = self.music.frame();
        let (mut left, mut right) = (0.0, 0.0);
        self.voices.retain_mut(|voice| {
            let i = voice.at as usize;
            let Some(&a) = voice.data.get(i) else {
                return false;
            };
            let b = voice.data.get(i + 1).copied().unwrap_or(0.0);
            let sample = a + (b - a) * voice.at.fract();
            left += sample * voice.left;
            right += sample * voice.right;
            voice.at += voice.rate;
            true
        });
        (
            limit(left * self.effects_volume + music_left * self.music_volume),
            limit(right * self.effects_volume + music_right * self.music_volume),
        )
    }
}

impl Iterator for Mixer {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(right) = self.pending.take() {
            return Some(right);
        }
        let (left, right) = self.frame();
        self.pending = Some(right);
        Some(left)
    }
}

impl Source for Mixer {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> NonZero<u16> {
        const STEREO: NonZero<u16> = NonZero::new(2).expect("two is not zero");
        STEREO
    }

    fn sample_rate(&self) -> NonZero<u32> {
        const SAMPLES: NonZero<u32> = NonZero::new(RATE).expect("the rate is not zero");
        SAMPLES
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// The endless asset that Bevy plays.
#[derive(Asset, TypePath)]
pub struct MixerStream(pub Inbox);

impl Decodable for MixerStream {
    type Decoder = Mixer;

    fn decoder(&self) -> Mixer {
        Mixer::new(self.0.clone())
    }
}
