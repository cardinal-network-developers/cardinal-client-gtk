//! A call's sound. Opus is this client's choice: the service carries each
//! frame without looking at it (`apps.md#the-local-interface`).
//!
//! A frame on the wire is a four-byte sequence number and an Opus packet of
//! 20 ms at 48 kHz, mono.
//!
//! With `CARDINAL_UI_AUDIO=tone:<hz>:<file>` no sound device is touched: the
//! call sends a tone, and writes what it heard to `<file>`. Tests use this, so
//! that they never open a microphone.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::f32::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample};
use serde_json::json;
use socket2::Socket;

use cardinal_interface::typed::{Ask, Streamed};
use cardinal_interface::{
    AudioFrame, CallMediaArgs, CameraFrame, Frame, KeyFrame, LevelFrame, OtherFrame,
    ViewportFrame,
};

use crate::records;
use crate::service;

const RATE: u32 = 48_000;
const FRAME: usize = 960;
/// How long to hold sound before playing, against uneven arrival.
const HOLD_FRAMES: usize = 3;
/// How many frames may arrive ahead of one that is missing before it is
/// given up for lost.
const WAIT_FOR_LOST: usize = 3;
/// The most sound held for sending: a microphone ahead of the clock would
/// otherwise build a delay.
const MOST_HELD: usize = 6;
/// How often the microphone is checked for sound.
const LISTEN_EVERY: Duration = Duration::from_secs(2);
/// Quieter than any real room: a microphone this quiet is off or muted.
const SILENT: f32 = 1e-4;
/// In a group call, a frame quieter than this is silence, and is not sent
/// (`clients.md`), once speech has been gone for `HANGOVER` frames.
const VOICE: f32 = 0.003;
const HANGOVER: u32 = 20;
/// How much playing a delay is watched over before any of it is let go.
const WATCH: usize = RATE as usize;

/// What the call page says when this computer's sound goes wrong.
pub const NO_MICROPHONE: &str =
    "Cardinal Contact cannot use this computer's microphone, so they cannot hear you.";
pub const NO_SPEAKERS: &str =
    "Cardinal Contact cannot use this computer's speakers, so you cannot hear them.";
pub const QUIET_MICROPHONE: &str =
    "No sound is coming from your microphone. Check that it is on and not muted.";

/// Further than any reordering goes: a second of frames.
const FAR: u32 = 50;

/// Puts frames back in order, and says which are lost.
///
/// A frame far ahead of the one awaited begins afresh there, and so does one
/// far behind that others follow one after another: the other window started
/// its sound again, numbered from anywhere. One far behind alone is only
/// late. So what one frame says its number is costs no more than [`FAR`]
/// frames of loss.
#[derive(Default)]
pub struct Jitter {
    next: Option<u32>,
    held: BTreeMap<u32, Vec<u8>>,
    /// The last frame from long ago, and how many came one after another
    /// up to it.
    behind: Option<(u32, usize)>,
}

impl Jitter {
    /// Takes a frame, and gives what can now be played: `None` for a lost one.
    pub fn push(&mut self, seq: u32, frame: Vec<u8>) -> Vec<Option<Vec<u8>>> {
        if let Some(next) = self.next.filter(|n| n.abs_diff(seq) > FAR) {
            if seq < next {
                let run = match self.behind {
                    Some((last, run)) if last.checked_add(1) == Some(seq) => run + 1,
                    _ => 1,
                };
                self.behind = Some((seq, run));
                if run <= WAIT_FOR_LOST {
                    return Vec::new();
                }
            }
            self.held.clear();
            self.next = None;
        }
        self.behind = None;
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
                next = next.wrapping_add(1);
            } else if self.held.len() > WAIT_FOR_LOST {
                out.push(None);
                next = next.wrapping_add(1);
            } else {
                break;
            }
        }
        self.next = Some(next);
        out
    }
}

type Samples = Arc<Mutex<VecDeque<f32>>>;

/// Keeps a call's delay short. Sound is held against frames that come
/// unevenly; but after a stall the frames held up come all at once, and
/// without this they would be played that late for the rest of the call.
/// Over each second of playing, the least that was held is cushion that was
/// never needed: past the hold and a frame more, it goes.
pub struct Lag {
    keep: usize,
    least: Option<usize>,
    taken: usize,
}

impl Default for Lag {
    /// For the speakers: the hold is kept.
    fn default() -> Lag {
        Lag::keeping(HOLD_FRAMES * FRAME)
    }
}

impl Lag {
    /// Keeping `keep` samples as cushion.
    pub fn keeping(keep: usize) -> Lag {
        Lag {
            keep,
            least: None,
            taken: 0,
        }
    }

    /// The speakers took `took` samples, leaving `held`: how many to let go
    /// from the front.
    pub fn after(&mut self, held: usize, took: usize) -> usize {
        self.least = Some(self.least.map_or(held, |l| l.min(held)));
        self.taken += took;
        if self.taken < WATCH {
            return 0;
        }
        let least = self.least.take().unwrap_or(0);
        self.taken = 0;
        if least > self.keep + FRAME {
            least - self.keep
        } else {
            0
        }
    }
}

/// Puts each voice of a group call into the sound to be played, at its own
/// place, summed with the others: the speakers take from the front, and
/// count what they took in `played`.
#[derive(Default)]
pub struct Mixer {
    /// Where each voice's next sound goes, counted from the call's start.
    next: std::collections::HashMap<String, u64>,
}

impl Mixer {
    pub fn add(&mut self, to: &mut VecDeque<f32>, played: u64, voice: &str, pcm: &[f32]) {
        let end = played + to.len() as u64;
        let held = (HOLD_FRAMES * FRAME) as u64;
        let at = self.next.entry(voice.to_owned()).or_insert(end);
        // Behind what has been played, or too far ahead: it starts again
        // where the sound is now.
        if *at < played || *at > end + held {
            *at = end.min(played + held).max(played);
        }
        for (i, s) in pcm.iter().enumerate() {
            let idx = (*at - played) as usize + i;
            if idx < to.len() {
                to[idx] = (to[idx] + s).clamp(-1.0, 1.0);
            } else {
                while to.len() < idx {
                    to.push_back(0.0);
                }
                to.push_back(*s);
            }
        }
        *at += pcm.len() as u64;
    }
}

