//! Explicit, interactive recording preparation. All PipeWire operations live off
//! the render thread; neither startup nor refreshing device choices opens audio.
use crate::{Session, settings::Menu};
use bevy::{
    input::mouse::{MouseScrollUnit, MouseWheel},
    prelude::*,
};
use slofox::{
    audio::{Capture, Device, Reader},
    config::Options,
    recording::{self, ManagedRouter, ManagedSink, PlaybackChoice, RoutingStatus, StreamSelector},
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread::{self, JoinHandle},
};

struct AudioRun {
    router: Option<ManagedRouter>,
    captures: Vec<Capture>,
    sink: Option<ManagedSink>,
    formant_scales: [f32; 2],
}
impl AudioRun {
    fn prepare(
        options: &Options,
        selection: &StreamSelector,
        mic: &Device,
        cancel: &AtomicBool,
    ) -> Result<Self, String> {
        let check = || {
            if cancel.load(Ordering::Acquire) {
                Err("Preparation cancelled".to_owned())
            } else {
                Ok(())
            }
        };
        let validate = || -> Result<(), String> {
            check()?;
            let (choices, mics) = recording::recording_sources()?;
            if !choices
                .iter()
                .any(|c| &c.selector == selection && c.count == 1)
            {
                return Err(
                    "Selected playback stream is missing or ambiguous; refresh and choose again"
                        .into(),
                );
            }
            if !mics
                .iter()
                .any(|m| m.name == mic.name && m.serial == mic.serial)
            {
                return Err(
                    "Selected microphone is no longer available; refresh and choose again".into(),
                );
            }
            Ok(())
        };
        validate()?;
        let mut run = Self {
            router: None,
            captures: Vec::new(),
            sink: Some(ManagedSink::ensure()?),
            formant_scales: [
                options.browser_formant_scale,
                options.microphone_formant_scale,
            ],
        };
        validate()?;
        let sink = run.sink.as_ref().unwrap();
        run.captures.push(Capture::start_managed(
            sink.serial(),
            true,
            "Browser",
            options.audio_diagnostics,
            options.browser_formant_scale,
        )?);
        check()?;
        run.captures.push(Capture::start_managed(
            &mic.serial,
            false,
            "Microphone",
            options.audio_diagnostics,
            options.microphone_formant_scale,
        )?);
        check()?;
        run.router = Some(ManagedRouter::start(selection.clone(), sink)?);
        check()?;
        Ok(run)
    }
    fn readers(&self, options: &Options) -> Vec<Reader> {
        self.captures
            .iter()
            .zip([options.browser_delay_ms, options.microphone_delay_ms])
            .map(|(capture, delay)| Reader::new(capture.signal.clone(), delay))
            .collect()
    }
    fn status(&self) -> RoutingStatus {
        self.router
            .as_ref()
            .map_or(RoutingStatus::Waiting, ManagedRouter::status)
    }
    fn stop(&mut self) -> Result<(), String> {
        let result = if let Some(router) = self.router.take() {
            router.stop()
        } else {
            Ok(())
        };
        self.captures.clear();
        self.sink.take();
        result
    }
}
impl Drop for AudioRun {
    fn drop(&mut self) {
        let _ = self.stop();
    }
}

/// The receiver is protected only to meet Bevy's Sync resource requirement.
/// No worker mutates GUI state. Dropping a pending job cancels and joins it,
/// so quitting mid-prepare cannot orphan capture or loopback subprocesses.
struct Job<T> {
    receiver: Mutex<mpsc::Receiver<T>>,
    worker: Option<JoinHandle<()>>,
    cancel: Arc<AtomicBool>,
}
impl<T: Send + 'static> Job<T> {
    fn spawn(work: impl FnOnce(&AtomicBool) -> T + Send + 'static) -> Result<Self, String> {
        let (cancel, worker_cancel) = {
            let c = Arc::new(AtomicBool::new(false));
            (c.clone(), c)
        };
        let (tx, rx) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("recording-setup".into())
            .spawn(move || {
                let _ = tx.send(work(&worker_cancel));
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            receiver: Mutex::new(rx),
            worker: Some(worker),
            cancel,
        })
    }
    fn poll(&self) -> Result<Option<T>, String> {
        match self.receiver.lock().unwrap().try_recv() {
            Ok(v) => Ok(Some(v)),
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("Recording worker exited unexpectedly".into())
            }
        }
    }
    fn cancel(&self) {
        self.cancel.store(true, Ordering::Release);
    }
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Acquire)
    }
}
impl<T> Drop for Job<T> {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}

