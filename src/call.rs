//! A call's sound. Opus is this client's choice: the service carries each
//! frame without looking at it (`apps.md#the-local-interface`).
//!
//! A frame on the wire is a four-byte sequence number and an Opus packet of
//! 20 ms at 48 kHz, mono.
//!
//! With `CARDINAL_UI_AUDIO=tone:<hz>:<file>` no sound device is touched: the
//! call sends a tone, and writes what it heard to `<file>`. Tests use this, so
//! that they never open a microphone.

use std::collections::{BTreeMap, VecDeque};
use std::f32::consts::PI;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde_json::json;

use crate::service;

const RATE: u32 = 48_000;
const FRAME: usize = 960;
/// How long to hold sound before playing, against uneven arrival.
const HOLD_FRAMES: usize = 3;
/// How many frames may arrive ahead of one that is missing before it is
/// given up for lost.
const WAIT_FOR_LOST: usize = 3;

/// Puts frames back in order, and says which are lost.
#[derive(Default)]
pub struct Jitter {
    next: Option<u32>,
    held: BTreeMap<u32, Vec<u8>>,
}

impl Jitter {
    /// Takes a frame, and gives what can now be played: `None` for a lost one.
    pub fn push(&mut self, seq: u32, frame: Vec<u8>) -> Vec<Option<Vec<u8>>> {
        let next = *self.next.get_or_insert(seq);
        if seq < next {
            return Vec::new();
        }
        self.held.insert(seq, frame);
        let mut out = Vec::new();
        let mut next = next;
        loop {
            if let Some(f) = self.held.remove(&next) {
                out.push(Some(f));
                next += 1;
            } else if self.held.len() > WAIT_FOR_LOST {
                out.push(None);
                next += 1;
            } else {
                break;
            }
        }
        self.next = Some(next);
        out
    }
}

type Samples = Arc<Mutex<VecDeque<f32>>>;

/// How much of a frequency is in some sound (Goertzel).
fn strength(samples: &[f32], hz: f32) -> f32 {
    let w = 2.0 * PI * hz / RATE as f32;
    let c = 2.0 * w.cos();
    let (mut s1, mut s2) = (0.0, 0.0);
    for x in samples {
        let s = x + c * s1 - s2;
        s2 = s1;
        s1 = s;
    }
    let power = s1 * s1 + s2 * s2 - c * s1 * s2;
    power.sqrt() / samples.len().max(1) as f32
}

/// What a test call heard.
#[derive(Default)]
struct Heard {
    frames: AtomicU64,
    lost: AtomicU64,
    late_ms: AtomicU64,
}

/// A call's sound, running until this is dropped.
pub struct CallAudio {
    stop: Arc<AtomicBool>,
    muted: Arc<AtomicBool>,
}

impl CallAudio {
    /// Starts sending and playing.
    pub fn start() -> CallAudio {
        let stop = Arc::new(AtomicBool::new(false));
        let muted = Arc::new(AtomicBool::new(false));
        let (s, m) = (stop.clone(), muted.clone());
        std::thread::spawn(move || {
            if let Err(e) = run(&s, &m) {
                eprintln!("call sound: {e}");
            }
        });
        CallAudio { stop, muted }
    }

    /// Stops sending sound, or starts again.
    pub fn set_muted(&self, muted: bool) {
        self.muted.store(muted, Ordering::Relaxed);
    }
}

