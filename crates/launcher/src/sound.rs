// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
use rodio::buffer::SamplesBuffer;
use rodio::{OutputStream, Sink};
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;

const SAMPLE_RATE: u32 = 44_100;

#[derive(Debug, Clone, Copy)]
enum UiSound {
    Move,
    Confirm,
    Back,
}

/// Non-blocking procedural console UI sound player backed by a dedicated audio thread.
#[derive(Clone)]
pub struct UiSoundPlayer {
    tx: mpsc::Sender<UiSound>,
    enabled: Arc<AtomicBool>,
}

impl UiSoundPlayer {
    pub fn new(initial_enabled: bool) -> Self {
        let enabled = Arc::new(AtomicBool::new(initial_enabled));
        let (tx, rx) = mpsc::channel::<UiSound>();

        thread::spawn(move || {
            let Ok((_stream, handle)) = OutputStream::try_default() else {
                while rx.recv().is_ok() {}
                return;
            };

            while let Ok(sound) = rx.recv() {
                if let Ok(sink) = Sink::try_new(&handle) {
                    let samples = match sound {
                        UiSound::Move => synth_tone(680.0, 0.040, 0.06, false),
                        UiSound::Confirm => {
                            let mut s = synth_tone(523.25, 0.060, 0.07, true);
                            s.extend(synth_tone(659.25, 0.115, 0.075, true));
                            s
                        }
                        UiSound::Back => {
                            let mut s = synth_tone(440.0, 0.045, 0.055, false);
                            s.extend(synth_tone(329.63, 0.080, 0.055, false));
                            s
                        }
                    };
                    sink.append(SamplesBuffer::new(1, SAMPLE_RATE, samples));
                    sink.detach();
                }
            }
        });

        Self { tx, enabled }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.store(enabled, Ordering::Relaxed);
    }

    pub fn play_move(&self) {
        if self.enabled.load(Ordering::Relaxed) {
            let _ = self.tx.send(UiSound::Move);
        }
    }

    pub fn play_confirm(&self) {
        if self.enabled.load(Ordering::Relaxed) {
            let _ = self.tx.send(UiSound::Confirm);
        }
    }

    pub fn play_back(&self) {
        if self.enabled.load(Ordering::Relaxed) {
            let _ = self.tx.send(UiSound::Back);
        }
    }
}

fn synth_tone(freq_hz: f32, duration_secs: f32, gain: f32, warm_harmonic: bool) -> Vec<f32> {
    let total = ((SAMPLE_RATE as f32) * duration_secs).max(1.0) as usize;
    let attack = (total / 10).max(1);
    let mut out = Vec::with_capacity(total);
    for i in 0..total {
        let t = i as f32 / SAMPLE_RATE as f32;
        let prog = i as f32 / total as f32;
        let env = if i < attack {
            i as f32 / attack as f32
        } else {
            (1.0 - prog).powf(1.8)
        };
        let fundamental = (TAU * freq_hz * t).sin();
        let sample = if warm_harmonic {
            fundamental * 0.8 + (TAU * freq_hz * 2.0 * t).sin() * 0.2
        } else {
            fundamental
        };
        out.push(sample * env * gain);
    }
    out
}
