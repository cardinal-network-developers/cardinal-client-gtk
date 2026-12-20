//! This computer's camera, through GStreamer, which every Ubuntu desktop
//! has. GStreamer is loaded when first wanted rather than linked, so the
//! window starts, and offers no camera, where it is missing.
//!
//! The camera is found as GStreamer's device monitor lists video sources:
//! through PipeWire where the desktop runs it, else libcamera or V4L2, so it
//! is the same camera the desktop's camera portal would give. Frames come
//! out as plain RGB through an `appsink`, a few at a time, for the window to
//! show and to keep one of.
//!
//! `CARDINAL_UI_CAMERA=test` stands GStreamer's `videotestsrc` in for a
//! camera, for tests on a computer without one.
//!
//! Video calls use the same GStreamer: the camera's pictures ([`CallCamera`])
//! are cut to what those who see them keep and go out as VP8 in RTP packets
//! (RFC 7741) of at most 1000 bytes ([`Encoder`]), and what comes in is put
//! together and decoded to RGB at the shape it was sent ([`VideoIn`]).

use std::ffi::{c_char, c_int, c_uint, c_void, CString};
use std::ptr;
use std::sync::OnceLock;

type Ptr = *mut c_void;

#[repr(C)]
struct MapInfo {
    memory: Ptr,
    flags: c_int,
    data: *mut u8,
    size: usize,
    maxsize: usize,
    user_data: [Ptr; 4],
    reserved: [Ptr; 4],
}

/// The few calls of GStreamer this needs.
struct Gst {
    _core: libloading::Library,
    _app: libloading::Library,
    init_check: unsafe extern "C" fn(*mut c_int, *mut c_void, *mut Ptr) -> c_int,
    monitor_new: unsafe extern "C" fn() -> Ptr,
    monitor_add_filter: unsafe extern "C" fn(Ptr, *const c_char, Ptr) -> c_uint,
    monitor_get_devices: unsafe extern "C" fn(Ptr) -> *mut List,
    device_create_element: unsafe extern "C" fn(Ptr, *const c_char) -> Ptr,
    factory_make: unsafe extern "C" fn(*const c_char, *const c_char) -> Ptr,
    parse_launch: unsafe extern "C" fn(*const c_char, *mut Ptr) -> Ptr,
    bin_add: unsafe extern "C" fn(Ptr, Ptr) -> c_int,
    bin_get_by_name: unsafe extern "C" fn(Ptr, *const c_char) -> Ptr,
    element_link: unsafe extern "C" fn(Ptr, Ptr) -> c_int,
    set_state: unsafe extern "C" fn(Ptr, c_int) -> c_int,
    try_pull_sample: unsafe extern "C" fn(Ptr, u64) -> Ptr,
    sample_get_buffer: unsafe extern "C" fn(Ptr) -> Ptr,
    sample_get_caps: unsafe extern "C" fn(Ptr) -> Ptr,
    caps_get_structure: unsafe extern "C" fn(Ptr, c_uint) -> Ptr,
    structure_get_int: unsafe extern "C" fn(Ptr, *const c_char, *mut c_int) -> c_int,
    buffer_map: unsafe extern "C" fn(Ptr, *mut MapInfo, c_int) -> c_int,
    buffer_unmap: unsafe extern "C" fn(Ptr, *mut MapInfo),
    mini_object_unref: unsafe extern "C" fn(Ptr),
    object_unref: unsafe extern "C" fn(Ptr),
    push_buffer: unsafe extern "C" fn(Ptr, Ptr) -> c_int,
    buffer_new_memdup: unsafe extern "C" fn(*const u8, usize) -> Ptr,
    structure_new_empty: unsafe extern "C" fn(*const c_char) -> Ptr,
    event_new_custom: unsafe extern "C" fn(c_int, Ptr) -> Ptr,
    element_send_event: unsafe extern "C" fn(Ptr, Ptr) -> c_int,
    /// For tests, to see that the event type is the one meant.
    #[cfg_attr(not(test), allow(dead_code))]
    event_type_get_name: unsafe extern "C" fn(c_int) -> *const c_char,
}

#[repr(C)]
struct List {
    data: Ptr,
    next: *mut List,
    prev: *mut List,
}

// The library handles and plain function pointers are safe to share.
unsafe impl Send for Gst {}
unsafe impl Sync for Gst {}

const STATE_NULL: c_int = 1;
/// `GST_EVENT_CUSTOM_DOWNSTREAM`: number 280, flowing downstream (2) and
/// serialized (4), shifted as GStreamer makes event types.
const EVENT_CUSTOM_DOWNSTREAM: c_int = (280 << 8) | 2 | 4;
const STATE_PLAYING: c_int = 4;
const MAP_READ: c_int = 1;