/// How much of a frequency is in some sound, frame by frame (Goertzel), so
/// that a tone still counts where frames were dropped between. Each frame is
/// windowed (Hann), so that one tone does not leak into the measure of another.
fn strength(samples: &[f32], hz: f32) -> f32 {
    let w = 2.0 * PI * hz / RATE as f32;
    let c = 2.0 * w.cos();
    let frames = samples.chunks_exact(FRAME);
    let n = frames.len().max(1) as f32;
    frames
        .map(|frame| {
            let (mut s1, mut s2) = (0.0, 0.0);
            for (i, x) in frame.iter().enumerate() {
                let hann = 0.5 - 0.5 * (2.0 * PI * i as f32 / FRAME as f32).cos();
                let s = x * hann + c * s1 - s2;
                s2 = s1;
                s1 = s;
            }
            let power = s1 * s1 + s2 * s2 - c * s1 * s2;
            power.max(0.0).sqrt() / FRAME as f32
        })
        .sum::<f32>()
        / n
}

/// What a test call heard.
#[derive(Default)]
struct Heard {
    frames: AtomicU64,
    lost: AtomicU64,
    late_ms: AtomicU64,
}

/// What has gone wrong with this computer's sound, worst first.
#[derive(Default)]
struct Trouble {
    microphone: Option<&'static str>,
    speakers: Option<&'static str>,
    quiet: bool,
}

type Troubles = Arc<Mutex<Trouble>>;

fn note(trouble: &Troubles, change: impl FnOnce(&mut Trouble)) {
    change(&mut trouble.lock().unwrap_or_else(|e| e.into_inner()));
}

/// A call's sound, running until this is dropped.
pub struct CallAudio {
    stop: Arc<AtomicBool>,
    muted: Arc<AtomicBool>,
    trouble: Troubles,
    /// The call's video, where it has some.
    pub video: Option<Arc<CallVideo>>,
}

/// The name a draft format goes by until its document is published
/// (core `proposals/video.md`).
#[cfg(test)]
pub fn draft_format(short: &str) -> String {
    hex::encode(draft_format_bytes(short))
}

/// The video format's name as a frame carries it.
fn video_format() -> [u8; 32] {
    *blake3::hash(format!("cardinal draft format: {VIDEO_FORMAT}").as_bytes()).as_bytes()
}

/// The same, as the bytes it is.
pub fn draft_format_bytes(short: &str) -> Vec<u8> {
    blake3::hash(format!("cardinal draft format: {short}").as_bytes())
        .as_bytes()
        .to_vec()
}

/// The draft names of the formats this window offers and takes.
pub const VOICE_FORMAT: &str = "voice 1";
pub const VIDEO_FORMAT: &str = "video vp8 1";

/// A call's video: whether this person's camera is on, and the newest
/// picture each way, for the window to show.
#[derive(Default)]
pub struct CallVideo {
    pub camera: AtomicBool,
    /// Whether the person said to show others' video on this call: until
    /// they do, nothing of theirs is decoded or shown, no viewport is said,
    /// and in a group every sender is asked for nothing (level 0).
    pub show: AtomicBool,
    /// Between two, whether the other side takes video (`call`'s
    /// `they_take`): until it does, this person's camera is not encoded or
    /// sent, though it shows here.
    pub they_take: AtomicBool,
    /// Packets of theirs that came while not shown: none should, since
    /// between two the service is sent none and in a group every sender is
    /// asked for none. Counted for tests, and never decoded.
    pub hidden: AtomicU64,
    pub theirs: Mutex<Option<crate::camera::Frame>>,
    pub mine: Mutex<Option<crate::camera::Frame>>,
    pub trouble: Mutex<Option<String>>,
    /// Pictures shown of theirs, and packets sent of this person's.
    pub shown: AtomicU64,
    pub sent: AtomicU64,
    /// The shape of the area their video is shown in, as the window last
    /// measured it, for the service to tell them (`basics/video.md`).
    pub view: Mutex<Option<(u16, u16)>>,
    /// The shapes those who see this person's video show it in.
    pub viewports: Mutex<crate::viewport::Viewports>,
    /// Viewports said, and heard; for tests.
    pub views_sent: AtomicU64,
    /// What this window last said of its camera to the service, and how
    /// many times it said it; for tests.
    pub camera_said: Mutex<Option<bool>>,
    pub cameras_said: AtomicU64,
    pub views_heard: AtomicU64,
    /// How the window drew the call, for a test's report.
    pub drawn: Mutex<serde_json::Value>,
    /// Whether it is a group call's (`basics/video.md#groups`).
    pub group: bool,
    /// In a group: those on the call as heard, who speaks, who is pinned.
    pub faces: Mutex<crate::faces::Faces>,
    /// In a group: the newest picture of each, by voice.
    pub pictures: Mutex<HashMap<Voice, crate::camera::Frame>>,
    /// In a group: the level the window asks of each, as last laid out.
    pub levels: Mutex<Vec<(Voice, u8)>>,
    /// In a group: whether small and large of this person's are asked for,
    /// and a key picture of either.
    pub asked: Mutex<(bool, bool)>,
    pub key_wanted: [AtomicBool; 2],
    /// This device's link is metered: small at most.
    pub metered: AtomicBool,
    /// For tests: pictures shown of each voice, small and large; the
    /// levels said; key pictures asked of others and made of this person's;
    /// packets sent of each size.
    pub shown_of: Mutex<BTreeMap<String, [u64; 2]>>,
    pub levels_said: Mutex<Vec<(String, u8)>>,
    pub keys_asked: AtomicU64,
    pub keys_made: AtomicU64,
    pub sent_of: [AtomicU64; 2],
}

/// A device on a group call, as the service names it.
pub type Voice = Vec<u8>;

/// The rate each size is sent at, in bits a second.
const SMALL_RATE: u32 = 150_000;
const LARGE_RATE: u32 = 900_000;
/// A group's key pictures come mostly when asked for; unasked, this often.
const GROUP_KEY_EVERY: u32 = 60;
/// A key picture is asked of a sender at most this often for each size.
const KEY_EVERY: Duration = Duration::from_secs(1);
/// A size of someone's not come for this long is let go.
const STREAM_GONE: Duration = Duration::from_secs(5);
/// A smaller size shows in place of a larger only once the larger has
/// stopped for this long, so that the two do not take turns.
const LARGER_FIRST: Duration = Duration::from_millis(500);

