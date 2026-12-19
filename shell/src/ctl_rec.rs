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
                            start_pipe_fallback(&ui, path_fb, true);
                        }
                    }
                });
            }
        });
    }
}

#[cfg(feature = "native")]
fn start_pipe_fallback(ui: &AppWindow, path: PathBuf, allow_venus: bool) {
    let shot = match ui.window().take_snapshot() {
        Ok(b) => b,
        Err(_) => {
            stop(ui);
            toast(ui, "Screen recorder unavailable");
            return;
        }
    };
    let (w, h) = (shot.width(), shot.height());
    let size_arg = format!("{w}x{h}");
    // Dynamically detect Qualcomm Venus H.264 encoder (/dev/video6 on SM-T295)
    let has_venus = std::fs::read_dir("/sys/class/video4linux")
        .ok()
        .map(|rd| {
            rd.flatten().any(|e| {
                std::fs::read_to_string(e.path().join("name"))
                    .map(|n| n.to_lowercase().contains("venus-encoder"))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false);
    let use_venus = allow_venus && has_venus;
    // Scale down to <= 540px short edge (even dims) so UI stays smooth at 60fps while recording
    let (sw, sh) = if w <= h {
        let nw = w.min(540) & !1;
        let nh = ((h as u64 * nw as u64 / w.max(1) as u64) as u32) & !1;
        (nw.max(2), nh.max(2))
    } else {
        let nh = h.min(540) & !1;
        let nw = ((w as u64 * nh as u64 / h.max(1) as u64) as u32) & !1;
        (nw.max(2), nh.max(2))
    };
    let crop_vf = if use_venus {
        format!("scale={sw}:{sh}:flags=fast_bilinear,format=nv12")
    } else {
        format!("scale={sw}:{sh}:flags=fast_bilinear,format=yuv420p")
    };
    let mut cmd = std::process::Command::new("ffmpeg");
    cmd.args([
        "-y", "-loglevel", "error",
        "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size_arg, "-r", "12", "-i", "-",
        "-vf", &crop_vf,
    ]);
    if use_venus {
        cmd.args(["-c:v", "h264_v4l2m2m", "-b:v", "2500k"]);
    } else {
        cmd.args(["-c:v", "libx264", "-preset", "ultrafast", "-threads", "2", "-crf", "28"]);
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
    let retry_path = path.clone();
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
                let dead = PIPE.with(|p| {
                    if let Some(pr) = p.borrow().as_ref() {
                        matches!(pr.tx.try_send(bytes), Err(std::sync::mpsc::TrySendError::Disconnected(_)))
                    } else {
                        false
                    }
                });
                if dead {
                    if let Some(mut pr) = PIPE.with(|p| p.borrow_mut().take()) {
                        drop(pr.tx);
                        let _ = pr.child.wait();
                    }
                    PIPE_TIMER.with(|x| *x.borrow_mut() = None);
                    if use_venus {
                        // Venus encoder exited: transparently retry with software libx264
                        start_pipe_fallback(&ui, retry_path.clone(), false);
                    } else {
                        stop(&ui);
                    }
                }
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

    let out_path = OUT_PATH.with(|p| p.borrow_mut().take());
    let live = shared().map(|s| s.borrow().live).unwrap_or(false);
    #[cfg(feature = "native")]
    {
        fn finish_toast(p: Option<PathBuf>) {
            let saved = p
                .as_ref()
                .and_then(|f| std::fs::metadata(f).ok())
                .map(|m| m.len() > 0)
                .unwrap_or(false);
            let _ = slint::invoke_from_event_loop(move || {
                if let (Some(ui), Some(st)) = (ui_handle(), shared()) {
                    crate::ctl_files::index(&ui, &st, true);
                    toast(&ui, if saved { "Recording saved to Movies" } else { "Screen recording failed" });
                }
            });
        }
        if let Some(mut pr) = PIPE.with(|p| p.borrow_mut().take()) {
            drop(pr.tx);
            std::thread::spawn(move || {
                let _ = pr.child.wait();
                finish_toast(out_path);
            });
            return;
        } else if live {
            std::thread::spawn(move || {
                crate::system::helper(&["rec", "stop"]);
                finish_toast(out_path);
            });
            return;
        }
    }
    let _ = (live, out_path);
    toast(ui, "Recording saved to Movies");
}