type SourceList = Result<(Vec<PlaybackChoice>, Vec<Device>), String>;
#[derive(Resource, Default)]
pub(crate) struct RecordingUi {
    pub legacy: bool,
    playback: Vec<PlaybackChoice>,
    mics: Vec<Device>,
    selected: Option<StreamSelector>,
    mic: Option<Device>,
    discovery: Option<Job<SourceList>>,
    preparing: Option<Job<Result<AudioRun, String>>>,
    stopping: Option<Job<Result<(), String>>>,
    run: Option<AudioRun>,
    message: String,
    last_route_status: Option<RoutingStatus>,
}
impl RecordingUi {
    pub(crate) fn new(legacy: bool) -> Self {
        Self {
            legacy,
            ..Default::default()
        }
    }
    fn busy(&self) -> bool {
        self.preparing.is_some() || self.stopping.is_some()
    }
    fn refresh_sources(&mut self) {
        if self.busy() || self.run.is_some() || self.discovery.is_some() {
            return;
        }
        match Job::spawn(|_| recording::recording_sources()) {
            Ok(job) => {
                self.discovery = Some(job);
                self.message = "Refreshing active playback and microphone choices...".into();
            }
            Err(e) => self.message = e,
        }
    }
    fn prepare(&mut self, options: &Options) {
        if options.demo
            || self.legacy
            || self.busy()
            || self.run.is_some()
            || self.discovery.is_some()
        {
            return;
        }
        let Some(selection) = self.selected.clone() else {
            self.message = "Choose the active ChatGPT playback stream first.".into();
            return;
        };
        let Some(mic) = self.mic.clone() else {
            self.message = "Choose your microphone first.".into();
            return;
        };
        if !self
            .playback
            .iter()
            .any(|c| c.selector == selection && c.count == 1)
        {
            self.message =
                "Selected playback is ambiguous or missing; refresh and choose another entry."
                    .into();
            return;
        }
        let options = options.clone();
        match Job::spawn(move |cancel| AudioRun::prepare(&options, &selection, &mic, cancel)) {
            Ok(job) => {
                self.preparing = Some(job);
                self.message = "Preparing dedicated output and two capture channels...".into();
            }
            Err(e) => self.message = e,
        }
    }
    fn stop(&mut self, session: &mut Session) {
        if let Some(job) = self.preparing.as_ref() {
            job.cancel();
            self.message = "Cancelling preparation...".into();
            return;
        }
        if let Some(mut run) = self.run.take() {
            session.readers.clear();
            session.managed_chat_ready = false;
            match Job::spawn(move |_| run.stop()) {
                Ok(job) => {
                    self.stopping = Some(job);
                    self.message = "Stopping capture and restoring playback...".into();
                }
                Err(e) => {
                    self.message = e;
                }
            }
        }
    }
}

