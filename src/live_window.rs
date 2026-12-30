//! Optional, user-initiated Wayland window sharing. The system portal chooser
//! grants one video-only PipeWire stream. No frame is written to disk.
use std::{
    io::{self, Read},
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const MAX_WIDTH: u32 = 1920;
const MAX_HEIGHT: u32 = 1080;
const HELPER: &str = include_str!("../scripts/live-window.py");

#[derive(Debug)]
struct Frame {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

fn read_frame(reader: &mut impl Read) -> io::Result<Frame> {
    let mut header = [0; 12];
    reader.read_exact(&mut header)?;
    let width = u32::from_le_bytes(header[4..8].try_into().unwrap());
    let height = u32::from_le_bytes(header[8..12].try_into().unwrap());
    if &header[..4] != b"SFX1"
        || !(1..=MAX_WIDTH).contains(&width)
        || !(1..=MAX_HEIGHT).contains(&height)
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Invalid live video frame",
        ));
    }
    let mut rgba = vec![0; (width * height * 4) as usize];
    reader.read_exact(&mut rgba)?;
    Ok(Frame {
        width,
        height,
        rgba,
    })
}

#[derive(Default)]
struct Frames {
    latest: Option<Frame>,
    error: Option<String>,
    closed: bool,
}

struct Sharing {
    child: Child,
    frames: Arc<Mutex<Frames>>,
    last_frame: Option<Instant>,
}

impl Drop for Sharing {
    fn drop(&mut self) {
        // Closing the stdin sentinel also tells the helper to exit on parent
        // death; kill/wait here ensures Stop is immediate and reaps it.
        drop(self.child.stdin.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
pub(crate) struct LiveWindow {
    sharing: Option<Sharing>,
    status: String,
}

impl LiveWindow {
    pub(crate) fn label(&self) -> String {
        match &self.sharing {
            Some(s)
                if s.last_frame
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(5)) =>
            {
                "Sharing (click to stop)".into()
            }
            Some(s) if s.last_frame.is_some() => "Waiting for video (click to stop)".into(),
            Some(_) => "Selecting / connecting (click to cancel)".into(),
            None if self.status.is_empty() => "Choose window".into(),
            None => format!("{}; retry", self.status),
        }
    }

    pub(crate) fn toggle(&mut self) {
        if self.sharing.is_some() {
            self.stop();
        } else if let Err(error) = self.start() {
            self.status = error.to_string();
        }
    }

    pub(crate) fn stop(&mut self) {
        self.sharing = None;
        self.status.clear();
    }

    fn start(&mut self) -> io::Result<()> {
        if !cfg!(target_os = "linux") {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Live windows require Linux",
            ));
        }
        // Use the system Python, whose distro GI bindings match GStreamer;
        // never launch a shell or interpolate a selected window/path.
        let mut child = Command::new("/usr/bin/python3")
            .args(["-I", "-u", "-c", HELPER])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut stdout = child.stdout.take().unwrap();
        let stderr = child.stderr.take().unwrap();
        let frames = Arc::new(Mutex::new(Frames::default()));
        let sharing = Sharing {
            child,
            frames: frames.clone(),
            last_frame: None,
        };
        let latest = frames.clone();
        let reader = thread::Builder::new()
            .name("slofox-live-frames".into())
            .spawn(move || {
                loop {
                    match read_frame(&mut stdout) {
                        Ok(frame) => {
                            // Replace, rather than queue, the last frame. A slow
                            // render thread cannot accumulate seconds of video.
                            latest.lock().unwrap().latest = Some(frame);
                        }
                        Err(error) => {
                            let mut state = latest.lock().unwrap();
                            state.closed = true;
                            state.latest = None;
                            if error.kind() != io::ErrorKind::UnexpectedEof {
                                state.error = Some("Invalid window video stream".into());
                            }
                            break;
                        }
                    }
                }
            });
        if let Err(error) = reader {
            drop(sharing);
            return Err(error);
        }
        let reader = thread::Builder::new()
            .name("slofox-live-status".into())
            .spawn(move || {
                // Drain the bounded diagnostic without accumulating unbounded logs.
                let mut reader = stderr;
                let mut chunk = [0; 512];
                let mut message = Vec::new();
                while let Ok(n) = reader.read(&mut chunk) {
                    if n == 0 {
                        break;
                    }
                    message
                        .extend_from_slice(&chunk[..n.min(512usize.saturating_sub(message.len()))]);
                }
                if !message.is_empty() {
                    let message = String::from_utf8_lossy(&message);
                    let message: String = message
                        .lines()
                        .last()
                        .unwrap_or("Window sharing failed")
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(140)
                        .collect();
                    frames.lock().unwrap().error = Some(message);
                }
            });
        if let Err(error) = reader {
            drop(sharing);
            return Err(error);
        }
        self.status.clear();
        // Keep the child and its stdin sentinel owned by this session.
        self.sharing = Some(sharing);
        Ok(())
    }

    fn poll(&mut self) -> Option<Frame> {
        let s = self.sharing.as_mut()?;
        let exited = !matches!(s.child.try_wait(), Ok(None));
        let (closed, error, frame) = {
            let mut state = s.frames.lock().unwrap();
            (state.closed, state.error.clone(), state.latest.take())
        };
        if exited || closed {
            self.sharing = None;
            self.status = error.unwrap_or_else(|| "Window sharing ended".into());
            return None;
        }
        if let Some(frame) = &frame {
            if s.last_frame.is_none() {
                info!(
                    "Live window: first frame {} × {}",
                    frame.width, frame.height
                );
            }
            s.last_frame = Some(Instant::now());
        }
        frame
    }