fn load() -> Option<Gst> {
    // SAFETY: the libraries are GStreamer's own, and each symbol is given
    // the type GStreamer 1.x declares for it.
    unsafe {
        let core = libloading::Library::new("libgstreamer-1.0.so.0").ok()?;
        let app = libloading::Library::new("libgstapp-1.0.so.0").ok()?;
        macro_rules! sym {
            ($lib:expr, $name:literal) => {
                *$lib.get(concat!($name, "\0").as_bytes()).ok()?
            };
        }
        let gst = Gst {
            init_check: sym!(core, "gst_init_check"),
            monitor_new: sym!(core, "gst_device_monitor_new"),
            monitor_add_filter: sym!(core, "gst_device_monitor_add_filter"),
            monitor_get_devices: sym!(core, "gst_device_monitor_get_devices"),
            device_create_element: sym!(core, "gst_device_create_element"),
            factory_make: sym!(core, "gst_element_factory_make"),
            parse_launch: sym!(core, "gst_parse_launch"),
            bin_add: sym!(core, "gst_bin_add"),
            bin_get_by_name: sym!(core, "gst_bin_get_by_name"),
            element_link: sym!(core, "gst_element_link"),
            set_state: sym!(core, "gst_element_set_state"),
            try_pull_sample: sym!(app, "gst_app_sink_try_pull_sample"),
            sample_get_buffer: sym!(core, "gst_sample_get_buffer"),
            sample_get_caps: sym!(core, "gst_sample_get_caps"),
            caps_get_structure: sym!(core, "gst_caps_get_structure"),
            structure_get_int: sym!(core, "gst_structure_get_int"),
            buffer_map: sym!(core, "gst_buffer_map"),
            buffer_unmap: sym!(core, "gst_buffer_unmap"),
            mini_object_unref: sym!(core, "gst_mini_object_unref"),
            object_unref: sym!(core, "gst_object_unref"),
            push_buffer: sym!(app, "gst_app_src_push_buffer"),
            buffer_new_memdup: sym!(core, "gst_buffer_new_memdup"),
            structure_new_empty: sym!(core, "gst_structure_new_empty"),
            event_new_custom: sym!(core, "gst_event_new_custom"),
            element_send_event: sym!(core, "gst_element_send_event"),
            event_type_get_name: sym!(core, "gst_event_type_get_name"),
            _core: core,
            _app: app,
        };
        let mut err: Ptr = ptr::null_mut();
        if (gst.init_check)(ptr::null_mut(), ptr::null_mut(), &mut err) == 0 {
            return None;
        }
        Some(gst)
    }
}

fn gst() -> Option<&'static Gst> {
    static GST: OnceLock<Option<Gst>> = OnceLock::new();
    GST.get_or_init(load).as_ref()
}

fn test_source() -> bool {
    std::env::var("CARDINAL_UI_CAMERA").is_ok_and(|v| v == "test")
}

/// The first camera GStreamer lists, as an element; null for none. It may
/// probe the hardware, so it is asked off the window's thread.
unsafe fn first_camera(g: &Gst, make: bool) -> (bool, Ptr) {
    let monitor = (g.monitor_new)();
    if monitor.is_null() {
        return (false, ptr::null_mut());
    }
    let classes = c"Video/Source";
    (g.monitor_add_filter)(monitor, classes.as_ptr(), ptr::null_mut());
    let list = (g.monitor_get_devices)(monitor);
    let found = !list.is_null();
    let mut element = ptr::null_mut();
    if make && found {
        element = (g.device_create_element)((*list).data, ptr::null());
    }
    let mut at = list;
    while !at.is_null() {
        (g.object_unref)((*at).data);
        at = (*at).next;
    }
    gtk::glib::ffi::g_list_free(list as *mut gtk::glib::ffi::GList);
    (g.object_unref)(monitor);
    (found, element)
}

/// Whether this computer has a camera to take a photo with.
pub fn present() -> bool {
    if test_source() {
        return gst().is_some();
    }
    let Some(g) = gst() else { return false };
    // SAFETY: as declared by GStreamer.
    unsafe { first_camera(g, false).0 }
}

/// A camera, running.
pub struct Camera {
    pipeline: Ptr,
    sink: Ptr,
}

// GStreamer's objects may be used from any thread.
unsafe impl Send for Camera {}

/// One frame: RGB, rows `stride` bytes apart.
pub struct Frame {
    pub width: i32,
    pub height: i32,
    pub stride: usize,
    pub data: Vec<u8>,
}