#[derive(Component)]
pub(crate) struct Panel;
#[derive(Component)]
pub(crate) struct RecordingBody;
#[derive(Component)]
pub(crate) struct PlaybackLabel;
#[derive(Component)]
pub(crate) struct MicLabel;
#[derive(Component)]
pub(crate) struct Summary;
#[derive(Component)]
pub(crate) struct Meters;
#[derive(Component, Clone, Copy)]
pub(crate) enum Action {
    Refresh,
    NextPlayback,
    NextMic,
    Prepare,
    Stop,
    Close,
}
fn label(value: &str, size: f32) -> impl Bundle {
    (
        Text::new(value),
        TextFont::from_font_size(size),
        TextColor(Color::srgb_u8(231, 238, 242)),
    )
}
fn button(action: Action, value: &str, row: &mut ChildSpawnerCommands, shorts: bool) {
    row.spawn((
        Button,
        action,
        Node {
            padding: UiRect::axes(
                px(if shorts { 8 } else { 12 }),
                px(if shorts { 7 } else { 9 }),
            ),
            ..default()
        },
        BackgroundColor(Color::srgb_u8(48, 69, 86)),
    ))
    .with_children(|b| {
        b.spawn(label(value, if shorts { 14.0 } else { 16.0 }));
    });
}
pub(crate) fn setup(mut commands: Commands, session: Res<Session>) {
    let shorts = session.options.shorts;
    let narrow = shorts && session.options.shorts_width <= 420;
    use crate::window_size::PortraitHeight;
    let fs = |classic: f32| {
        if shorts {
            (classic - 1.0).max(12.0)
        } else {
            classic
        }
    };
    let wrap = || {
        TextLayout::linebreak(if shorts {
            bevy::text::LineBreak::WordOrCharacter
        } else {
            bevy::text::LineBreak::WordBoundary
        })
    };
    let row = || Node {
        column_gap: px(10),
        row_gap: if shorts { px(7) } else { px(0) },
        height: if shorts { Val::Auto } else { px(38) },
        min_height: if shorts { px(34) } else { Val::Auto },
        flex_wrap: if shorts {
            FlexWrap::Wrap
        } else {
            FlexWrap::NoWrap
        },
        flex_shrink: 0.0,
        ..default()
    };
    commands.spawn((
        Panel, GlobalZIndex(11),
        Node { display:Display::None,position_type:PositionType::Absolute,top:px(0),bottom:px(0),left:px(0),right:px(0),align_items:AlignItems::Center,justify_content:JustifyContent::Center,..default() },
        BackgroundColor(Color::srgba(0.01,0.02,0.03,0.90)),
    )).with_children(|root| {
        root.spawn((
            RecordingBody,
            Node { width:px(800),max_width:percent(96),max_height:percent(96),overflow:Overflow::scroll_y(),padding:UiRect::all(px(if shorts {14} else {20})),flex_direction:FlexDirection::Column,row_gap:px(7),..default() },
            BackgroundColor(Color::srgb_u8(30,45,59)),
        )).with_children(|panel| {
            panel.spawn((label("RECORDING SETUP",fs(25.0)),wrap(),Node {height:px(35),flex_shrink:0.0,..default()}));
            panel.spawn((label("Start voice output in ChatGPT (Firefox or the desktop app), then refresh and select its exact active stream.",fs(14.0)),wrap(),PortraitHeight::min_height(40.0,64.0),Node{min_height:px(if narrow {64} else {40}),flex_shrink:0.0,..default()}));
            panel.spawn(row()).with_children(|r|button(Action::Refresh,"Refresh sources",r,shorts));
            panel.spawn((label("Jati / ChatGPT playback",fs(17.0)),wrap(),Node{height:px(24),flex_shrink:0.0,..default()}));
            panel.spawn((PlaybackLabel,label("Not selected",fs(16.0)),wrap(),Node{min_height:px(28),flex_shrink:0.0,..default()}));
            panel.spawn(row()).with_children(|r|button(Action::NextPlayback,"Choose next playback stream",r,shorts));
            panel.spawn((label("Oli / microphone",fs(17.0)),wrap(),Node{height:px(24),flex_shrink:0.0,..default()}));
            panel.spawn((MicLabel,label("Not selected",fs(16.0)),wrap(),Node{min_height:px(28),flex_shrink:0.0,..default()}));
            panel.spawn(row()).with_children(|r|button(Action::NextMic,"Choose next microphone",r,shorts));
            panel.spawn((Summary,label("Not prepared",fs(16.0)),wrap(),PortraitHeight::min_height(34.0,48.0),Node{min_height:px(if narrow {48} else {34}),flex_shrink:0.0,..default()}));
            panel.spawn((Meters,label("",fs(15.0)),wrap(),PortraitHeight::height(48.0,72.0),Node{height:px(if narrow {72} else {48}),flex_shrink:0.0,..default()}));
            panel.spawn(Node { height: if shorts { Val::Auto } else { px(40) }, ..row() }).with_children(|r|{
                button(Action::Prepare,"Prepare recording",r,shorts);button(Action::Stop,"Stop / Cancel",r,shorts);button(Action::Close,"Close (F3)",r,shorts);
            });
            panel.spawn((label("Prepare starts local meters and routing only. Once both channels are live, close this panel, hide diagnostics (H), and start/stop recording yourself in OBS. Match the microphone selected here in OBS.",fs(13.0)),wrap(),PortraitHeight::min_height(48.0,84.0),Node{min_height:px(if narrow {84} else {48}),flex_shrink:0.0,..default()}));
        });
    });
}