/// Locks, through a panic elsewhere.
fn hold<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl CallAudio {
    /// Starts sending and playing; in a group call, sending nothing while
    /// this person is silent.
    pub fn start(group: bool, video: bool) -> CallAudio {
        let stop = Arc::new(AtomicBool::new(false));
        let muted = Arc::new(AtomicBool::new(false));
        let trouble = Troubles::default();
        let video = video.then(|| {
            Arc::new(CallVideo {
                group,
                ..CallVideo::default()
            })
        });
        let (s, m, t, v) = (stop.clone(), muted.clone(), trouble.clone(), video.clone());
        std::thread::spawn(move || {
            if let Err(e) = run(&s, &m, &t, group, v) {
                eprintln!("call sound: {e}");
            }
        });
        CallAudio {
            stop,
            muted,
            trouble,
            video,
        }
    }

    /// Stops sending sound, or starts again.
    pub fn set_muted(&self, muted: bool) {
        self.muted.store(muted, Ordering::Relaxed);
    }

    /// What the person should know about this computer's sound, if anything.
    pub fn trouble(&self) -> Option<&'static str> {
        let t = self.trouble.lock().unwrap_or_else(|e| e.into_inner());
        t.microphone
            .or(t.speakers)
            .or(t.quiet.then_some(QUIET_MICROPHONE))
    }
}