impl Camera {
    /// Starts the camera, or says why it cannot.
    pub fn start() -> Result<Camera, String> {
        let g = gst().ok_or("This computer has no GStreamer, which the camera needs.")?;
        // SAFETY: as declared by GStreamer; every object made here is
        // either given to the pipeline or released before returning.
        unsafe {
            let source = if test_source() {
                let pattern = CString::new("videotestsrc").expect("no nul");
                (g.factory_make)(pattern.as_ptr(), ptr::null())
            } else {
                first_camera(g, true).1
            };
            if source.is_null() {
                return Err("No camera was found on this computer.".into());
            }
            // The size the camera gives, in square pixels.
            let rest = c"videoconvert name=convert ! videoscale ! \
                 video/x-raw,format=RGB,pixel-aspect-ratio=1/1 ! \
                 appsink name=sink max-buffers=2 drop=true sync=false";
            let mut err: Ptr = ptr::null_mut();
            let pipeline = (g.parse_launch)(rest.as_ptr(), &mut err);
            free_error(err);
            if pipeline.is_null() {
                (g.object_unref)(source);
                return Err("The camera could not be started.".into());
            }
            (g.bin_add)(pipeline, source);
            let convert = (g.bin_get_by_name)(pipeline, c"convert".as_ptr());
            let sink = (g.bin_get_by_name)(pipeline, c"sink".as_ptr());
            let linked = !convert.is_null() && (g.element_link)(source, convert) != 0;
            if !convert.is_null() {
                (g.object_unref)(convert);
            }
            let cam = Camera { pipeline, sink };
            if !linked || sink.is_null() {
                return Err("The camera could not be started.".into());
            }
            // GST_STATE_CHANGE_FAILURE is 0.
            if (g.set_state)(pipeline, STATE_PLAYING) == 0 {
                return Err(
                    "The camera could not be started. Another program may be using it.".into(),
                );
            }
            Ok(cam)
        }
    }

    /// The newest frame, if one has come since the last.
    pub fn frame(&self) -> Option<Frame> {
        let g = gst()?;
        // SAFETY: as declared by GStreamer; the buffer is mapped only while
        // it is copied, and the sample released after.
        unsafe {
            let sample = (g.try_pull_sample)(self.sink, 0);
            if sample.is_null() {
                return None;
            }
            let frame = (|| {
                let caps = (g.sample_get_caps)(sample);
                let buffer = (g.sample_get_buffer)(sample);
                if caps.is_null() || buffer.is_null() {
                    return None;
                }
                let s = (g.caps_get_structure)(caps, 0);
                let (mut w, mut h) = (0, 0);
                if (g.structure_get_int)(s, c"width".as_ptr(), &mut w) == 0
                    || (g.structure_get_int)(s, c"height".as_ptr(), &mut h) == 0
                    || w <= 0
                    || h <= 0
                {
                    return None;
                }
                // GStreamer pads each RGB row to four bytes.
                let stride = (w as usize * 3).div_ceil(4) * 4;
                let mut map: MapInfo = std::mem::zeroed();
                if (g.buffer_map)(buffer, &mut map, MAP_READ) == 0 {
                    return None;
                }
                let want = stride * h as usize;
                let data =
                    (map.size >= want).then(|| std::slice::from_raw_parts(map.data, want).to_vec());
                (g.buffer_unmap)(buffer, &mut map);
                Some(Frame {
                    width: w,
                    height: h,
                    stride,
                    data: data?,
                })
            })();
            (g.mini_object_unref)(sample);
            frame
        }
    }
}

impl Drop for Camera {
    fn drop(&mut self) {
        let Some(g) = gst() else { return };
        // SAFETY: the pipeline and sink are this camera's own references.
        unsafe {
            (g.set_state)(self.pipeline, STATE_NULL);
            if !self.sink.is_null() {
                (g.object_unref)(self.sink);
            }
            (g.object_unref)(self.pipeline);
        }
    }
}

/// Frees what `gst_parse_launch` said went wrong, if anything.
unsafe fn free_error(err: Ptr) {
    if !err.is_null() {
        gtk::glib::ffi::g_error_free(err as *mut gtk::glib::ffi::GError);
    }
}

/// The size the camera is taken at on a call between two, from which what
/// the other keeps is cut.
pub const VIDEO_WIDTH: i32 = 640;
pub const VIDEO_HEIGHT: i32 = 360;

/// Whether this computer can take part in video calls: GStreamer with its
/// VP8 encoder and decoder.
pub fn video_present() -> bool {
    let Some(g) = gst() else { return false };
    // SAFETY: as declared by GStreamer; what is made is released at once.
    unsafe {
        ["vp8enc", "vp8dec", "rtpvp8pay", "rtpvp8depay"]
            .iter()
            .all(|name| {
                let name = CString::new(*name).expect("no nul");
                let e = (g.factory_make)(name.as_ptr(), ptr::null());
                if e.is_null() {
                    return false;
                }
                (g.object_unref)(e);
                true
            })
    }
}

/// Pulls one sample's bytes from an `appsink`, waiting up to `wait_ns`.
unsafe fn pull_bytes(g: &Gst, sink: Ptr, wait_ns: u64) -> Option<Vec<u8>> {
    let sample = (g.try_pull_sample)(sink, wait_ns);
    if sample.is_null() {
        return None;
    }
    let buffer = (g.sample_get_buffer)(sample);
    let mut out = None;
    if !buffer.is_null() {
        let mut map: MapInfo = std::mem::zeroed();
        if (g.buffer_map)(buffer, &mut map, MAP_READ) != 0 {
            out = Some(std::slice::from_raw_parts(map.data, map.size).to_vec());
            (g.buffer_unmap)(buffer, &mut map);
        }
    }
    (g.mini_object_unref)(sample);
    out
}

/// A pipeline and the elements of it this holds on to.
struct Running {
    pipeline: Ptr,
    held: Vec<Ptr>,
}