/// Scroll only the visible recording panel; settings handles its own scroll.
pub(crate) fn scroll(
    menu: Res<Menu>,
    mut wheel: MessageReader<MouseWheel>,
    mut bodies: Query<(&mut ScrollPosition, &ComputedNode), With<RecordingBody>>,
) {
    let delta: f32 = wheel
        .read()
        .map(|event| {
            -event.y
                * if event.unit == MouseScrollUnit::Line {
                    36.0
                } else {
                    1.0
                }
        })
        .sum();
    for (mut position, node) in &mut bodies {
        let max = ((node.content_size().y - node.size().y) * node.inverse_scale_factor()).max(0.0);
        let next = if menu.recording_open {
            (position.y + delta).clamp(0.0, max)
        } else {
            0.0
        };
        if position.y != next {
            position.y = next;
        }
    }
}

fn cycle<T: Clone + PartialEq>(values: &[T], current: Option<&T>) -> Option<T> {
    if values.is_empty() {
        None
    } else {
        Some(
            values[current
                .and_then(|c| values.iter().position(|v| v == c))
                .map_or(0, |i| (i + 1) % values.len())]
            .clone(),
        )
    }
}
type RecordingActions<'w, 's> =
    Query<'w, 's, (&'static Interaction, &'static Action), (Changed<Interaction>, With<Button>)>;
