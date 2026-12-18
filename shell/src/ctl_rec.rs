//! Lightweight Screen Recorder using Qualcomm Venus H.264 hardware encoder
//! (/dev/video7 h264_v4l2m2m via cheip-helper kmsgrab) with clean automatic
//! snapshot-pipe fallback when kmsgrab is unavailable.

use crate::controller::{push_toggles, shared, toast, ui_handle};
use crate::{AppWindow, Shell, Sys};
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static RECORDING: AtomicBool = AtomicBool::new(false);
static STARTED_SEC: AtomicU64 = AtomicU64::new(0);

#[cfg(feature = "native")]
struct PipeRec {
    child: std::process::Child,
    tx: std::sync::mpsc::SyncSender<Vec<u8>>,
}

thread_local! {
    static OUT_PATH: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
    static TICK: RefCell<Option<slint::Timer>> = const { RefCell::new(None) };
    static PIPE_TIMER: RefCell<Option<slint::Timer>> = const { RefCell::new(None) };
    #[cfg(feature = "native")]
    static PIPE: RefCell<Option<PipeRec>> = const { RefCell::new(None) };
}

pub fn is_recording() -> bool {
    RECORDING.load(Ordering::Relaxed)
}

fn sync_ui(ui: &AppWindow) {
    let on = is_recording();
    let s = ui.global::<Sys>();
    s.set_recording(on);
    if !on {
        s.set_rec_elapsed("".into());
    }
    if let Some(st) = shared() {
        if let Ok(mut st) = st.try_borrow_mut() {
            if let Some(t) = st.toggles.iter_mut().find(|t| t.id == "rec") {
                t.on = on;
            }
            push_toggles(ui, &st);
        }
    }
}

pub fn toggle(ui: &AppWindow) {
    if is_recording() {
        stop(ui);
    } else {
        start(ui);
    }
}

fn start(ui: &AppWindow) {
    let live = shared().map(|s| s.borrow().live).unwrap_or(false);
    let dir = crate::files::home().join("Movies");
    let _ = std::fs::create_dir_all(&dir);
    let name = format!("Recording_{}.mp4", chrono::Local::now().format("%Y%m%d_%H%M%S"));
    let path = dir.join(name);
    OUT_PATH.with(|p| *p.borrow_mut() = Some(path.clone()));
    RECORDING.store(true, Ordering::SeqCst);
    STARTED_SEC.store(crate::keys::mono_secs(), Ordering::Relaxed);
    ui.global::<Shell>().set_controls_open(false);
    sync_ui(ui);
    toast(ui, "Screen recording started");

    // Elapsed time display timer (only runs while recording)
    let t = slint::Timer::default();
    t.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(1), || {
        if !is_recording() {
            TICK.with(|x| *x.borrow_mut() = None);
            return;
        }
        let secs = crate::keys::mono_secs().saturating_sub(STARTED_SEC.load(Ordering::Relaxed));
        if let Some(ui) = ui_handle() {
            ui.global::<Sys>().set_rec_elapsed(format!("{}:{:02}", secs / 60, secs % 60).into());
        }
    });
    TICK.with(|x| *x.borrow_mut() = Some(t));

    if !live {
        return;
    }

    #[cfg(feature = "native")]
    {
        let p_str = path.to_string_lossy().to_string();
        let path_fb = path.clone();
        std::thread::spawn(move || {
            let started = crate::system::helper(&["rec", "start", &p_str]);
            std::thread::sleep(std::time::Duration::from_millis(1400));
            if !is_recording() {
                return;
            }
            let alive = started && std::process::Command::new("doas")
                .args(["/usr/libexec/cheip/cheip-helper", "rec", "status"])
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "running")
                .unwrap_or(false);
            if !alive {
                // kmsgrab unavailable on this DRM driver: gracefully fall back to snapshot-pipe encoder
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = ui_handle() {
                        if is_recording() {
                            start_pipe_fallback(&ui, path_fb);
                        }
                    }
                });
            }
        });
    }
}