unsafe impl Send for Running {}

impl Drop for Running {
    fn drop(&mut self) {
        let Some(g) = gst() else { return };
        // SAFETY: each is this pipeline's own reference.
        unsafe {
            (g.set_state)(self.pipeline, STATE_NULL);
            for e in &self.held {
                if !e.is_null() {
                    (g.object_unref)(*e);
                }
            }
            (g.object_unref)(self.pipeline);
        }
    }
}

/// The camera for a call, as an element: GStreamer's test picture, live,
/// for tests; its pattern from `CARDINAL_UI_CAMERA_PATTERN`, a number of
/// `videotestsrc`'s, so that test people can be told apart.
unsafe fn call_source(g: &Gst) -> Ptr {
    if !test_source() {
        return first_camera(g, true).1;
    }
    let src = (g.factory_make)(c"videotestsrc".as_ptr(), ptr::null());
    if !src.is_null() {
        gtk::glib::gobject_ffi::g_object_set(
            src as *mut _,
            c"is-live".as_ptr(),
            1 as c_int,
            ptr::null::<c_char>(),
        );
        let pattern = std::env::var("CARDINAL_UI_CAMERA_PATTERN")
            .ok()
            .and_then(|p| p.parse::<c_int>().ok());
        if let Some(p) = pattern {
            gtk::glib::gobject_ffi::g_object_set(
                src as *mut _,
                c"pattern".as_ptr(),
                p,
                ptr::null::<c_char>(),
            );
        }
    }
    src
}

/// The size the camera is taken at on a group call, from which both sizes
/// are cut (`basics/video.md#groups`).
pub const GROUP_WIDTH: i32 = 960;
pub const GROUP_HEIGHT: i32 = 540;

/// This computer's camera on a call, as plain pictures `width` by
/// `height`: what is sent is cut from them and encoded ([`Encoder`]), on a
/// group call each size apart.
pub struct CallCamera {
    run: Running,
    sink: Ptr,
}

unsafe impl Send for CallCamera {}

impl CallCamera {
    pub fn start(width: i32, height: i32) -> Result<CallCamera, String> {
        let g = gst().ok_or("This computer has no GStreamer, which video needs.")?;
        // SAFETY: as declared by GStreamer; every object made here is held
        // by the pipeline or by what this returns.
        unsafe {
            let source = call_source(g);
            if source.is_null() {
                return Err("No camera was found on this computer.".into());
            }
            let rest = CString::new(format!(
                "videoconvert name=convert ! videoscale ! videorate ! \
                 video/x-raw,format=RGB,width={width},height={height},framerate=15/1,pixel-aspect-ratio=1/1 ! \
                 appsink name=sink max-buffers=2 drop=true sync=false"
            ))
            .expect("no nul");
            let mut err: Ptr = ptr::null_mut();
            let pipeline = (g.parse_launch)(rest.as_ptr(), &mut err);
            free_error(err);
            if pipeline.is_null() {
                (g.object_unref)(source);
                return Err("The camera could not be started for the call.".into());
            }
            (g.bin_add)(pipeline, source);
            let convert = (g.bin_get_by_name)(pipeline, c"convert".as_ptr());
            let sink = (g.bin_get_by_name)(pipeline, c"sink".as_ptr());
            let linked = !convert.is_null() && (g.element_link)(source, convert) != 0;
            if !convert.is_null() {
                (g.object_unref)(convert);
            }
            let cam = CallCamera {
                run: Running {
                    pipeline,
                    held: vec![sink],
                },
                sink,
            };
            if !linked || sink.is_null() {
                return Err("The camera could not be started for the call.".into());
            }
            if (g.set_state)(cam.run.pipeline, STATE_PLAYING) == 0 {
                return Err(
                    "The camera could not be started. Another program may be using it.".into(),
                );
            }
            Ok(cam)
        }
    }

    /// The next picture, waiting up to `wait`.
    pub fn frame(&self, wait: std::time::Duration) -> Option<Frame> {
        rgb_frame_waiting(self.sink, wait.as_nanos() as u64)
    }
}

/// One size of a group call's video: pictures in, of one shape, and VP8
/// RTP packets out, an RTP stream of its own.
pub struct Encoder {
    run: Running,
    source: Ptr,
    encoder: Ptr,
    packets: Ptr,
    /// The shape it takes.
    pub width: i32,
    pub height: i32,
}

unsafe impl Send for Encoder {}