pub(crate) fn interact(
    mut menu: ResMut<Menu>,
    mut ui: ResMut<RecordingUi>,
    mut session: ResMut<Session>,
    actions: RecordingActions,
) {
    if !menu.recording_open {
        return;
    }
    for (state, action) in &actions {
        if *state != Interaction::Pressed {
            continue;
        }
        match action {
            Action::Close => menu.recording_open = false,
            Action::Refresh if !session.options.demo && !ui.legacy => ui.refresh_sources(),
            Action::NextPlayback
                if !ui.busy() && ui.run.is_none() && !session.options.demo && !ui.legacy =>
            {
                let selectors: Vec<_> = ui.playback.iter().map(|c| c.selector.clone()).collect();
                ui.selected = cycle(&selectors, ui.selected.as_ref());
            }
            Action::NextMic
                if !ui.busy() && ui.run.is_none() && !session.options.demo && !ui.legacy =>
            {
                ui.mic = cycle(&ui.mics, ui.mic.as_ref());
            }
            Action::Prepare => ui.prepare(&session.options),
            Action::Stop => ui.stop(&mut session),
            _ => {}
        }
    }
}
pub(crate) fn poll(mut ui: ResMut<RecordingUi>, mut session: ResMut<Session>) {
    let discovered = ui.discovery.as_ref().map(|j| j.poll());
    match discovered {
        Some(Ok(Some(Ok((playback, mics))))) => {
            ui.discovery = None;
            if !playback
                .iter()
                .any(|c| Some(&c.selector) == ui.selected.as_ref())
            {
                ui.selected = None;
            }
            if !mics.iter().any(|m| Some(m) == ui.mic.as_ref()) {
                ui.mic = None;
            }
            ui.playback = playback;
            ui.mics = mics;
            ui.message = if ui.playback.is_empty() {
                "No active audio stream found. Play ChatGPT's voice, then refresh.".into()
            } else {
                "Choose both sources explicitly before preparing.".into()
            };
        }
        Some(Ok(Some(Err(e)))) | Some(Err(e)) => {
            ui.discovery = None;
            ui.playback.clear();
            ui.mics.clear();
            ui.selected = None;
            ui.mic = None;
            ui.message = e;
        }
        _ => {}
    }
    let prepared = ui.preparing.as_ref().map(|j| (j.cancelled(), j.poll()));
    match prepared {
        Some((cancelled, Ok(Some(Ok(run))))) => {
            ui.preparing = None;
            if cancelled {
                drop(run);
                ui.message = "Preparation cancelled.".into();
            } else {
                session.readers = run.readers(&session.options);
                session.active_formant_scales = run.formant_scales;
                ui.run = Some(run);
                ui.message.clear();
            }
        }
        Some((_, Ok(Some(Err(e))))) | Some((_, Err(e))) => {
            ui.preparing = None;
            ui.message = e;
        }
        _ => {}
    }
    let stopped = ui.stopping.as_ref().map(|j| j.poll());
    match stopped {
        Some(Ok(Some(result))) => {
            ui.stopping = None;
            ui.message = result
                .err()
                .unwrap_or("Stopped; capture and managed routing released.".into());
        }
        Some(Err(e)) => {
            ui.stopping = None;
            ui.message = e;
        }
        _ => {}
    }
    if !ui.legacy {
        let status = ui.run.as_ref().map(AudioRun::status);
        let ready = status.as_ref() == Some(&RoutingStatus::Routed);
        if ready
            && !session.managed_chat_ready
            && let Some(reader) = session.readers.first()
        {
            reader.signal.clear_history();
        }
        session.managed_chat_ready = ready;
        if ui.last_route_status != status {
            if let Some(s) = &status {
                eprintln!("Managed recording route: {s:?}");
            }
            ui.last_route_status = status;
        }
    }
}
fn update_text<M: Component>(q: &mut Query<&mut Text, With<M>>, value: &str) {
    for mut t in q.iter_mut() {
        if t.0 != value {
            t.0 = value.into();
        }
    }
}
// All text query filters are disjoint by marker and explicit Without constraints.
#[expect(
    clippy::type_complexity,
    reason = "Bevy ParamSet keeps each UI label query disjoint"
)]
pub(crate) fn refresh(
    menu: Res<Menu>,
    ui: Res<RecordingUi>,
    session: Res<Session>,
    mut panels: Query<&mut Node, With<Panel>>,
    mut buttons: Query<(&Action, &Interaction, &mut BackgroundColor)>,
    mut texts: ParamSet<(
        Query<&mut Text, With<PlaybackLabel>>,
        Query<&mut Text, With<MicLabel>>,
        Query<&mut Text, With<Summary>>,
        Query<&mut Text, With<Meters>>,
    )>,
) {
    for mut n in &mut panels {
        n.display = if menu.recording_open {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !menu.recording_open {
        return;
    }
    let can_choose = !session.options.demo
        && !ui.legacy
        && !ui.busy()
        && ui.run.is_none()
        && ui.discovery.is_none();
    let unique = ui
        .selected
        .as_ref()
        .is_some_and(|s| ui.playback.iter().any(|c| &c.selector == s && c.count == 1));
    for (action, interaction, mut color) in &mut buttons {
        let enabled = match action {
            Action::Refresh => can_choose,
            Action::NextPlayback => can_choose && !ui.playback.is_empty(),
            Action::NextMic => can_choose && !ui.mics.is_empty(),
            Action::Prepare => can_choose && unique && ui.mic.is_some(),
            Action::Stop => ui.preparing.is_some() || ui.run.is_some(),
            Action::Close => true,
        };
        let next = if !enabled {
            Color::srgb_u8(36, 48, 59)
        } else if *interaction == Interaction::Hovered {
            Color::srgb_u8(65, 87, 105)
        } else if matches!(action, Action::Prepare) {
            Color::srgb_u8(38, 101, 84)
        } else {
            Color::srgb_u8(48, 69, 86)
        };
        if color.0 != next {
            color.0 = next;
        }
    }
    let playback = ui.selected.as_ref().map_or(
        format!("Not selected ({} available)", ui.playback.len()),
        |s| {
            let count = ui
                .playback
                .iter()
                .find(|c| &c.selector == s)
                .map_or(0, |c| c.count);
            format!(
                "{} ({}) | {}{} - {} of {} choices",
                s.application,
                s.process_binary.as_deref().unwrap_or("binary not reported"),
                s.title,
                if count != 1 { " [AMBIGUOUS]" } else { "" },
                ui.playback
                    .iter()
                    .position(|c| &c.selector == s)
                    .map_or(0, |i| i + 1),
                ui.playback.len()
            )
        },
    );
    let mic = ui
        .mic
        .as_ref()
        .map_or(format!("Not selected ({} available)", ui.mics.len()), |m| {
            format!(
                "{} | {} - {} of {} choices",
                m.description,
                m.name,
                ui.mics.iter().position(|d| d == m).map_or(0, |i| i + 1),
                ui.mics.len()
            )
        });
    let status = if session.options.demo {
        "Demo: no audio capture or routing. Restart without --demo to prepare recording.".into()
    } else if ui.legacy {
        "Legacy CLI capture active. Quit/restart without audio source flags for managed recording."
            .into()
    } else if let Some(run) = &ui.run {
        match run.status() {
            RoutingStatus::Waiting => "Prepared; waiting for selected ChatGPT stream".into(),
            RoutingStatus::Routed => {
                if session.statuses.iter().all(|s| s.starts_with("live")) {
                    "Both capture channels live. Check each meter independently before OBS recording.".into()
                } else {
                    "Selected playback routed; wait/check the capture statuses below before recording.".into()
                }
            }
            RoutingStatus::Ambiguous => {
                "Ambiguous playback stream; stop/reselect or wait for only one matching stream."
                    .into()
            }
            RoutingStatus::ManuallyChanged => {
                "Playback moved manually; stop and prepare again if desired.".into()
            }
            RoutingStatus::Error(e) => format!("Routing problem: {e}"),
        }
    } else if ui.message.is_empty() {
        "Not prepared. No audio capture active.".into()
    } else {
        ui.message.clone()
    };
    let meters = format!(
        "Jati  RMS {:.3}   {}\nOli   RMS {:.3}   {}",
        session.levels[0], session.statuses[0], session.levels[1], session.statuses[1]
    );
    update_text(&mut texts.p0(), &playback);
    update_text(&mut texts.p1(), &mic);
    update_text(&mut texts.p2(), &status);
    update_text(&mut texts.p3(), &meters);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn demo_and_missing_selection_cannot_start_prepare() {
        use clap::Parser;
        let demo = Options::parse_from(["slofox", "--demo"]);
        let mut ui = RecordingUi::new(false);
        ui.prepare(&demo);
        assert!(ui.preparing.is_none());
        let idle = Options::parse_from(["slofox"]);
        ui.prepare(&idle);
        assert!(ui.preparing.is_none());
        assert!(ui.message.contains("Choose the active"));
        ui.selected = Some(StreamSelector {
            application: "fixture".into(),
            title: "fixture".into(),
            process_binary: None,
        });
        ui.prepare(&idle);
        assert!(ui.preparing.is_none());
        assert!(ui.message.contains("Choose your microphone"));
    }
    #[test]
    fn no_implicit_pick() {
        assert_eq!(cycle::<i32>(&[], None), None);
        assert_eq!(cycle(&[1, 2], None), Some(1));
        assert_eq!(cycle(&[1, 2], Some(&1)), Some(2));
        assert_eq!(cycle(&[1, 2], Some(&2)), Some(1));
    }
}