#[cfg(feature = "native")]
fn start_pipe_fallback(ui: &AppWindow, path: PathBuf) {
    let shot = match ui.window().take_snapshot() {
        Ok(b) => b,
        Err(_) => {
            stop(ui);
            toast(ui, "Screen recorder unavailable");
            return;
        }
    };
    let (w, h) = (shot.width(), shot.height());
    // Ensure even dimensions for YUV420p H.264 / MPEG4 encoders
    let ew = (w & !1).max(2);
    let eh = (h & !1).max(2);
    let size_arg = format!("{w}x{h}");
    let crop_vf = format!("crop={ew}:{eh}:0:0,format=yuv420p");
    let use_venus = std::path::Path::new("/dev/video7").exists();
    let mut cmd = std::process::Command::new("ffmpeg");
    cmd.args([
        "-y", "-loglevel", "error",
        "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size_arg, "-r", "12", "-i", "-",
        "-vf", &crop_vf,
    ]);
    if use_venus {
        cmd.args(["-c:v", "h264_v4l2m2m", "-b:v", "3000k"]);
    } else {
        cmd.args(["-c:v", "libx264", "-preset", "ultrafast", "-crf", "28"]);
    }
    cmd.args(["-movflags", "+faststart", path.to_string_lossy().as_ref()]);
    cmd.stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());

    let Ok(mut child) = cmd.spawn() else {
        stop(ui);
        toast(ui, "Install ffmpeg to record screen");
        return;
    };
    let Some(mut stdin) = child.stdin.take() else {
        let _ = child.kill();
        stop(ui);
        return;
    };
    let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(3);
    std::thread::spawn(move || {
        use std::io::Write;
        while let Ok(buf) = rx.recv() {
            if stdin.write_all(&buf).is_err() {
                break;
            }
        }
        let _ = stdin.flush();
    });
    PIPE.with(|p| *p.borrow_mut() = Some(PipeRec { child, tx }));
    let pt = slint::Timer::default();
    pt.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(83), move || {
        if !is_recording() {
            PIPE_TIMER.with(|x| *x.borrow_mut() = None);
            return;
        }
        let Some(ui) = ui_handle() else { return };
        if let Ok(frame) = ui.window().take_snapshot() {
            if frame.width() == w && frame.height() == h {
                let bytes = frame.as_bytes().to_vec();
                PIPE.with(|p| {
                    if let Some(pr) = p.borrow().as_ref() {
                        let _ = pr.tx.try_send(bytes);
                    }
                });
            }
        }
    });
    PIPE_TIMER.with(|x| *x.borrow_mut() = Some(pt));
}

pub fn stop(ui: &AppWindow) {
    if !RECORDING.swap(false, Ordering::SeqCst) {
        return;
    }
    TICK.with(|x| *x.borrow_mut() = None);
    PIPE_TIMER.with(|x| *x.borrow_mut() = None);
    sync_ui(ui);

    let live = shared().map(|s| s.borrow().live).unwrap_or(false);
    #[cfg(feature = "native")]
    {
        if let Some(mut pr) = PIPE.with(|p| p.borrow_mut().take()) {
            drop(pr.tx);
            std::thread::spawn(move || {
                let _ = pr.child.wait();
                let _ = slint::invoke_from_event_loop(|| {
                    if let (Some(ui), Some(st)) = (ui_handle(), shared()) {
                        crate::ctl_files::index(&ui, &st, true);
                    }
                });
            });
        } else if live {
            std::thread::spawn(|| {
                crate::system::helper(&["rec", "stop"]);
                let _ = slint::invoke_from_event_loop(|| {
                    if let (Some(ui), Some(st)) = (ui_handle(), shared()) {
                        crate::ctl_files::index(&ui, &st, true);
                    }
                });
            });
        }
    }
    let _ = live;
    toast(ui, "Recording saved to Movies");
}