impl Drop for CallAudio {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Sound from a microphone, in mono at `RATE`.
fn open_input(to: Samples) -> Result<cpal::Stream, String> {
    let device = cpal::default_host()
        .default_input_device()
        .ok_or("this computer has no microphone")?;
    let config = device.default_input_config().map_err(|e| e.to_string())?;
    let channels = config.channels() as usize;
    let step = config.sample_rate().0 as f32 / RATE as f32;
    let mut at = 0.0f32;
    let mut take = move |data: &[f32]| {
        let mut to = to.lock().unwrap_or_else(|e| e.into_inner());
        while (at as usize) * channels < data.len() {
            let i = (at as usize) * channels;
            let sum: f32 = data[i..(i + channels).min(data.len())].iter().sum();
            to.push_back(sum / channels as f32);
            at += step;
        }
        at -= (data.len() / channels) as f32;
        while to.len() > RATE as usize {
            to.pop_front();
        }
    };
    let ignore = |e| eprintln!("microphone: {e}");
    let stream = match config.sample_format() {
        cpal::SampleFormat::I16 => device.build_input_stream(
            &config.config(),
            move |d: &[i16], _: &_| {
                let f: Vec<f32> = d.iter().map(|s| *s as f32 / 32768.0).collect();
                take(&f);
            },
            ignore,
            None,
        ),
        _ => device.build_input_stream(
            &config.config(),
            move |d: &[f32], _: &_| take(d),
            ignore,
            None,
        ),
    };
    let stream = stream.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

/// Sound to the speakers, from mono at `RATE`.
fn open_output(from: Samples) -> Result<cpal::Stream, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("this computer has no speakers")?;
    let config = device.default_output_config().map_err(|e| e.to_string())?;
    let channels = config.channels() as usize;
    let step = RATE as f32 / config.sample_rate().0 as f32;
    let mut at = 0.0f32;
    let mut last = 0.0f32;
    let mut started = false;
    let mut give = move |data: &mut [f32]| {
        let mut from = from.lock().unwrap_or_else(|e| e.into_inner());
        if !started && from.len() >= HOLD_FRAMES * FRAME {
            started = true;
        }
        for out in data.chunks_mut(channels) {
            if started {
                at += step;
                while at >= 1.0 {
                    at -= 1.0;
                    last = from.pop_front().unwrap_or(0.0);
                }
            }
            out.fill(last);
        }
        if from.is_empty() {
            started = false;
        }
    };
    let ignore = |e| eprintln!("speakers: {e}");
    let stream = match config.sample_format() {
        cpal::SampleFormat::I16 => device.build_output_stream(
            &config.config(),
            move |d: &mut [i16], _: &_| {
                let mut f = vec![0.0; d.len()];
                give(&mut f);
                for (o, s) in d.iter_mut().zip(&f) {
                    *o = (s * 32767.0) as i16;
                }
            },
            ignore,
            None,
        ),
        _ => device.build_output_stream(
            &config.config(),
            move |d: &mut [f32], _: &_| give(d),
            ignore,
            None,
        ),
    };
    let stream = stream.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

fn run(stop: &Arc<AtomicBool>, muted: &AtomicBool) -> Result<(), String> {
    let test = std::env::var("CARDINAL_UI_AUDIO").ok();
    let test: Option<(f32, String)> = test.and_then(|t| {
        let mut parts = t.splitn(3, ':');
        (parts.next()? == "tone").then_some(())?;
        Some((parts.next()?.parse().ok()?, parts.next()?.to_owned()))
    });

    let gone = |e: std::io::Error| e.to_string();
    let mut link = UnixStream::connect(service::socket()).map_err(gone)?;
    writeln!(link, "{}", json!({"cmd": "call-media"})).map_err(gone)?;
    let incoming = link.try_clone().map_err(gone)?;
    incoming
        .set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(gone)?;

    let mic: Samples = Arc::default();
    let speakers: Samples = Arc::default();
    let heard = Arc::new(Heard::default());
    let kept: Arc<Mutex<Vec<f32>>> = Arc::default();

    // Keep these alive for the length of the call.
    let (_input, _output) = if test.is_none() {
        (
            open_input(mic.clone()).ok(),
            Some(open_output(speakers.clone())?),
        )
    } else {
        (None, None)
    };

    let listening = {
        let (stop, speakers, heard, kept) =
            (stop.clone(), speakers.clone(), heard.clone(), kept.clone());
        let testing = test.is_some();
        std::thread::spawn(move || {
            let mut decoder = match opus::Decoder::new(RATE, opus::Channels::Mono) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("call sound: {e}");
                    return;
                }
            };
            let mut jitter = Jitter::default();
            let mut lines = BufReader::new(incoming);
            let mut line = String::new();
            let mut pcm = vec![0f32; FRAME];
            while !stop.load(Ordering::Relaxed) {
                line.clear();
                match lines.read_line(&mut line) {
                    Ok(0) => return,
                    Ok(_) => {}
                    Err(_) => continue,
                }
                let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else {
                    continue;
                };
                let Some(frame) = v["audio"].as_str().and_then(|h| hex::decode(h).ok()) else {
                    continue;
                };
                if frame.len() < 4 {
                    continue;
                }
                let seq = u32::from_be_bytes([frame[0], frame[1], frame[2], frame[3]]);
                for play in jitter.push(seq, frame[4..].to_vec()) {
                    let decoded = match &play {
                        Some(f) => decoder.decode_float(f, &mut pcm, false),
                        None => {
                            heard.lost.fetch_add(1, Ordering::Relaxed);
                            decoder.decode_float(&[], &mut pcm, false)
                        }
                    };
                    let Ok(n) = decoded else { continue };
                    heard.frames.fetch_add(1, Ordering::Relaxed);
                    if testing {
                        kept.lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .extend_from_slice(&pcm[..n]);
                    } else {
                        let mut to = speakers.lock().unwrap_or_else(|e| e.into_inner());
                        to.extend(pcm[..n].iter().copied());
                    }
                }
            }
        })
    };

