//! Aspect-preserving window size controls. Sizes use whole pixels rather than
//! resizing the studio cameras or stretching the rendered image.
use bevy::{
    ecs::system::{NonSendMarker, SystemParam},
    input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
    window::{
        Monitor, OnMonitor, PrimaryMonitor, PrimaryWindow, WindowEvent, WindowMode, WindowResized,
    },
    winit::WINIT_WINDOWS,
};

use crate::{Session, settings::Menu};

const MIN_UNITS: u32 = 40;
const MAX_UNITS: u32 = 120;
const STEP_UNITS: u32 = 5;

fn aspect_units(shorts: bool) -> UVec2 {
    if shorts {
        UVec2::new(9, 16)
    } else {
        UVec2::new(16, 9)
    }
}

/// Reserve some space for taskbars and window decorations. Bevy exposes the
/// full monitor geometry, not the compositor's usable work area.
fn max_units(ratio: UVec2, monitor: Option<(UVec2, f64)>) -> u32 {
    monitor.map_or(MAX_UNITS, |(size, scale)| {
        let scale = scale.max(1.0);
        let width = size.x.saturating_sub((32.0 * scale).ceil() as u32);
        let height = size.y.saturating_sub((64.0 * scale).ceil() as u32);
        (width / ratio.x)
            .min(height / ratio.y)
            .clamp(MIN_UNITS, MAX_UNITS)
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Direction {
    Bigger,
    Smaller,
}

/// Round to the largest complete aspect-ratio rectangle fitting the current
/// size, then use an integer step along both axes. If the next full step
/// exceeds the monitor limit, use the largest available complete rectangle.
fn next_size(
    current: UVec2,
    shorts: bool,
    direction: Direction,
    monitor: Option<(UVec2, f64)>,
) -> Option<UVec2> {
    let ratio = aspect_units(shorts);
    let units = (current.x / ratio.x).min(current.y / ratio.y);
    let limit = max_units(ratio, monitor);
    let next = match direction {
        Direction::Bigger if units >= limit => return None,
        Direction::Bigger => units.saturating_add(STEP_UNITS).clamp(MIN_UNITS, limit),
        Direction::Smaller => units.saturating_sub(STEP_UNITS).clamp(MIN_UNITS, limit),
    };
    let next = ratio * next;
    (next != current).then_some(next)
}

fn direction(input: &KeyboardInput, menu_open: bool) -> Option<Direction> {
    if input.state != ButtonState::Pressed || input.repeat {
        return None;
    }
    // Dedicated function keys also work in menus; normal + and - must
    // remain available for entering text and signed numeric settings.
    match input.key_code {
        KeyCode::F6 => return Some(Direction::Bigger),
        KeyCode::F5 => return Some(Direction::Smaller),
        _ if menu_open => return None,
        KeyCode::NumpadAdd => return Some(Direction::Bigger),
        KeyCode::NumpadSubtract => return Some(Direction::Smaller),
        _ => {}
    }
    match &input.logical_key {
        Key::Character(c) if c.as_str() == "+" => Some(Direction::Bigger),
        Key::Character(c) if c.as_str() == "-" => Some(Direction::Smaller),
        _ => None,
    }
}

#[derive(SystemParam)]
pub(crate) struct ResizeBackend<'w, 's> {
    synchronous_resize: Local<'s, Option<(Entity, UVec2)>>,
    resized: MessageWriter<'w, WindowResized>,
    window_events: MessageWriter<'w, WindowEvent>,
    _main_thread: NonSendMarker,
}

pub(crate) fn controls(
    mut keyboard: MessageReader<KeyboardInput>,
    session: Res<Session>,
    menu: Res<Menu>,
    mut windows: Query<(Entity, &mut Window, Option<&OnMonitor>), With<PrimaryWindow>>,
    monitors: Query<&Monitor>,
    primary: Query<&Monitor, With<PrimaryMonitor>>,
    mut backend: ResizeBackend,
) {
    let Ok((entity, mut window, on_monitor)) = windows.single_mut() else {
        keyboard.clear();
        backend.synchronous_resize.take();
        return;
    };
    // X11 acknowledges native resize requests with a subsequent Resized
    // event. Wayland (and some other backends) instead return the actual new
    // size immediately. Publish that acknowledgement at the start of the
    // following update, so the camera and renderer see the same size.
    if let Some((owner, actual)) = backend.synchronous_resize.take()
        && owner == entity
        && window.physical_size() != actual
    {
        window
            .resolution
            .set_physical_resolution(actual.x, actual.y);
        let event = WindowResized {
            window: entity,
            width: window.width(),
            height: window.height(),
        };
        backend.resized.write(event.clone());
        backend.window_events.write(event.into());
    }
    let monitor = on_monitor
        .and_then(|link| monitors.get(link.0).ok())
        .or_else(|| primary.single().ok())
        .map(|monitor| (monitor.physical_size(), monitor.scale_factor));
    let current = window.physical_size();
    let mut desired = current;
    for input in keyboard.read() {
        if input.window != entity || window.mode != WindowMode::Windowed {
            continue;
        }
        let Some(direction) = direction(input, menu.open || menu.recording_open) else {
            continue;
        };
        if let Some(size) = next_size(desired, session.options.shorts, direction, monitor) {
            desired = size;
        }
    }
    if desired == current {
        return;
    }

    // Do not change the Bevy Window component before the native resize is
    // acknowledged. On an asynchronous backend this would otherwise cause
    // depth and color attachments to have different extents for one frame.
    // Use the safe Winit handle on the main thread; never chase resize
    // events with additional requests.
    WINIT_WINDOWS.with_borrow(|windows| {
        let Some(native) = windows.get_window(entity) else {
            return;
        };
        let mut target = native.inner_size();
        target.width = desired.x;
        target.height = desired.y;
        if !window.resizable {
            // Fixed-size hints must follow each requested size, particularly
            // on Wayland, where request_inner_size doesn't adjust them.
            // Update both before the next compositor commit.
            if desired.x > current.x || desired.y > current.y {
                native.set_max_inner_size(Some(target));
                native.set_min_inner_size(Some(target));
            } else {
                native.set_min_inner_size(Some(target));
                native.set_max_inner_size(Some(target));
            }
        }
        if let Some(actual) = native.request_inner_size(target) {
            *backend.synchronous_resize = Some((entity, UVec2::new(actual.width, actual.height)));
        }
        info!(
            "Studio window resize requested: {} × {}",
            desired.x, desired.y
        );
    });
}

/// Responsive heights for menu rows whose text wraps differently in small
/// Shorts windows. Classic rows retain their existing original heights.
#[derive(Component)]
pub(crate) struct PortraitHeight {
    wide: f32,
    narrow: f32,
    minimum: bool,
}

impl PortraitHeight {
    pub(crate) fn height(wide: f32, narrow: f32) -> Self {
        Self {
            wide,
            narrow,
            minimum: false,
        }
    }

    pub(crate) fn min_height(wide: f32, narrow: f32) -> Self {
        Self {
            wide,
            narrow,
            minimum: true,
        }
    }

    fn value(&self, width: u32) -> Val {
        px(if width <= 420 { self.narrow } else { self.wide })
    }
}

pub(crate) fn responsive_menu_heights(
    session: Res<Session>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut rows: Query<(&PortraitHeight, &mut Node)>,
) {
    if !session.options.shorts {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    for (height, mut row) in &mut rows {
        let desired = height.value(window.physical_width());
        if height.minimum {
            if row.min_height != desired {
                row.min_height = desired;
            }
        } else if row.height != desired {
            row.height = desired;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Direction::*;

    #[test]
    fn exact_reversible_steps_in_both_studio_modes() {
        for (shorts, initial, larger) in [
            (true, UVec2::new(540, 960), UVec2::new(585, 1040)),
            (false, UVec2::new(1280, 720), UVec2::new(1360, 765)),
        ] {
            assert_eq!(next_size(initial, shorts, Bigger, None), Some(larger));
            assert_eq!(next_size(larger, shorts, Smaller, None), Some(initial));
            let ratio = aspect_units(shorts);
            assert_eq!(larger.x * ratio.y, larger.y * ratio.x);
        }
    }

    #[test]
    fn monitor_bounds_use_partial_exact_step_and_do_not_bounce() {
        let monitor = Some((UVec2::new(1920, 1080), 1.0));
        let initial = UVec2::new(540, 960);
        let larger = next_size(initial, true, Bigger, monitor).unwrap();
        assert_eq!(larger, UVec2::new(567, 1008));
        assert_eq!(next_size(larger, true, Bigger, monitor), None);
        assert!(next_size(larger, true, Smaller, monitor).unwrap().x < larger.x);
        let oversized = UVec2::new(720, 1280);
        assert_eq!(next_size(oversized, true, Bigger, monitor), None);
    }

    #[test]
    fn dimensions_have_bounded_minimum_and_maximum() {
        assert_eq!(next_size(UVec2::new(360, 640), true, Smaller, None), None);
        assert_eq!(next_size(UVec2::new(1080, 1920), true, Bigger, None), None);
        assert_eq!(next_size(UVec2::new(640, 360), false, Smaller, None), None);
        assert_eq!(next_size(UVec2::new(1920, 1080), false, Bigger, None), None);
        assert_eq!(
            next_size(UVec2::new(1281, 723), false, Bigger, None),
            Some(UVec2::new(1360, 765))
        );
        let tiny_monitor = Some((UVec2::new(320, 240), 2.0));
        assert_eq!(
            next_size(UVec2::new(360, 640), true, Bigger, tiny_monitor),
            None
        );
    }

    fn key(code: KeyCode, logical: Key) -> KeyboardInput {
        KeyboardInput {
            key_code: code,
            logical_key: logical,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window: Entity::PLACEHOLDER,
        }
    }

    #[test]
    fn logical_plus_minus_and_function_keys_respect_menu_input() {
        // Plus is the physical right bracket on a German keyboard, not
        // normally the US Equal key.
        let plus = key(KeyCode::BracketRight, Key::Character("+".into()));
        let minus = key(KeyCode::Slash, Key::Character("-".into()));
        assert_eq!(direction(&plus, false), Some(Bigger));
        assert_eq!(direction(&minus, false), Some(Smaller));
        assert_eq!(direction(&plus, true), None);
        assert_eq!(direction(&minus, true), None);
        let f6 = key(KeyCode::F6, Key::F6);
        let f5 = key(KeyCode::F5, Key::F5);
        assert_eq!(direction(&f6, true), Some(Bigger));
        assert_eq!(direction(&f5, true), Some(Smaller));
        let mut repeated = f6;
        repeated.repeat = true;
        assert_eq!(direction(&repeated, false), None);
    }

    #[test]
    fn menu_height_follows_current_width() {
        let row = PortraitHeight::height(38.0, 54.0);
        assert_eq!(row.value(420), px(54));
        assert_eq!(row.value(423), px(38));
        assert_eq!(row.value(360), px(54));
        assert_eq!(row.value(720), px(38));
    }
}
