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