impl Drop for CallAudio {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// Sound from a microphone, in mono at `RATE`. `loudest` keeps the loudest
/// sample since it was last read, so that a silent microphone can be noticed.
fn open_input(to: Samples, loudest: Arc<AtomicU32>) -> Result<cpal::Stream, String> {
    let device = cpal::default_host()
        .default_input_device()
        .ok_or("this computer has no microphone")?;
    let config = device.default_input_config().map_err(|e| e.to_string())?;
    let channels = config.channels() as usize;
    let step = config.sample_rate().0 as f32 / RATE as f32;
    let mut at = 0.0f32;
    let take = move |data: &[f32]| {
        let peak = data.iter().fold(0.0f32, |m, s| m.max(s.abs()));
        // Bits of non-negative floats sort as the floats do.
        loudest.fetch_max(peak.to_bits(), Ordering::Relaxed);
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
    let c = &config.config();
    let stream = match config.sample_format() {
        SampleFormat::I8 => input::<i8>(&device, c, take),
        SampleFormat::I16 => input::<i16>(&device, c, take),
        SampleFormat::I32 => input::<i32>(&device, c, take),
        SampleFormat::I64 => input::<i64>(&device, c, take),
        SampleFormat::U8 => input::<u8>(&device, c, take),
        SampleFormat::U16 => input::<u16>(&device, c, take),
        SampleFormat::U32 => input::<u32>(&device, c, take),
        SampleFormat::U64 => input::<u64>(&device, c, take),
        SampleFormat::F32 => input::<f32>(&device, c, take),
        SampleFormat::F64 => input::<f64>(&device, c, take),
        other => return Err(format!("the microphone gives {other} samples")),
    };
    let stream = stream.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

/// An input stream in the device's own sample format, handed on as floats.
fn input<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut take: impl FnMut(&[f32]) + Send + 'static,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let mut floats = Vec::new();
    device.build_input_stream(
        config,
        move |d: &[T], _: &_| {
            floats.clear();
            floats.extend(d.iter().map(|s| s.to_sample::<f32>()));
            take(&floats);
        },
        |e| eprintln!("microphone: {e}"),
        None,
    )
}

/// Sound to the speakers, from mono at `RATE`.
fn open_output(from: Samples, played: Arc<AtomicU64>) -> Result<cpal::Stream, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("this computer has no speakers")?;
    let config = device.default_output_config().map_err(|e| e.to_string())?;
    let channels = config.channels() as usize;
    let step = RATE as f32 / config.sample_rate().0 as f32;
    let mut at = 0.0f32;
    let mut last = 0.0f32;
    let mut started = false;
    let mut lag = Lag::default();
    let give = move |data: &mut [f32]| {
        let mut from = from.lock().unwrap_or_else(|e| e.into_inner());
        if !started && from.len() >= HOLD_FRAMES * FRAME {
            started = true;
        }
        let mut took = 0;
        for out in data.chunks_mut(channels) {
            if started {
                at += step;
                while at >= 1.0 {
                    at -= 1.0;
                    if let Some(s) = from.pop_front() {
                        took += 1;
                        last = s;
                    } else {
                        last = 0.0;
                    }
                }
            }
            out.fill(last);
        }
        if started {
            let late = lag.after(from.len(), took).min(from.len());
            from.drain(..late);
            took += late;
        }
        // What was let go counts as played, so the mixer's places still hold.
        played.fetch_add(took as u64, Ordering::Relaxed);
        if from.is_empty() {
            started = false;
            lag = Lag::default();
        }
    };
    let c = &config.config();
    let stream = match config.sample_format() {
        SampleFormat::I8 => output::<i8>(&device, c, give),
        SampleFormat::I16 => output::<i16>(&device, c, give),
        SampleFormat::I32 => output::<i32>(&device, c, give),
        SampleFormat::I64 => output::<i64>(&device, c, give),
        SampleFormat::U8 => output::<u8>(&device, c, give),
        SampleFormat::U16 => output::<u16>(&device, c, give),
        SampleFormat::U32 => output::<u32>(&device, c, give),
        SampleFormat::U64 => output::<u64>(&device, c, give),
        SampleFormat::F32 => output::<f32>(&device, c, give),
        SampleFormat::F64 => output::<f64>(&device, c, give),
        other => return Err(format!("the speakers take {other} samples")),
    };
    let stream = stream.map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

/// An output stream in the device's own sample format, filled as floats.
fn output<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut give: impl FnMut(&mut [f32]) + Send + 'static,
) -> Result<cpal::Stream, cpal::BuildStreamError>
where
    T: SizedSample + FromSample<f32>,
{
    let mut floats = Vec::new();
    device.build_output_stream(
        config,
        move |d: &mut [T], _: &_| {
            floats.clear();
            floats.resize(d.len(), 0.0);
            give(&mut floats);
            for (o, s) in d.iter_mut().zip(&floats) {
                *o = T::from_sample(*s);
            }
        },
        |e| eprintln!("speakers: {e}"),
        None,
    )
}

/// Sends this person's camera while it is on, as frames of the video
/// format, the whole picture (`sent_cut`), and keeps it for the window.
fn send_video(stop: &AtomicBool, video: &CallVideo, link: &Socket) {
    use crate::camera::{CallCamera, Encoder, VIDEO_HEIGHT, VIDEO_WIDTH};
    if video.group {
        return send_group_video(stop, video, link);
    }
    let format = video_format();
    let forced = sent_size_for_tests();
    let mut camera: Option<CallCamera> = None;
    let mut encoder: Option<Encoder> = None;
    let mut told: Option<(u16, u16)> = None;
    while !stop.load(Ordering::Relaxed) {
        if tell_view(video, link, &mut told).is_err() || tell_camera(video, link).is_err() {
            return;
        }
        if !video.camera.load(Ordering::Relaxed) {
            camera = None;
            encoder = None;
            *hold(&video.mine) = None;
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }
        if camera.is_none() {
            match CallCamera::start(VIDEO_WIDTH, VIDEO_HEIGHT) {
                Ok(c) => {
                    camera = Some(c);
                    *hold(&video.trouble) = None;
                }
                Err(e) => {
                    *hold(&video.trouble) = Some(e);
                    video.camera.store(false, Ordering::Relaxed);
                    continue;
                }
            }
        }
        let Some(c) = &camera else { continue };
        // The camera shows here, but is encoded and sent only while the
        // other side takes video (`basics/video.md`): a new stream, with a
        // key picture, each time they start.
        let sends = video.they_take.load(Ordering::Relaxed);
        if !sends {
            encoder = None;
        }
        if let Some(f) = c.frame(Duration::from_millis(20)) {
            if !sends {
                *hold(&video.mine) = Some(f);
                continue;
            }
            let (crop, (w, h)) = sent_cut(&f, forced);
            let fits = encoder
                .as_ref()
                .is_some_and(|e| (e.width, e.height) == (w, h));
            if !fits {
                // A new shape is a new stream, which begins with a key picture.
                encoder = match Encoder::start(w, h, PAIR_RATE, PAIR_KEY_EVERY) {
                    Ok(e) => Some(e),
                    Err(e) => {
                        *hold(&video.trouble) = Some(e);
                        None
                    }
                };
            }
            if let Some(e) = &encoder {
                e.push(&crate::viewport::cut(&f, crop, w, h));
            }
            *hold(&video.mine) = Some(f);
        }
        let Some(e) = &encoder else { continue };
        while let Some(packet) = e.packet() {
            let frame = OtherFrame {
                frame: packet.into(),
                format,
                from: None,
                size: None,
            };
            if service::send(link, &frame.message()).is_err() {
                return;
            }
            video.sent.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// The rate a call between two sends its video at, in bits a second, and
/// how often it makes a key picture unasked, the other having no way to ask.
const PAIR_RATE: u32 = 500_000;
const PAIR_KEY_EVERY: u32 = 30;

/// For tests, `CARDINAL_UI_SEND_SIZE`, such as `208x360`: the shape a call
/// between two sends at, whatever the other keeps, as a phone held upright
/// sends, cut from the middle of the camera's picture, never stretched.
fn sent_size_for_tests() -> Option<(i32, i32)> {
    let v = std::env::var("CARDINAL_UI_SEND_SIZE").ok()?;
    let (w, h) = v.split_once('x')?;
    let (w, h): (i32, i32) = (w.parse().ok()?, h.parse().ok()?);
    (w >= 2 && h >= 2).then_some((w & !1, h & !1))
}

/// What of a picture goes to the other on a call between two, and at what
/// size: all of it, at its own pixels, even each way, as the encoder wants,
/// whatever shape they show it in; or for a test the shape it forces. The
/// receiver cuts it to fill its view, and can show it whole: a picture cut
/// before it went could not be (`basics/video.md#viewports` lets a sender
/// cut; this one never does). Their viewport is still heard, for the
/// self-view.
fn sent_cut(
    f: &crate::camera::Frame,
    forced: Option<(i32, i32)>,
) -> (crate::viewport::Crop, (i32, i32)) {
    let source = f64::from(f.width) / f64::from(f.height.max(1));
    if let Some((w, h)) = forced {
        return (
            crate::viewport::Crop::of(source, f64::from(w) / f64::from(h)),
            (w, h),
        );
    }
    (
        crate::viewport::Crop::WHOLE,
        (f.width.max(2) & !1, f.height.max(2) & !1),
    )
}

/// Whether this person's camera is on, said to the service when the call's
/// connection opens and whenever it changes (`basics/video.md#cameras`):
/// the service tells the others, who are asked whether to see it only then.
fn tell_camera(video: &CallVideo, link: &Socket) -> std::io::Result<()> {
    let on = video.camera.load(Ordering::Relaxed);
    let mut said = hold(&video.camera_said);
    if *said != Some(on) {
        service::send(link, &CameraFrame { camera: on }.message())?;
        *said = Some(on);
        video.cameras_said.fetch_add(1, Ordering::Relaxed);
    }
    Ok(())
}

/// This window's viewport, when it first has one and as it changes; the
/// service says it again while the call lasts.
fn tell_view(
    video: &CallVideo,
    link: &Socket,
    told: &mut Option<(u16, u16)>,
) -> std::io::Result<()> {
    // Nothing of theirs is shown until the person says so: nor is the shape
    // it would be shown in said.
    if !video.show.load(Ordering::Relaxed) {
        return Ok(());
    }
    let view = *hold(&video.view);
    if let Some((width, height)) = view.filter(|v| *told != Some(*v)) {
        let frame = ViewportFrame {
            width: width.into(),
            height: height.into(),
            from: None,
        };
        service::send(link, &frame.message())?;
        *told = view;
        video.views_sent.fetch_add(1, Ordering::Relaxed);
    }
    Ok(())
}

/// Sends this person's camera on a group call (`basics/video.md#groups`):
/// each size asked of it, the whole picture, encoded apart, a key picture
/// when one is asked for; and the level this window asks of each sender, as
/// it changes. Each receiver cuts what it shows (`sent_cut`).
fn send_group_video(stop: &AtomicBool, video: &CallVideo, link: &Socket) {
    use crate::camera::{CallCamera, Encoder, GROUP_HEIGHT, GROUP_WIDTH};
    let format = video_format();
    let mut camera: Option<CallCamera> = None;
    let mut zeroed: Vec<Voice> = Vec::new();
    let mut encoders: [Option<Encoder>; 2] = [None, None];
    let mut told: Option<(u16, u16)> = None;
    let mut said: Vec<(Voice, u8)> = Vec::new();
    let send = |f: &dyn Fn() -> Vec<u8>| service::send(link, &f());
    while !stop.load(Ordering::Relaxed) {
        if tell_view(video, link, &mut told).is_err() || tell_camera(video, link).is_err() {
            return;
        }
        let mut levels = hold(&video.levels).clone();
        // Until the person says to show video, every sender is asked for
        // nothing, plainly, once each.
        if !video.show.load(Ordering::Relaxed) {
            for l in levels.iter_mut() {
                l.1 = crate::faces::NONE;
            }
        }
        let mut asks = crate::faces::to_say(&mut said, &levels);
        asks.extend(crate::faces::zeros_to_say(&mut zeroed, &said, &levels));
        for (voice, level) in asks {
            hold(&video.levels_said).push((hex::encode(&voice), level));
            let frame = LevelFrame {
                level: level.into(),
                from: records::voice(&voice),
            };
            if send(&|| frame.message()).is_err() {
                return;
            }
        }
        if !video.camera.load(Ordering::Relaxed) {
            camera = None;
            encoders = [None, None];
            *hold(&video.mine) = None;
            std::thread::sleep(Duration::from_millis(50));
            continue;
        }
        if camera.is_none() {
            match CallCamera::start(GROUP_WIDTH, GROUP_HEIGHT) {
                Ok(c) => {
                    camera = Some(c);
                    *hold(&video.trouble) = None;
                }
                Err(e) => {
                    *hold(&video.trouble) = Some(e);
                    video.camera.store(false, Ordering::Relaxed);
                    continue;
                }
            }
        }
        let Some(c) = &camera else { continue };
        if let Some(f) = c.frame(Duration::from_millis(10)) {
            let (small, large) = *hold(&video.asked);
            let (cw, ch) = (f.width, f.height);
            for (i, wanted) in [small, large].into_iter().enumerate() {
                let size = i as u8 + 1;
                if !wanted {
                    encoders[i] = None;
                    continue;
                }
                let (w, h) = crate::faces::encoded_size(size, cw, ch);
                let fits = encoders[i]
                    .as_ref()
                    .is_some_and(|e| (e.width, e.height) == (w, h));
                if !fits {
                    // A new stream, or a new shape: it begins with a key
                    // picture of its own.
                    let rate = if size == crate::faces::LARGE {
                        LARGE_RATE
                    } else {
                        SMALL_RATE
                    };
                    encoders[i] = match Encoder::start(w, h, rate, GROUP_KEY_EVERY) {
                        Ok(e) => Some(e),
                        Err(e) => {
                            *hold(&video.trouble) = Some(e);
                            None
                        }
                    };
                    video.key_wanted[i].store(false, Ordering::Relaxed);
                }
                if let Some(e) = &encoders[i] {
                    if video.key_wanted[i].swap(false, Ordering::Relaxed) && e.key() {
                        video.keys_made.fetch_add(1, Ordering::Relaxed);
                    }
                    e.push(&crate::viewport::cut(
                        &f,
                        crate::viewport::Crop::WHOLE,
                        w,
                        h,
                    ));
                }
            }
            *hold(&video.mine) = Some(f);
        }
        for (i, e) in encoders.iter().enumerate() {
            let Some(e) = e else { continue };
            while let Some(packet) = e.packet() {
                let frame = OtherFrame {
                    frame: packet.into(),
                    format,
                    from: None,
                    size: Some(i as u64 + 1),
                };
                if send(&|| frame.message()).is_err() {
                    return;
                }
                video.sent.fetch_add(1, Ordering::Relaxed);
                video.sent_of[i].fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

/// One size of one sender's pictures coming in on a group call.
struct Stream {
    decoder: crate::camera::VideoIn,
    /// The RTP sequence number of the last packet, to see one lost.
    seq: Option<u16>,
    key_asked: Option<Instant>,
    came: Instant,
}

/// What a window keeps of the pictures coming in on a group call.
#[derive(Default)]
struct Incoming {
    streams: HashMap<(Voice, u8), Stream>,
    /// The size of each sender shown last, and when.
    shown: HashMap<Voice, (u8, Instant)>,
    failed: bool,
}

/// Whether an RTP packet whose sequence number is `seq`, after `last`, says
/// that one between was lost: it comes later than the next, and not so
/// much later that it is an old one arriving late.
pub fn lost_between(last: u16, seq: u16) -> bool {
    let ahead = seq.wrapping_sub(last);
    ahead > 1 && ahead < 0x8000
}

/// A picture of someone's on a group call: decoded by a decoder for that
/// sender and size, and shown; a key picture is asked for when a size
/// starts or a packet of it was lost.
fn group_picture(
    packet: &[u8],
    from: &[u8],
    size: u8,
    video: &CallVideo,
    incoming: &mut Incoming,
    link: &Socket,
) {
    let now = Instant::now();
    hold(&video.faces).heard(from, now);
    if !video.show.load(Ordering::Relaxed) {
        // Asked for nothing, yet sent: not looked at.
        incoming.streams.clear();
        incoming.shown.clear();
        video.hidden.fetch_add(1, Ordering::Relaxed);
        return;
    }
    incoming
        .streams
        .retain(|_, s| now.saturating_duration_since(s.came) < STREAM_GONE);
    let key = (from.to_vec(), size);
    if !incoming.streams.contains_key(&key) {
        if incoming.failed {
            return;
        }
        match crate::camera::VideoIn::start() {
            Ok(decoder) => {
                incoming.streams.insert(
                    key.clone(),
                    Stream {
                        decoder,
                        seq: None,
                        key_asked: None,
                        came: now,
                    },
                );
            }
            Err(e) => {
                incoming.failed = true;
                *hold(&video.trouble) = Some(e);
                return;
            }
        }
    }
    let stream = incoming.streams.get_mut(&key).expect("made");
    stream.came = now;
    let seq = (packet.len() >= 12).then(|| u16::from_be_bytes([packet[2], packet[3]]));
    let lost = match (stream.seq, seq) {
        (None, _) => true,
        (Some(last), Some(seq)) => lost_between(last, seq),
        _ => false,
    };
    if let Some(seq) = seq {
        stream.seq = Some(seq);
    }
    let due = stream
        .key_asked
        .is_none_or(|at| now.saturating_duration_since(at) >= KEY_EVERY);
    if lost && due {
        stream.key_asked = Some(now);
        let ask = KeyFrame {
            from: records::voice(from),
            size: size.into(),
        };
        if service::send(link, &ask.message()).is_ok() {
            video.keys_asked.fetch_add(1, Ordering::Relaxed);
        }
    }
    stream.decoder.push(packet);
    let Some(f) = stream.decoder.frame() else {
        return;
    };
    // A smaller size takes over from a larger one only once that stopped.
    let shows = incoming
        .shown
        .get(from)
        .is_none_or(|(had, at)| size >= *had || now.saturating_duration_since(*at) >= LARGER_FIRST);
    if !shows {
        return;
    }
    incoming.shown.insert(from.to_vec(), (size, now));
    hold(&video.pictures).insert(from.to_vec(), f);
    let mut shown = hold(&video.shown_of);
    shown.entry(hex::encode(from)).or_default()[usize::from(size - 1)] += 1;
    video.shown.fetch_add(1, Ordering::Relaxed);
}

/// A frame of the call coming in, as the crate reads it by its key 0: none
/// for one this window does not know, one that is not what its kind says it
/// is, or a viewport whose sides are not each between 1 and 65,535.
pub(crate) fn frame_in(msg: &[u8]) -> Option<Frame> {
    let f = Frame::read(msg).ok().flatten()?;
    if let Frame::Viewport(v) = &f {
        let side = 1..=u64::from(u16::MAX);
        if !side.contains(&v.width) || !side.contains(&v.height) {
            return None;
        }
    }
    Some(f)
}

/// Shows a frame of their camera. The decoder is started once: one that
/// fails is not tried again for every packet.
fn show_frame(
    packet: &[u8],
    video: &CallVideo,
    decoder: &mut Option<crate::camera::VideoIn>,
    failed: &mut bool,
) {
    if !video.show.load(Ordering::Relaxed) {
        // Nothing comes until the person says to show it, the answer
        // having taken voice alone; what comes on the way to a Hide is not
        // decoded. A decoder from before a Hide starts again, from the
        // next key picture.
        *decoder = None;
        video.hidden.fetch_add(1, Ordering::Relaxed);
        return;
    }
    if decoder.is_none() && !*failed {
        match crate::camera::VideoIn::start() {
            Ok(d) => *decoder = Some(d),
            Err(e) => {
                *failed = true;
                *video.trouble.lock().unwrap_or_else(|e| e.into_inner()) = Some(e);
                return;
            }
        }
    }
    if let Some(d) = decoder {
        d.push(packet);
        if let Some(f) = d.frame() {
            *video.theirs.lock().unwrap_or_else(|e| e.into_inner()) = Some(f);
            video.shown.fetch_add(1, Ordering::Relaxed);
        }
    }
}

fn run(
    stop: &Arc<AtomicBool>,
    muted: &AtomicBool,
    trouble: &Troubles,
    group: bool,
    video: Option<Arc<CallVideo>>,
) -> Result<(), String> {
    let test = std::env::var("CARDINAL_UI_AUDIO").ok();
    let test: Option<(f32, String)> = test.and_then(|t| {
        let mut parts = t.splitn(3, ':');
        (parts.next()? == "tone").then_some(())?;
        Some((parts.next()?.parse().ok()?, parts.next()?.to_owned()))
    });

    let gone = |e: std::io::Error| e.to_string();
    let link = service::connect(&service::socket()).map_err(gone)?;
    // The service answers first, an error when no call is under way; then
    // the connection carries the call's frames both ways, one to a message.
    link.set_read_timeout(Some(service::TICK))
        .map_err(gone)?;
    let over = || stop.load(Ordering::Relaxed);
    match cardinal_interface::client::ask(&mut service::Link(&link, &over), &CallMediaArgs::new()) {
        Ok(Ok(_)) => {}
        Ok(Err(failed)) => return Err(service::refusal(CallMediaArgs::REQUEST.name, failed).why),
        Err(e) if e.why == "the service closed the connection" => {
            return Err("the service closed the call's connection".to_owned());
        }
        Err(e) => return Err(e.why),
    }
    let incoming = link.try_clone().map_err(gone)?;
    // Sound and video both send on the link, a whole frame to a message.
    let shared = Arc::new(link.try_clone().map_err(gone)?);
    let _video = video.clone().map(|v| {
        let (stop, shared) = (stop.clone(), shared.clone());
        std::thread::spawn(move || send_video(&stop, &v, &shared))
    });
    incoming
        .set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(gone)?;

    let mic: Samples = Arc::default();
    let speakers: Samples = Arc::default();
    let played = Arc::new(AtomicU64::new(0));
    let loudest = Arc::new(AtomicU32::new(0));
    let heard = Arc::new(Heard::default());
    let kept: Arc<Mutex<Vec<f32>>> = Arc::default();

    // Keep these alive for the length of the call. Either can fail without
    // the other: a call with no speakers can still be heard.
    let (_input, _output) = if test.is_none() {
        let input = open_input(mic.clone(), loudest.clone())
            .inspect_err(|e| eprintln!("microphone: {e}"))
            .ok();
        let output = open_output(speakers.clone(), played.clone())
            .inspect_err(|e| eprintln!("speakers: {e}"))
            .ok();
        note(trouble, |t| {
            t.microphone = input.is_none().then_some(NO_MICROPHONE);
            t.speakers = output.is_none().then_some(NO_SPEAKERS);
        });
        (input, output)
    } else {
        (None, None)
    };

    let listening = {
        let (stop, speakers, heard, kept, played) = (
            stop.clone(),
            speakers.clone(),
            heard.clone(),
            kept.clone(),
            played.clone(),
        );
        let testing = test.is_some();
        let video = video.clone();
        let video_format = video_format();
        let asks = shared.clone();
        std::thread::spawn(move || {
            let mut pictures = Incoming::default();
            let mut decoder: Option<crate::camera::VideoIn> = None;
            let mut decoder_failed = false;
            // Each voice of a group call is decoded apart, and mixed.
            let mut voices: std::collections::HashMap<String, (opus::Decoder, Jitter)> =
                Default::default();
            let mut mixer = Mixer::default();
            let mut pcm = vec![0f32; FRAME];
            while !stop.load(Ordering::Relaxed) {
                let msg = match service::recv(&incoming) {
                    Ok(None) => return,
                    Ok(Some(msg)) => msg,
                    Err(_) => continue,
                };
                let Some(f) = frame_in(&msg) else {
                    continue;
                };
                let (frame, from) = match f {
                    Frame::Audio(AudioFrame { audio, from }) => (audio, from),
                    Frame::Viewport(ViewportFrame {
                        width,
                        height,
                        from,
                    }) => {
                        if let (Some(video), Ok(w), Ok(h)) =
                            (video.as_ref(), u16::try_from(width), u16::try_from(height))
                        {
                            let from = from.as_ref().map(|f| &f[..]);
                            hold(&video.viewports).set(from, (w, h), Instant::now());
                            video.views_heard.fetch_add(1, Ordering::Relaxed);
                            if let Some(from) = from.filter(|_| video.group) {
                                hold(&video.faces).heard(from, Instant::now());
                            }
                        }
                        continue;
                    }
                    Frame::Other(OtherFrame {
                        frame,
                        format,
                        from,
                        size,
                    }) => {
                        let Some(video) = video.as_ref().filter(|_| format == video_format) else {
                            continue;
                        };
                        if !video.group {
                            show_frame(&frame, video, &mut decoder, &mut decoder_failed);
                        } else if let (Some(from), Some(size @ 1..=2)) = (from, size) {
                            group_picture(&frame, &from, size as u8, video, &mut pictures, &asks);
                        }
                        continue;
                    }
                    Frame::Asked(cardinal_interface::AskedFrame { small, large }) => {
                        if let Some(video) = video.as_ref() {
                            *hold(&video.asked) = (small, large);
                        }
                        continue;
                    }
                    Frame::Key(KeyFrame { from: None, size }) => {
                        if let (Some(video), 1..=2) = (video.as_ref(), size) {
                            video.key_wanted[size as usize - 1].store(true, Ordering::Relaxed);
                        }
                        continue;
                    }
                    // A level or a camera only the window sends.
                    Frame::Key(_) | Frame::Level(_) | Frame::Camera(_) => continue,
                };

                if frame.len() < 4 {
                    continue;
                }
                // In a group, sound comes only while someone speaks: each
                // frame is twenty milliseconds of it.
                if let (Some(video), Some(from)) = (video.as_ref(), from.as_ref()) {
                    if video.group {
                        hold(&video.faces).spoke(from, 0.02, Instant::now());
                    }
                }
                let voice = from.map(hex::encode).unwrap_or_default();
                if !voices.contains_key(&voice) {
                    match opus::Decoder::new(RATE, opus::Channels::Mono) {
                        Ok(d) => voices.insert(voice.clone(), (d, Jitter::default())),
                        Err(e) => {
                            eprintln!("call sound: {e}");
                            return;
                        }
                    };
                }
                let (decoder, jitter) = voices.get_mut(&voice).expect("made");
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
                        let now = played.load(Ordering::Relaxed);
                        mixer.add(&mut to, now, &voice, &pcm[..n]);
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
    let mut tick = 0u32;
    let mut speaking = 0u32;
    let mut phase = 0f32;
    let mut out = [0u8; 400];
    let mut pcm = vec![0f32; FRAME];
    let begin = Instant::now();
    let mut listened = Instant::now();
    // The microphone's clock may run ahead of this one: what it gets ahead by
    // goes, rather than delaying the call.
    let mut ahead = Lag::keeping(FRAME);
    while !stop.load(Ordering::Relaxed) {
        if test.is_none() && listened.elapsed() >= LISTEN_EVERY {
            listened = Instant::now();
            let peak = f32::from_bits(loudest.swap(0, Ordering::Relaxed));
            note(trouble, |t| t.quiet = _input.is_some() && peak < SILENT);
        }
        // A frame goes no sooner than it is due, and none is skipped while
        // the microphone catches up.
        let due = begin + Duration::from_millis(u64::from(tick) * 20);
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
                while from.len() > MOST_HELD * FRAME {
                    from.pop_front();
                }
                if from.len() < FRAME {
                    drop(from);
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                for s in pcm.iter_mut() {
                    *s = from.pop_front().unwrap_or(0.0);
                }
                let late = ahead.after(from.len(), FRAME).min(from.len());
                from.drain(..late);
            }
        }
        tick += 1;
        if muted.load(Ordering::Relaxed) {
            pcm.fill(0.0);
        }
        if group {
            let rms = (pcm.iter().map(|s| s * s).sum::<f32>() / FRAME as f32).sqrt();
            if rms >= VOICE {
                speaking = HANGOVER;
            } else if speaking > 0 {
                speaking -= 1;
            } else {
                continue;
            }
        }
        seq += 1;
        let n = encoder
            .encode_float(&pcm, &mut out)
            .map_err(|e| e.to_string())?;
        let mut frame = (seq - 1).to_be_bytes().to_vec();
        frame.extend_from_slice(&out[..n]);
        let frame = AudioFrame {
            audio: frame.into(),
            from: None,
        };
        if service::send(&shared, &frame.message()).is_err() {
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
            "video_sent": video.as_ref().map(|v| v.sent.load(Ordering::Relaxed)),
            "video_shown": video.as_ref().map(|v| v.shown.load(Ordering::Relaxed)),
            "video_hidden": video.as_ref().map(|v| v.hidden.load(Ordering::Relaxed)),
            "show": video.as_ref().map(|v| v.show.load(Ordering::Relaxed)),
            "viewports_sent": video.as_ref().map(|v| v.views_sent.load(Ordering::Relaxed)),
            "viewports_heard": video.as_ref().map(|v| v.views_heard.load(Ordering::Relaxed)),
            "cameras_said": video.as_ref().map(|v| v.cameras_said.load(Ordering::Relaxed)),
            "viewport": video.as_ref().and_then(|v| *hold(&v.view)),
            "their_viewports": video.as_ref().map(|v| hold(&v.viewports).current(Instant::now())),
            "drawn": video.as_ref().map(|v| hold(&v.drawn).clone()),
            "group_video": video.as_ref().filter(|v| v.group).map(|v| json!({
                "shown_of": hold(&v.shown_of).clone(),
                "levels_said": hold(&v.levels_said).clone(),
                "keys_asked": v.keys_asked.load(Ordering::Relaxed),
                "keys_made": v.keys_made.load(Ordering::Relaxed),
                "asked": *hold(&v.asked),
                "sent_small": v.sent_of[0].load(Ordering::Relaxed),
                "sent_large": v.sent_of[1].load(Ordering::Relaxed),
            })),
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

    fn picture(w: i32, h: i32) -> crate::camera::Frame {
        let stride = (w as usize * 3).div_ceil(4) * 4;
        crate::camera::Frame {
            width: w,
            height: h,
            stride,
            data: vec![0; stride * h as usize],
        }
    }

    /// Between two, what goes is the whole picture at its own pixels,
    /// whatever shape the other shows it in, so that they can fill their
    /// view or see all of it; or the middle of it in a shape a test forces.
    #[test]
    fn a_call_between_two_sends_the_whole_picture() {
        let f = picture(640, 360);
        let (crop, size) = sent_cut(&f, None);
        assert_eq!((crop, size), (crate::viewport::Crop::WHOLE, (640, 360)));
        // An odd size goes even, as the encoder wants.
        let (crop, size) = sent_cut(&picture(641, 361), None);
        assert_eq!((crop, size), (crate::viewport::Crop::WHOLE, (640, 360)));
        let (crop, size) = sent_cut(&f, Some((208, 360)));
        assert_eq!(crop.pixels(640, 360), (216, 0, 208, 360));
        assert_eq!(size, (208, 360));
    }

    #[test]
    fn a_test_can_force_the_shape_sent() {
        std::env::set_var("CARDINAL_UI_SEND_SIZE", "209x361");
        assert_eq!(sent_size_for_tests(), Some((208, 360)));
        std::env::set_var("CARDINAL_UI_SEND_SIZE", "wide");
        assert_eq!(sent_size_for_tests(), None);
        std::env::remove_var("CARDINAL_UI_SEND_SIZE");
        assert_eq!(sent_size_for_tests(), None);
    }

    #[test]
    fn voices_are_mixed_each_in_its_place() {
        let mut to = VecDeque::new();
        let mut m = Mixer::default();
        m.add(&mut to, 0, "ana", &[0.1; 4]);
        // A voice new to the call starts after what is waiting to be played,
        // which is its cushion against frames that come late.
        m.add(&mut to, 0, "bo", &[0.2; 4]);
        assert_eq!(to.len(), 8);
        // From then on the two go side by side, summed.
        m.add(&mut to, 0, "ana", &[0.1; 4]);
        assert_eq!(to.len(), 8);
        assert!(to.iter().skip(4).all(|s| (s - 0.3).abs() < 1e-6), "{to:?}");
        // The speakers take two; Bo's next goes after his last.
        to.pop_front();
        to.pop_front();
        m.add(&mut to, 2, "bo", &[0.2; 2]);
        assert_eq!(to.len(), 8);
        assert!(
            (to[6] - 0.2).abs() < 1e-6 && (to[7] - 0.2).abs() < 1e-6,
            "{to:?}"
        );
    }

    #[test]
    fn a_voice_that_fell_behind_starts_again_where_the_sound_is() {
        let mut to = VecDeque::new();
        let mut m = Mixer::default();
        m.add(&mut to, 0, "ana", &[0.1; 4]);
        to.clear();
        // Played past where Ana was: she joins at the front, not behind it.
        m.add(&mut to, 100, "ana", &[0.1; 2]);
        assert_eq!(to.len(), 2);
    }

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

    /// What another device numbers its frames costs little, and its sound
    /// started again is heard.
    #[test]
    fn a_frame_numbered_far_away_begins_afresh() {
        let mut j = Jitter::default();
        assert_eq!(seqs(&j.push(5, vec![5])), vec![Some(5)]);
        for far in [900, 4_000_000_000, u32::MAX - 1, u32::MAX] {
            assert_eq!(j.push(far, vec![1]).len(), 1, "{far}");
        }
        let mut j = Jitter::default();
        j.push(5000, vec![1]);
        assert!(j.push(7, vec![2]).is_empty(), "one from long ago is late");
        assert_eq!(j.push(5001, vec![1]).len(), 1);
        for n in 0..3 {
            assert!(j.push(n, vec![3]).is_empty());
        }
        assert_eq!(seqs(&j.push(3, vec![3])), vec![Some(3)]);
        assert_eq!(seqs(&j.push(4, vec![4])), vec![Some(4)]);
    }

    /// Plays `seconds` with `held` samples waiting each time the speakers
    /// take a frame, and gives how much was let go.
    fn let_go(held: impl Fn(usize) -> usize, seconds: usize) -> usize {
        let mut lag = Lag::default();
        (0..seconds * 50).map(|n| lag.after(held(n), FRAME)).sum()
    }

    #[test]
    fn a_standing_delay_goes_within_a_second() {
        // A stall left a second waiting, and it stays: all but the hold goes.
        assert_eq!(
            let_go(|_| RATE as usize, 1),
            RATE as usize - HOLD_FRAMES * FRAME
        );
    }

    #[test]
    fn uneven_arrival_keeps_its_cushion() {
        // Sometimes nearly dry, sometimes a quarter second ahead: nothing goes.
        assert_eq!(
            let_go(|n| if n % 25 == 0 { FRAME / 2 } else { 12 * FRAME }, 5),
            0
        );
        // A hold and a little more is no delay to speak of.
        assert_eq!(let_go(|_| (HOLD_FRAMES + 1) * FRAME, 5), 0);
    }

    #[test]
    fn a_microphone_ahead_keeps_one_frame() {
        let mut lag = Lag::keeping(FRAME);
        let gone: usize = (0..50).map(|_| lag.after(5 * FRAME, FRAME)).sum();
        assert_eq!(gone, 4 * FRAME);
    }

    #[test]
    fn a_packet_lost_is_seen_by_its_number() {
        assert!(!lost_between(7, 8));
        assert!(lost_between(7, 9));
        assert!(!lost_between(9, 7), "an old one late is no loss");
        assert!(!lost_between(65535, 0));
        assert!(lost_between(65534, 1));
        assert!(!lost_between(5, 5));
    }

    #[test]
    fn a_tone_can_be_told_from_another() {
        let sound: Vec<f32> = (0..9600)
            .map(|n| (2.0 * PI * 440.0 * n as f32 / RATE as f32).sin())
            .collect();
        assert!(strength(&sound, 440.0) > 10.0 * strength(&sound, 880.0));
    }
}