impl Encoder {
    /// An encoder of pictures `width` by `height` at `bitrate` bits a
    /// second, a key picture at least every `key_every` pictures. Its first
    /// picture is a key picture.
    pub fn start(width: i32, height: i32, bitrate: u32, key_every: u32) -> Result<Encoder, String> {
        let g = gst().ok_or("This computer has no GStreamer, which video needs.")?;
        // SAFETY: as declared by GStreamer.
        unsafe {
            let line = CString::new(format!(
                "appsrc name=source is-live=true format=time do-timestamp=true max-bytes=0 \
                 caps=video/x-raw,format=RGB,width={width},height={height},framerate=15/1,pixel-aspect-ratio=1/1 ! \
                 videoconvert ! queue leaky=downstream max-size-buffers=2 ! \
                 vp8enc name=encoder deadline=1 cpu-used=8 target-bitrate={bitrate} keyframe-max-dist={key_every} \
                 error-resilient=default end-usage=cbr ! \
                 rtpvp8pay mtu=1000 pt=96 ! appsink name=packets sync=false max-buffers=256"
            ))
            .expect("no nul");
            let mut err: Ptr = ptr::null_mut();
            let pipeline = (g.parse_launch)(line.as_ptr(), &mut err);
            free_error(err);
            if pipeline.is_null() {
                return Err("Video could not be sent.".into());
            }
            let source = (g.bin_get_by_name)(pipeline, c"source".as_ptr());
            let encoder = (g.bin_get_by_name)(pipeline, c"encoder".as_ptr());
            let packets = (g.bin_get_by_name)(pipeline, c"packets".as_ptr());
            let e = Encoder {
                run: Running {
                    pipeline,
                    held: vec![source, encoder, packets],
                },
                source,
                encoder,
                packets,
                width,
                height,
            };
            if source.is_null()
                || encoder.is_null()
                || packets.is_null()
                || (g.set_state)(e.run.pipeline, STATE_PLAYING) == 0
            {
                return Err("Video could not be sent.".into());
            }
            Ok(e)
        }
    }

    /// A picture of the encoder's shape to encode.
    pub fn push(&self, f: &Frame) {
        let Some(g) = gst() else { return };
        if f.width != self.width || f.height != self.height {
            return;
        }
        // SAFETY: the buffer is new, and appsrc takes it.
        unsafe {
            let b = (g.buffer_new_memdup)(f.data.as_ptr(), f.data.len());
            if !b.is_null() {
                (g.push_buffer)(self.source, b);
            }
        }
    }

    /// The next picture encoded is a key picture: GStreamer's
    /// force-key-unit event, sent down into the encoder.
    pub fn key(&self) -> bool {
        let Some(g) = gst() else { return false };
        // SAFETY: the structure goes to the event and the event to the
        // element, each taking what it is given.
        unsafe {
            let s = (g.structure_new_empty)(c"GstForceKeyUnit".as_ptr());
            if s.is_null() {
                return false;
            }
            let event = (g.event_new_custom)(EVENT_CUSTOM_DOWNSTREAM, s);
            !event.is_null() && (g.element_send_event)(self.encoder, event) != 0
        }
    }

    /// A packet encoded, if one is ready.
    pub fn packet(&self) -> Option<Vec<u8>> {
        let g = gst()?;
        // SAFETY: the sink is this pipeline's.
        unsafe { pull_bytes(g, self.packets, 0) }
    }
}

/// The longer side of the largest picture a call has, and how many pixels
/// it holds: 1280 by 720, either way up, or a part of one (`basics/video.md`,
/// Codec).
const MOST_LONG: u32 = 1280;
const MOST_PIXELS: u32 = 1280 * 720;

/// What an RTP packet of a call's video starts.
#[derive(Debug, PartialEq, Eq)]
enum Starts {
    /// It is no packet of VP8, or starts a picture without saying what it
    /// is: not looked at further.
    Nothing,
    /// A key picture, and whether it is no larger than a call's are.
    Key { fits: bool },
    /// A picture that builds on the one before, or a packet in the midst of
    /// one.
    Other,
}

/// What a packet starts, read as the depayloader reads it (RFC 3550, RFC
/// 7741), and for a key picture the size it says it has (RFC 6386, 9.1),
/// which is what a decoder makes room for: up to 16,383 a side.
fn starts(p: &[u8]) -> Starts {
    vp8_payload(p).map_or(Starts::Nothing, |(start, vp8)| match (start, vp8) {
        (false, _) => Starts::Other,
        (true, [tag, ..]) if tag & 1 != 0 => Starts::Other,
        (true, [_, _, _, _, _, _, w0, w1, h0, h1, ..]) => {
            let side = |lo, hi| u32::from(u16::from_le_bytes([lo, hi]) & 0x3fff);
            let (w, h) = (side(*w0, *w1), side(*h0, *h1));
            Starts::Key {
                fits: w.max(h) <= MOST_LONG && w * h <= MOST_PIXELS,
            }
        }
        (true, _) => Starts::Nothing,
    })
}

/// Whether an RTP packet of VP8 starts a picture, and its VP8 bytes.
fn vp8_payload(p: &[u8]) -> Option<(bool, &[u8])> {
    let first = *p.first()?;
    if p.len() < 12 || first >> 6 != 2 || p[1] & 0x7f != 96 {
        return None;
    }
    let mut end = p.len();
    if first & 0x20 != 0 {
        end = end.checked_sub(usize::from(p[end - 1]))?;
    }
    let mut at = 12 + 4 * usize::from(first & 0x0f);
    if first & 0x10 != 0 {
        let words = p.get(at + 2..at + 4)?;
        at += 4 + 4 * usize::from(u16::from_be_bytes([words[0], words[1]]));
    }
    let payload = p.get(at..end)?;
    let d = *payload.first()?;
    let mut at = 1;
    if d & 0x80 != 0 {
        let x = *payload.get(at)?;
        at += 1;
        if x & 0x80 != 0 {
            at += if payload.get(at)? & 0x80 != 0 { 2 } else { 1 };
        }
        at += usize::from(x & 0x40 != 0) + usize::from(x & 0x30 != 0);
    }
    Some((d & 0x17 == 0x10, payload.get(at..)?))
}