    fn displaying(&self) -> bool {
        self.sharing
            .as_ref()
            .and_then(|s| s.last_frame)
            // Do not display a frame forever when a window is no longer
            // available. The capture can resume without another chooser.
            .is_some_and(|t| t.elapsed() < Duration::from_secs(5))
    }
}

/// Both layouts use the same presentation texture. A PNG is the fallback
/// before the first live frame, on Stop, or when the stream is unavailable.
#[derive(Resource, Default)]
pub(crate) struct DemoMedia {
    pub(crate) handle: Option<Handle<Image>>,
    pub(crate) aspect: f32,
    path: Option<Option<std::path::PathBuf>>,
    live: bool,
}

impl DemoMedia {
    fn set_frame(&mut self, frame: Frame, images: &mut Assets<Image>) {
        self.aspect = frame.width as f32 / frame.height as f32;
        // Reuse the texture handle for the usual same-size frame, recreating
        // only when the shared window dimensions change.
        if self.live
            && let Some(mut image) = self.handle.as_ref().and_then(|h| images.get_mut(h))
            && image.width() == frame.width
            && image.height() == frame.height
        {
            image.data = Some(frame.rgba);
        } else {
            self.handle = Some(images.add(Image::new(
                Extent3d {
                    width: frame.width,
                    height: frame.height,
                    depth_or_array_layers: 1,
                },
                TextureDimension::D2,
                frame.rgba,
                TextureFormat::Rgba8UnormSrgb,
                RenderAssetUsages::default(),
            )));
        }
        if !self.live {
            info!("Demo media: live texture ready");
        }
        self.live = true;
    }

    fn fallback(&mut self, path: &Option<std::path::PathBuf>, images: &mut Assets<Image>) {
        if !self.live && self.path.as_ref() == Some(path) {
            return;
        }
        let image = path
            .as_ref()
            .and_then(|p| match crate::studio::demo_set::read_screen(p) {
                Ok(img) => Some(img),
                Err(error) => {
                    warn!("Demo screen: {error}");
                    None
                }
            })
            .unwrap_or_else(slofox::signs::StudioSigns::demo_preview_image);
        self.aspect = image.width() as f32 / image.height().max(1) as f32;
        self.handle = Some(images.add(image));
        self.path = Some(path.clone());
        if self.live {
            info!("Demo media: restored still image");
        }
        self.live = false;
    }
}

pub(crate) fn update_media(
    mut session: ResMut<crate::Session>,
    mut media: ResMut<DemoMedia>,
    mut images: ResMut<Assets<Image>>,
) {
    if session.options.demo_setup_preview {
        return;
    }
    if let Some(frame) = session.live_window.poll() {
        media.set_frame(frame, &mut images);
    } else if !session.live_window.displaying()
        && (media.live || media.path.as_ref() != Some(&session.options.demo_screen))
    {
        media.fallback(&session.options.demo_screen, &mut images);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn packet(w: u32, h: u32, data: &[u8]) -> Vec<u8> {
        [b"SFX1".as_slice(), &w.to_le_bytes(), &h.to_le_bytes(), data].concat()
    }
    #[test]
    fn bounded_protocol_handles_frames_and_rejects_bad_sizes() {
        let bytes = packet(2, 1, &[1, 2, 3, 255, 4, 5, 6, 255]);
        let frame = read_frame(&mut bytes.as_slice()).unwrap();
        assert_eq!(
            (frame.width, frame.height, frame.rgba),
            (2, 1, vec![1, 2, 3, 255, 4, 5, 6, 255])
        );
        for (w, h) in [(0, 1), (1921, 1), (1, 1081), (u32::MAX, u32::MAX)] {
            assert!(read_frame(&mut packet(w, h, &[]).as_slice()).is_err());
        }
        assert!(read_frame(&mut packet(2, 1, &[0]).as_slice()).is_err());
        assert!(read_frame(&mut b"BAD!00000000".as_slice()).is_err());
    }
    #[test]
    fn same_size_reuses_handle_and_fallback_replaces_live_pixels() {
        let mut m = DemoMedia::default();
        let mut images = Assets::<Image>::default();
        let frame = |value| Frame {
            width: 2,
            height: 1,
            rgba: vec![value; 8],
        };
        m.set_frame(frame(1), &mut images);
        let handle = m.handle.clone();
        m.set_frame(frame(2), &mut images);
        assert_eq!(handle, m.handle);
        assert_eq!(
            images.get(handle.as_ref().unwrap()).unwrap().data,
            Some(vec![2; 8])
        );
        m.set_frame(
            Frame {
                width: 1,
                height: 2,
                rgba: vec![3; 8],
            },
            &mut images,
        );
        assert_ne!(handle, m.handle);
        assert_eq!(m.aspect, 0.5);
        let live = m.handle.clone();
        m.fallback(&None, &mut images);
        assert_ne!(live, m.handle);
        assert!(!m.live);
        let fallback = m.handle.clone();
        m.fallback(&None, &mut images);
        assert_eq!(fallback, m.handle);
    }
}