    let mut encoder = opus::Encoder::new(RATE, opus::Channels::Mono, opus::Application::Voip)
        .map_err(|e| e.to_string())?;
    encoder
        .set_bitrate(opus::Bitrate::Bits(32_000))
        .map_err(|e| e.to_string())?;
    let mut seq = 0u32;
    let mut phase = 0f32;
    let mut out = [0u8; 400];
    let mut pcm = vec![0f32; FRAME];
    let begin = Instant::now();
    while !stop.load(Ordering::Relaxed) {
        let due = begin + Duration::from_millis(u64::from(seq) * 20);
        if let Some(wait) = due.checked_duration_since(Instant::now()) {
            std::thread::sleep(wait);
        }
        match &test {
            Some((hz, _)) => {
                for s in pcm.iter_mut() {
                    *s = 0.3 * phase.sin();
                    phase = (phase + 2.0 * PI * hz / RATE as f32) % (2.0 * PI);
                }
            }
            None => {
                let mut from = mic.lock().unwrap_or_else(|e| e.into_inner());
                if from.len() < FRAME {
                    drop(from);
                    seq += 1;
                    continue;
                }
                for s in pcm.iter_mut() {
                    *s = from.pop_front().unwrap_or(0.0);
                }
            }
        }
        seq += 1;
        if muted.load(Ordering::Relaxed) {
            pcm.fill(0.0);
        }
        let n = encoder
            .encode_float(&pcm, &mut out)
            .map_err(|e| e.to_string())?;
        let mut frame = (seq - 1).to_be_bytes().to_vec();
        frame.extend_from_slice(&out[..n]);
        let line = json!({"audio": hex::encode(&frame)});
        if writeln!(link, "{line}").is_err() {
            break;
        }
    }
    let _ = link.shutdown(std::net::Shutdown::Both);
    let _ = listening.join();

    if let Some((hz, file)) = test {
        let sound = kept.lock().unwrap_or_else(|e| e.into_inner());
        let tones: Vec<serde_json::Value> = [300.0f32, 440.0, 660.0, 880.0, hz]
            .iter()
            .map(|t| json!({"hz": t, "strength": strength(&sound, *t)}))
            .collect();
        let report = json!({
            "sent": seq,
            "frames": heard.frames.load(Ordering::Relaxed),
            "lost": heard.lost.load(Ordering::Relaxed),
            "late_ms": heard.late_ms.load(Ordering::Relaxed),
            "tones": tones,
        });
        std::fs::write(file, report.to_string()).map_err(gone)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seqs(out: &[Option<Vec<u8>>]) -> Vec<Option<u8>> {
        out.iter().map(|f| f.as_ref().map(|v| v[0])).collect()
    }

    #[test]
    fn frames_in_order_pass_straight_through() {
        let mut j = Jitter::default();
        assert_eq!(seqs(&j.push(5, vec![5])), vec![Some(5)]);
        assert_eq!(seqs(&j.push(6, vec![6])), vec![Some(6)]);
    }

    #[test]
    fn a_frame_out_of_order_is_put_back() {
        let mut j = Jitter::default();
        j.push(0, vec![0]);
        assert!(j.push(2, vec![2]).is_empty());
        assert_eq!(seqs(&j.push(1, vec![1])), vec![Some(1), Some(2)]);
    }

    #[test]
    fn a_lost_frame_is_given_up_on() {
        let mut j = Jitter::default();
        j.push(0, vec![0]);
        for n in 2..5 {
            assert!(j.push(n, vec![n as u8]).is_empty());
        }
        let out = j.push(5, vec![5]);
        assert_eq!(seqs(&out), vec![None, Some(2), Some(3), Some(4), Some(5)]);
    }

    #[test]
    fn a_frame_too_late_is_dropped() {
        let mut j = Jitter::default();
        j.push(5, vec![5]);
        assert!(j.push(4, vec![4]).is_empty());
    }

    #[test]
    fn a_tone_can_be_told_from_another() {
        let sound: Vec<f32> = (0..9600)
            .map(|n| (2.0 * PI * 440.0 * n as f32 / RATE as f32).sin())
            .collect();
        assert!(strength(&sound, 440.0) > 10.0 * strength(&sound, 880.0));
    }
}