/// Video coming in on a call: RTP packets in, pictures out at the shape
/// they were sent, which a sender may have cut to what its receivers keep.
pub struct VideoIn {
    run: Running,
    source: Ptr,
    sink: Ptr,
    /// A key picture too large came: what follows builds on it, until one
    /// that fits.
    refusing: std::cell::Cell<bool>,
}

unsafe impl Send for VideoIn {}

impl VideoIn {
    /// Starts a decoder for one person's video.
    pub fn start() -> Result<VideoIn, String> {
        let g = gst().ok_or("This computer has no GStreamer, which video needs.")?;
        // SAFETY: as declared by GStreamer.
        unsafe {
            let line = c"appsrc name=source is-live=true format=time do-timestamp=true \
                 caps=application/x-rtp,media=video,encoding-name=VP8,clock-rate=90000,payload=96 ! \
                 rtpjitterbuffer latency=80 drop-on-latency=true ! rtpvp8depay request-keyframe=true ! \
                 vp8dec ! videoconvert ! videoscale ! \
                 video/x-raw,format=RGB,pixel-aspect-ratio=1/1 ! \
                 appsink name=sink max-buffers=2 drop=true sync=false";
            let mut err: Ptr = ptr::null_mut();
            let pipeline = (g.parse_launch)(line.as_ptr(), &mut err);
            free_error(err);
            if pipeline.is_null() {
                return Err("Video could not be shown.".into());
            }
            let source = (g.bin_get_by_name)(pipeline, c"source".as_ptr());
            let sink = (g.bin_get_by_name)(pipeline, c"sink".as_ptr());
            let v = VideoIn {
                run: Running {
                    pipeline,
                    held: vec![source, sink],
                },
                source,
                sink,
                refusing: std::cell::Cell::new(false),
            };
            if source.is_null()
                || sink.is_null()
                || (g.set_state)(v.run.pipeline, STATE_PLAYING) == 0
            {
                return Err("Video could not be shown.".into());
            }
            Ok(v)
        }
    }

    /// One packet as it came. A key picture larger than a call's is not
    /// decoded, nor what builds on it.
    pub fn push(&self, packet: &[u8]) {
        match starts(packet) {
            Starts::Nothing => return,
            Starts::Key { fits } => self.refusing.set(!fits),
            Starts::Other => {}
        }
        if self.refusing.get() {
            return;
        }
        let Some(g) = gst() else { return };
        // SAFETY: the buffer is new, and appsrc takes it.
        unsafe {
            let b = (g.buffer_new_memdup)(packet.as_ptr(), packet.len());
            if !b.is_null() {
                (g.push_buffer)(self.source, b);
            }
        }
    }

    /// The newest picture, if one has come since the last.
    pub fn frame(&self) -> Option<Frame> {
        rgb_frame(self.sink)
    }
}

/// The newest RGB picture an `appsink` has.
fn rgb_frame(sink: Ptr) -> Option<Frame> {
    rgb_frame_waiting(sink, 0)
}

/// The next RGB picture of an `appsink`, waiting up to `wait_ns`.
fn rgb_frame_waiting(sink: Ptr, wait_ns: u64) -> Option<Frame> {
    let g = gst()?;
    // SAFETY: as in [`Camera::frame`].
    unsafe {
        let sample = (g.try_pull_sample)(sink, wait_ns);
        if sample.is_null() {
            return None;
        }
        let frame = (|| {
            let caps = (g.sample_get_caps)(sample);
            let buffer = (g.sample_get_buffer)(sample);
            if caps.is_null() || buffer.is_null() {
                return None;
            }
            let s = (g.caps_get_structure)(caps, 0);
            let (mut w, mut h) = (0, 0);
            if (g.structure_get_int)(s, c"width".as_ptr(), &mut w) == 0
                || (g.structure_get_int)(s, c"height".as_ptr(), &mut h) == 0
                || w <= 0
                || h <= 0
            {
                return None;
            }
            let stride = (w as usize * 3).div_ceil(4) * 4;
            let mut map: MapInfo = std::mem::zeroed();
            if (g.buffer_map)(buffer, &mut map, MAP_READ) == 0 {
                return None;
            }
            let want = stride * h as usize;
            let data =
                (map.size >= want).then(|| std::slice::from_raw_parts(map.data, want).to_vec());
            (g.buffer_unmap)(buffer, &mut map);
            Some(Frame {
                width: w,
                height: h,
                stride,
                data: data?,
            })
        })();
        (g.mini_object_unref)(sample);
        frame
    }
}

#[cfg(test)]
mod video_tests {
    use super::*;
    use std::time::{Duration, Instant};

    /// Between two, the test picture is cut to the shape the other keeps
    /// (here 208 by 360 of 640 by 360, a phone held upright), goes out as
    /// packets no bigger than a datagram leaves room for, and comes back
    /// whole at that shape: the decoder takes the size it is sent, never a
    /// fixed one.
    #[test]
    fn video_goes_out_cut_as_packets_and_comes_back_at_its_shape() {
        std::env::set_var("CARDINAL_UI_CAMERA", "test");
        if !video_present() {
            eprintln!("skipping: no GStreamer with VP8 here");
            return;
        }
        let camera = CallCamera::start(VIDEO_WIDTH, VIDEO_HEIGHT).expect("camera");
        let out = Encoder::start(208, 360, 500_000, 30).expect("encoder");
        let back = VideoIn::start().expect("decoder");
        let crop = crate::viewport::Crop::of(640.0 / 360.0, 208.0 / 360.0);
        assert_eq!(crop.pixels(VIDEO_WIDTH, VIDEO_HEIGHT), (216, 0, 208, 360));
        let (mut packets, mut biggest, mut pictures) = (0, 0, None);
        let begin = Instant::now();
        while begin.elapsed() < Duration::from_secs(4) {
            if let Some(f) = camera.frame(Duration::from_millis(20)) {
                assert_eq!((f.width, f.height), (VIDEO_WIDTH, VIDEO_HEIGHT));
                out.push(&crate::viewport::cut(&f, crop, 208, 360));
            }
            while let Some(p) = out.packet() {
                packets += 1;
                biggest = biggest.max(p.len());
                back.push(&p);
            }
            if let Some(f) = back.frame() {
                pictures = Some((f.width, f.height));
            }
        }
        assert!(packets > 20, "{packets} packets");
        assert!(biggest <= 1000 + 64, "a packet of {biggest} bytes");
        assert_eq!(pictures, Some((208, 360)));
    }

    /// An RTP packet starting a picture whose VP8 begins with `vp8`, after
    /// a descriptor `desc`.
    fn rtp(desc: &[u8], vp8: &[u8]) -> Vec<u8> {
        let mut p = vec![0x80, 0x80 | 96, 0, 1, 0, 0, 0, 1, 0, 0, 0, 9];
        p.extend_from_slice(desc);
        p.extend_from_slice(vp8);
        p
    }

    fn key(w: u16, h: u16) -> Vec<u8> {
        let mut f = vec![0x10, 0, 0, 0x9d, 1, 0x2a];
        f.extend_from_slice(&w.to_le_bytes());
        f.extend_from_slice(&h.to_le_bytes());
        f
    }

    /// A key picture says its size in its first packet: one larger than a
    /// call's, either way up, is told before anything is decoded.
    #[test]
    fn a_picture_larger_than_a_calls_is_told_by_what_it_says() {
        let fits = |w, h| starts(&rtp(&[0x10], &key(w, h)));
        for (w, h) in [
            (640, 360),
            (1280, 720),
            (720, 1280),
            (208, 360),
            (960, 960),
            (2, 2),
        ] {
            assert_eq!(fits(w, h), Starts::Key { fits: true }, "{w} by {h}");
            // the two high bits of each are its scale, not its size
            assert_eq!(fits(w | 0x4000, h | 0xc000), Starts::Key { fits: true });
        }
        for (w, h) in [
            (16383, 16383),
            (1281, 16),
            (16, 1281),
            (1280, 722),
            (1280, 1280),
            (16383, 1),
        ] {
            assert_eq!(fits(w, h), Starts::Key { fits: false }, "{w} by {h}");
        }
        // behind every descriptor, and the header's own extras
        let large = key(16383, 16383);
        for desc in [
            &[0x90, 0x80, 0x05][..],
            &[0x90, 0x80, 0x85, 1],
            &[0x90, 0x40, 1],
            &[0x90, 0xf0, 0x81, 2, 3, 4],
        ] {
            assert_eq!(
                starts(&rtp(desc, &large)),
                Starts::Key { fits: false },
                "{desc:?}"
            );
        }
        let mut more = rtp(&[], &[]);
        more[0] |= 0x10 | 0x20 | 1;
        more.extend_from_slice(&[0; 4]);
        more.extend_from_slice(&[0xbe, 0xde, 0, 1, 0, 0, 0, 0]);
        more.push(0x10);
        more.extend_from_slice(&large);
        more.extend_from_slice(&[0, 2]);
        assert_eq!(starts(&more), Starts::Key { fits: false });
        // in the midst of a picture, one that builds on another, and none
        assert_eq!(starts(&rtp(&[0x00], &large)), Starts::Other);
        assert_eq!(starts(&rtp(&[0x11], &large)), Starts::Other);
        assert_eq!(starts(&rtp(&[0x10], &[0x11])), Starts::Other);
        for none in [
            &rtp(&[0x10], &large[..9])[..],
            &rtp(&[0x10], &[]),
            &rtp(&[], &[]),
            &[],
            &[0x80; 11],
        ] {
            assert_eq!(starts(none), Starts::Nothing);
        }
        let mut padded = rtp(&[0x10], &large);
        padded[0] |= 0x20;
        *padded.last_mut().unwrap() = 255;
        assert_eq!(starts(&padded), Starts::Nothing);
    }

    /// Real pictures: one too large is not shown, and the next that fits is.
    #[test]
    fn a_picture_too_large_is_not_decoded() {
        std::env::set_var("CARDINAL_UI_CAMERA", "test");
        if !video_present() {
            eprintln!("skipping: no GStreamer with VP8 here");
            return;
        }
        let camera = CallCamera::start(VIDEO_WIDTH, VIDEO_HEIGHT).expect("camera");
        let back = VideoIn::start().expect("decoder");
        let whole = crate::viewport::Crop::of(640.0 / 360.0, 640.0 / 360.0);
        let mut seen = std::collections::BTreeSet::new();
        let mut large = 0;
        for (w, h) in [(1920, 1080), (640, 360)] {
            let out = Encoder::start(w, h, 500_000, 30).expect("encoder");
            let begin = Instant::now();
            while begin.elapsed() < Duration::from_secs(3) {
                if let Some(f) = camera.frame(Duration::from_millis(20)) {
                    out.push(&crate::viewport::cut(&f, whole, w, h));
                }
                while let Some(p) = out.packet() {
                    large += usize::from(starts(&p) == Starts::Key { fits: false });
                    back.push(&p);
                }
                if let Some(f) = back.frame() {
                    seen.insert((f.width, f.height));
                }
            }
        }
        assert!(large > 0, "no large picture was sent");
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), [(640, 360)]);
    }

    /// A sender whose shape changes mid-call starts a new stream: the same
    /// decoder follows it to the new shape.
    #[test]
    fn a_decoder_follows_a_sender_to_a_new_shape() {
        std::env::set_var("CARDINAL_UI_CAMERA", "test");
        if !video_present() {
            eprintln!("skipping: no GStreamer with VP8 here");
            return;
        }
        let camera = CallCamera::start(VIDEO_WIDTH, VIDEO_HEIGHT).expect("camera");
        let back = VideoIn::start().expect("decoder");
        let mut seen = Vec::new();
        for (w, h) in [(640, 360), (208, 360)] {
            let out = Encoder::start(w, h, 500_000, 30).expect("encoder");
            let crop = crate::viewport::Crop::of(640.0 / 360.0, f64::from(w) / f64::from(h));
            let begin = Instant::now();
            let mut last = None;
            while begin.elapsed() < Duration::from_secs(3) {
                if let Some(f) = camera.frame(Duration::from_millis(20)) {
                    out.push(&crate::viewport::cut(&f, crop, w, h));
                }
                while let Some(p) = out.packet() {
                    back.push(&p);
                }
                if let Some(f) = back.frame() {
                    last = Some((f.width, f.height));
                }
            }
            seen.push(last);
        }
        assert_eq!(seen, vec![Some((640, 360)), Some((208, 360))]);
    }

    /// On a group call each size is its own encoder, of the shape cut for
    /// it: pictures go in, and come back out of a decoder at that shape. A
    /// key picture asked for is made.
    #[test]
    fn a_size_cut_for_a_group_comes_back_at_its_shape() {
        std::env::set_var("CARDINAL_UI_CAMERA", "test");
        if !video_present() {
            eprintln!("skipping: no GStreamer with VP8 here");
            return;
        }
        let g = gst().unwrap();
        // SAFETY: GStreamer names its event types; a name is static.
        let name =
            unsafe { std::ffi::CStr::from_ptr((g.event_type_get_name)(EVENT_CUSTOM_DOWNSTREAM)) };
        assert_eq!(name.to_str(), Ok("custom-downstream"));
        let camera = CallCamera::start(GROUP_WIDTH, GROUP_HEIGHT).expect("camera");
        let small = Encoder::start(176, 314, 150_000, 60).expect("encoder");
        let back = VideoIn::start().expect("decoder");
        let crop = crate::viewport::Crop::of(16.0 / 9.0, 9.0 / 16.0);
        let (mut shown, mut packets, mut keyed) = (None, 0, false);
        let begin = Instant::now();
        while begin.elapsed() < Duration::from_secs(4) {
            if let Some(f) = camera.frame(Duration::from_millis(30)) {
                assert_eq!((f.width, f.height), (GROUP_WIDTH, GROUP_HEIGHT));
                small.push(&crate::viewport::cut(&f, crop, 176, 314));
            }
            while let Some(p) = small.packet() {
                packets += 1;
                back.push(&p);
            }
            if let Some(f) = back.frame() {
                shown = Some((f.width, f.height));
            }
            if !keyed && begin.elapsed() > Duration::from_secs(2) {
                keyed = small.key();
            }
        }
        assert!(packets > 20, "{packets} packets");
        assert!(keyed, "the encoder took the ask for a key picture");
        assert_eq!(shown, Some((176, 314)));
    }
}
