mod live_window;
mod recording_ui;
mod settings;
mod studio;
mod tuning;
mod window_size;

use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

use bevy::{
    app::AppExit,
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    render::view::screenshot::{Screenshot, save_to_disk},
    window::WindowResolution,
    winit::WinitSettings,
};
use clap::{CommandFactory, FromArgMatches, parser::ValueSource};
use slofox::{
    audio::{self, Capture, Envelope, Features, Reader, ShapeSource, SpeechPose},
    config::{MouthMode, Options, StudioLayout},
    formants::Formants,
    routing::{self, TabRouter},
};
use studio::{AnimatedPart, ArmBounds, Host, PartKind, StudioCamera, UpperLipContour};

#[derive(Resource)]
struct Session {
    options: Options,
    live_window: live_window::LiveWindow,
    layout: studio::demo_set::LayoutMotion,
    shorts_director: studio::shorts::Director,
    readers: Vec<Reader>,
    envelopes: [Envelope; 2],
    poses: [SpeechPose; 2],
    levels: [f32; 2],
    statuses: [String; 2],
    started: Instant,
    overlay: bool,
    screenshot_taken: bool,
    managed_chat_ready: bool,
    active_formant_scales: [f32; 2],
    cartoon_status: studio::cartoon::Status,
    art_status: studio::cartoon::Status,
}

impl Session {
    fn layout_available(&self) -> bool {
        self.options.cartoon_art
            && self.options.layered_avatars
            && matches!(
                self.art_status,
                studio::cartoon::Status::Ready | studio::cartoon::Status::Loading
            )
            && !self.options.demo_setup_preview
    }

    fn layout_label(&self) -> &'static str {
        if self.options.demo_setup_preview {
            return "Demo preview";
        }
        if !self.layout_available() {
            return "Talk (Demo unavailable)";
        }
        match (self.options.studio_layout, self.art_status) {
            (StudioLayout::Talk, studio::cartoon::Status::Loading) => "Talk (loading artwork)",
            (StudioLayout::Demo, studio::cartoon::Status::Loading) => "Demo (waiting for artwork)",
            (StudioLayout::Talk, _) => "Talk",
            (StudioLayout::Demo, _) => "Demo",
        }
    }

    fn toggle_layout(&mut self) {
        if self.layout_available() {
            self.options.studio_layout = match self.options.studio_layout {
                StudioLayout::Talk => StudioLayout::Demo,
                StudioLayout::Demo => StudioLayout::Talk,
            };
            info!("Studio layout requested: {}", self.layout_label());
        } else {
            warn!(
                "Studio layout switch unavailable: cartoon_art={}, layered_avatars={}, artwork={:?}, static_preview={}",
                self.options.cartoon_art,
                self.options.layered_avatars,
                self.art_status,
                self.options.demo_setup_preview
            );
        }
    }
}

#[derive(Component)]
struct DiagnosticsOverlay;

fn legacy_audio_args(matches: &clap::ArgMatches) -> bool {
    [
        "browser",
        "microphone",
        "route_browser_tab",
        "browser_application",
    ]
    .iter()
    .any(|key| matches.value_source(key) == Some(ValueSource::CommandLine))
}

fn main() -> ExitCode {
    let matches = Options::command().get_matches();
    let mut options = Options::from_arg_matches(&matches).unwrap_or_else(|e| e.exit());
    let legacy = legacy_audio_args(&matches);
    // List devices and explicit CLI automation have unchanged command semantics.
    if !options.list_devices
        && !options.demo
        && !legacy
        && let Err(error) = tuning::load_defaults(&matches, &mut options)
    {
        eprintln!("Saved tuning ignored: {error}");
    }
    let mut captures = Vec::new();
    let mut readers = Vec::new();
    let mut router = None;
    if options.list_devices || (!options.demo && legacy) {
        if !cfg!(target_os = "linux") {
            eprintln!("Live audio currently uses Linux PipeWire. Use --demo on other platforms.");
            return ExitCode::FAILURE;
        }
        let devices = match audio::devices() {
            Ok(devices) => devices,
            Err(error) => {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        };
        if options.list_devices {
            for device in devices {
                println!(
                    "{} | {} | {} | {}",
                    if device.is_sink { "output" } else { "input " },
                    device.serial,
                    device.name,
                    device.description
                );
            }
            match routing::graph().and_then(|graph| routing::streams(&graph)) {
                Ok(streams) => {
                    for stream in streams {
                        println!("stream | {} | {}", stream.application, stream.title);
                    }
                }
                Err(error) => eprintln!("{error}"),
            }
            return ExitCode::SUCCESS;
        }
        for (target, sink, label, delay) in [
            (&options.browser, true, "Browser", options.browser_delay_ms),
            (
                &options.microphone,
                false,
                "Microphone",
                options.microphone_delay_ms,
            ),
        ] {
            if let Err(error) = audio::validate_target(&devices, target, sink) {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
            let capture = match Capture::start_with_analysis(
                target,
                sink,
                label,
                options.audio_diagnostics,
                if sink {
                    options.browser_formant_scale
                } else {
                    options.microphone_formant_scale
                },
            ) {
                Ok(capture) => capture,
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
            };
            readers.push(Reader::new(capture.signal.clone(), delay));
            captures.push(capture);
        }
        if let Some(title) = &options.route_browser_tab {
            router = match TabRouter::start(
                options.browser_application.clone(),
                title.clone(),
                options.browser.clone(),
            ) {
                Ok(router) => Some(router),
                Err(error) => {
                    eprintln!("{error}");
                    return ExitCode::FAILURE;
                }
            };
        }
    }
    let defaults = slofox::signs::StudioSigns::default();
    let signs = slofox::signs::StudioSigns {
        subtitle: options.subtitle.clone(),
        date: options.calendar_date.unwrap_or(defaults.date),
        time: options.calendar_time.unwrap_or(defaults.time),
    };
    if let Err(error) = signs.utc_datetime() {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    let cartoon_models = if options.layered_avatars && options.cartoon_avatars {
        // Explicit local GLB startup may switch back to the current bundled
        // layered artwork through F2, never apply its masks to custom art.
        studio::cartoon::ModelFiles::discover(None).with_bundled_art()
    } else if options.layered_avatars {
        studio::cartoon::ModelFiles::bundled_art_only()
    } else {
        studio::cartoon::ModelFiles::discover(options.cartoon_model_dir.as_deref())
    };
    let cartoon_status = cartoon_models.status();
    let art_status = cartoon_models.art_status();
    if options.cartoon_avatars && cartoon_status == studio::cartoon::Status::Unavailable {
        eprintln!("Cartoon avatars unavailable; using classic studio hosts.");
    }
    if options.cartoon_art && art_status == studio::cartoon::Status::Unavailable {
        eprintln!("Artwork avatars unavailable; using classic studio hosts.");
    }
    let present_mode = artwork_present_mode(options.cartoon_art);
    let session = Session {
        overlay: !options.clean,
        active_formant_scales: [
            options.browser_formant_scale,
            options.microphone_formant_scale,
        ],
        layout: studio::demo_set::LayoutMotion::default(),
        shorts_director: Default::default(),
        options,
        live_window: Default::default(),
        readers,
        envelopes: Default::default(),
        poses: Default::default(),
        levels: [0.0; 2],
        statuses: Default::default(),
        started: Instant::now(),
        screenshot_taken: false,
        managed_chat_ready: legacy,
        cartoon_status,
        art_status,
    };
    let shorts_width = if session.options.shorts {
        session.options.shorts_width
    } else {
        1280
    };
    let shorts_height = if session.options.shorts {
        shorts_width / 9 * 16
    } else {
        720
    };
    let shorts = session.options.shorts;
    let exit = App::new()
        .insert_resource(ClearColor(Color::srgb_u8(21, 31, 49)))
        .insert_resource(session)
        .insert_resource(cartoon_models)
        .init_resource::<settings::Menu>()
        .init_resource::<live_window::DemoMedia>()
        .insert_resource(recording_ui::RecordingUi::new(legacy))
        .insert_resource(signs)
        .insert_resource(WinitSettings::continuous())
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: if shorts {
                        "Slofox — Shorts Studio"
                    } else {
                        "Slofox — Talk Show Studio"
                    }
                    .into(),
                    resolution: WindowResolution::new(shorts_width, shorts_height)
                        .with_scale_factor_override(1.0),
                    resizable: !shorts,
                    present_mode,
                    ..default()
                }),
                ..default()
            }),
        )
        .add_plugins(studio::art::register_bundled_art)
        .add_plugins(MaterialPlugin::<studio::art::ArtMaterial>::default())
        .add_plugins(studio::cartoon::register_local_assets)
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_observer(studio::cartoon::bind_rig)
        .add_systems(PostStartup, studio::shorts::assign_host_layers)
        .add_systems(First, pace_frames)
        .add_systems(
            Startup,
            (
                studio::setup,
                setup_overlay,
                settings::setup,
                recording_ui::setup,
            ),
        )
        .add_systems(
            Update,
            (
                (
                    controls,
                    window_size::controls,
                    window_size::responsive_menu_heights,
                    settings::interact,
                    settings::scroll_menu,
                    recording_ui::interact,
                    recording_ui::scroll,
                    recording_ui::poll,
                    settings::refresh,
                    studio::refresh_signs,
                    studio::shorts::update_moon,
                    studio::refresh_theme,
                    update_audio,
                    recording_ui::refresh,
                )
                    .chain(),
                (
                    studio::demo_set::advance,
                    studio::shorts::advance,
                    animate_hosts,
                    animate_parts,
                    studio::cartoon::animate,
                    studio::cartoon::refresh,
                    move_camera,
                    update_present_mode,
                    studio::art::update,
                    studio::demo_set::update,
                    live_window::update_media,
                    studio::demo_set::update_screen,
                    studio::shorts::update_drinks,
                    studio::shorts::update,
                    studio::shorts::update_screen,
                    overlay,
                    finish,
                )
                    .chain(),
            )
                .chain(),
        )
        .run();
    drop(router);
    drop(captures);
    match exit {
        AppExit::Success => ExitCode::SUCCESS,
        AppExit::Error(code) => ExitCode::from(code.get()),
    }
}

fn setup_overlay(mut commands: Commands, mut session: ResMut<Session>) {
    session.started = Instant::now();
    let shorts = session.options.shorts;
    commands.spawn((
        DiagnosticsOverlay,
        Text::new(""),
        TextLayout::linebreak(if shorts {
            bevy::text::LineBreak::WordOrCharacter
        } else {
            bevy::text::LineBreak::WordBoundary
        }),
        TextFont::from_font_size(if shorts { 12.0 } else { 15.0 }),
        TextColor(Color::srgb_u8(221, 231, 234)),
        BackgroundColor(Color::srgba(0.03, 0.06, 0.09, 0.9)),
        Node {
            position_type: PositionType::Absolute,
            left: px(if shorts { 9 } else { 16 }),
            bottom: px(if shorts { 9 } else { 16 }),
            max_width: if shorts { percent(95) } else { Val::Auto },
            padding: UiRect::all(px(if shorts { 6 } else { 12 })),
            ..default()
        },
    ));
}

fn artwork_present_mode(active: bool) -> bevy::window::PresentMode {
    if active {
        bevy::window::PresentMode::AutoVsync
    } else {
        bevy::window::PresentMode::AutoNoVsync
    }
}
fn update_present_mode(
    session: Res<Session>,
    mut windows: Query<&mut Window, With<bevy::window::PrimaryWindow>>,
) {
    let desired = artwork_present_mode(session.options.cartoon_art);
    if let Ok(mut window) = windows.single_mut()
        && window.present_mode != desired
    {
        window.present_mode = desired;
    }
}

fn pace_frames(session: Res<Session>, mut previous: Local<Option<Instant>>) {
    let interval = Duration::from_secs_f64(1.0 / session.options.fps as f64);
    if let Some(previous) = *previous
        && let Some(remaining) = interval.checked_sub(previous.elapsed())
    {
        std::thread::sleep(remaining);
    }
    *previous = Some(Instant::now());
}

fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<Session>,
    menu: Res<settings::Menu>,
    mut exit: MessageWriter<AppExit>,
) {
    // F4 is a dedicated layout key, not text input. It must work even
    // while the recording/settings menu is open or artwork is loading.
    if keys.just_pressed(KeyCode::F4) {
        session.toggle_layout();
    }
    if session.options.shorts && keys.just_pressed(KeyCode::F7) {
        session.options.shorts_drinks = !session.options.shorts_drinks;
        info!("Shorts lavender tonic: {}", session.options.shorts_drinks);
    }
    if menu.open || menu.recording_open {
        return;
    }
    if session.options.shorts && keys.just_pressed(KeyCode::KeyT) && !keys.just_pressed(KeyCode::F7)
    {
        session.options.shorts_drinks = !session.options.shorts_drinks;
        info!("Shorts lavender tonic: {}", session.options.shorts_drinks);
    }
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
    }
    // Alternate key for keyboards whose F4 generates a media function.
    if keys.just_pressed(KeyCode::KeyD) && !keys.just_pressed(KeyCode::F4) {
        session.toggle_layout();
    }
    if keys.just_pressed(KeyCode::KeyH) {
        session.overlay = !session.overlay;
    }
}

fn update_audio(time: Res<Time>, mut session: ResMut<Session>) {
    let now = Instant::now();
    let elapsed = now.duration_since(session.started).as_secs_f32();
    for index in 0..2 {
        let mut features = if session.options.demo {
            session.statuses[index] = "demo (no audio capture)".into();
            let voice_time = if session.options.demo_overlap && index == 1 {
                elapsed + 6.1
            } else {
                elapsed
            };
            let shape_time = if session.options.demo_overlap && index == 1 {
                elapsed + 0.65
            } else {
                elapsed
            };
            let (first, second) = match (shape_time * 1.5) as usize % 3 {
                0 => (800.0, 1200.0),
                1 => (300.0, 2400.0),
                _ => (350.0, 850.0),
            };
            Features {
                rms: if session.options.shorts && !session.options.demo_overlap {
                    studio::shorts::demo_level(elapsed, index)
                } else {
                    audio::demo_level(voice_time, index)
                },
                formants: Some(Formants { first, second }),
                spectral: None,
            }
        } else if index == 0 && !session.managed_chat_ready && !session.readers.is_empty() {
            session.statuses[index] = "waiting for selected playback route".into();
            Features::default()
        } else if let Some(reader) = session.readers.get_mut(index) {
            let status = reader.signal.status(now);
            let features = reader.features(now);
            session.statuses[index] = status;
            features
        } else {
            session.statuses[index] = "not prepared (F3)".into();
            Features::default()
        };
        let gain = if index == 0 {
            session.options.browser_gain
        } else {
            session.options.microphone_gain
        };
        // The analyzer's scale is fixed for the lifetime of a capture. Keep
        // mouth mapping on the same captured configuration until next Prepare.
        let scale = if session.options.demo {
            [
                session.options.browser_formant_scale,
                session.options.microphone_formant_scale,
            ][index]
        } else {
            session.active_formant_scales[index]
        };
        let threshold = session.options.input_threshold(index);
        if session.options.mouth_mode == MouthMode::Volume {
            features.formants = None;
            features.spectral = None;
        } else if features.rms > threshold {
            let description = features.selected_shape(scale).map_or_else(
                || "volume fallback".to_owned(),
                |(shape, source)| {
                    format!(
                        "{} ({})",
                        shape.label(),
                        match source {
                            ShapeSource::Formants => "LPC",
                            ShapeSource::Spectrum => "spectrum",
                        }
                    )
                },
            );
            session.statuses[index].push_str(&format!(" / {description}"));
        }
        session.levels[index] = features.rms;
        session.poses[index] = session.envelopes[index].update_features(
            features,
            gain,
            threshold,
            time.delta_secs(),
            scale,
        );
    }
}

fn animate_hosts(
    time: Res<Time>,
    session: Res<Session>,
    mut hosts: Query<(&Host, &mut Transform)>,
) {
    let elapsed = time.elapsed_secs();
    for (host, mut transform) in &mut hosts {
        let speech = session.poses[host.index].jaw_open;
        let (rotation, height) = studio::host_motion(elapsed, host.index, speech);
        // The illustration is a single seated body: keep its anchor and
        // posture steady rather than rocking the entire drawing in space.
        // Head turns, jaw motion and blinking remain independent.
        transform.rotation = if session.options.cartoon_art
            && session.art_status == studio::cartoon::Status::Ready
        {
            Quat::IDENTITY
        } else {
            rotation
        };
        transform.translation.y = height;
        let side = if host.index == 0 { -1.0 } else { 1.0 };
        transform.translation.x = if session.options.shorts {
            studio::shorts::host_x(host.index, session.options.shorts_gap)
        } else {
            side * (0.76 + (studio::demo_set::DEMO_HOST_X - 0.76) * session.layout.progress())
        };
    }
}

type AnimatedPartsQuery<'world, 'state> = Query<
    'world,
    'state,
    (
        &'static AnimatedPart,
        &'static mut Transform,
        Option<&'static ArmBounds>,
        &'static ChildOf,
        &'static mut Visibility,
        Option<&'static UpperLipContour>,
        Option<&'static Mesh3d>,
    ),
    Without<Host>,
>;

fn animate_parts(
    time: Res<Time>,
    session: Res<Session>,
    hosts: Query<&Transform, With<Host>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut attention: Local<[studio::HeadAttention; 2]>,
    mut gestures: Local<[studio::gestures::GestureState; 2]>,
    mut parts: AnimatedPartsQuery<'_, '_>,
) {
    let elapsed = time.elapsed_secs();
    let engagement: [f32; 2] = std::array::from_fn(|host| {
        gestures[host].update(time.delta_secs(), session.poses[host].jaw_open)
    });
    let hand_poses: [[studio::gestures::HandGesture; 2]; 2] = std::array::from_fn(|host| {
        std::array::from_fn(|hand| {
            studio::gestures::sample(
                elapsed,
                host,
                if hand == 0 { -1.0 } else { 1.0 },
                engagement[host],
            )
        })
    });
    let hands: [[[Transform; 7]; 2]; 2] = std::array::from_fn(|host| {
        std::array::from_fn(|hand| {
            studio::posed_hand_parts(if hand == 0 { -1.0 } else { 1.0 }, hand_poses[host][hand])
        })
    });
    let mut clavicles = [[Quat::IDENTITY; 2]; 2];
    for (part, mut transform, bounds, parent, _, _, _) in &mut parts {
        if let PartKind::Arm(side) = part.kind {
            *transform = part.rest;
            transform.rotation = hand_poses[part.host][usize::from(side > 0.0)].arm_rotation;
            if let Some(bounds) = bounds
                && let Ok(host) = hosts.get(parent.parent())
            {
                clavicles[part.host][usize::from(side > 0.0)] = bounds.keep_above_desk_with_hand(
                    host,
                    &mut transform,
                    &hands[part.host][usize::from(side > 0.0)],
                );
            }
        }
    }
    for (part, mut transform, _, _, mut visibility, upper_contour, mesh) in &mut parts {
        if matches!(part.kind, PartKind::Arm(_)) {
            continue;
        }
        let pose = session.poses[part.host];
        let phase = elapsed + part.host as f32 * 1.83;
        *transform = part.rest;
        match part.kind {
            PartKind::Head => {
                let yaw = attention[part.host].update(
                    time.delta_secs(),
                    elapsed,
                    part.host,
                    pose.jaw_open,
                    session.poses[1 - part.host].jaw_open,
                );
                transform.rotation = Quat::from_euler(
                    EulerRot::XYZ,
                    0.025 * (phase * 1.2).sin() + pose.jaw_open * 0.025 * (phase * 3.0).sin(),
                    yaw,
                    0.025 * (phase * 0.64).sin(),
                );
            }
            PartKind::Arm(_) => {}
            PartKind::Clavicle(side) => {
                transform.rotation = clavicles[part.host][usize::from(side > 0.0)];
            }
            PartKind::Hand(side, finger) => {
                *transform = hands[part.host][usize::from(side > 0.0)][finger];
            }
            PartKind::Eye => {
                let blink_phase = phase.rem_euclid(4.7);
                let blink = if blink_phase < 0.16 {
                    (blink_phase / 0.16 * std::f32::consts::PI).sin()
                } else {
                    0.0
                };
                transform.scale.y = 1.0 - blink * 0.94;
            }
            PartKind::Mouth => {
                *visibility = studio::oral_visibility(pose.jaw_open);
                transform.scale.y += pose.jaw_open * 0.025;
                transform.scale.x *= 1.0 - pose.lip_round * 0.45 + pose.lip_wide * 0.25;
                transform.translation.y -= pose.jaw_open * 0.014;
                transform.translation.z += pose.lip_round * 0.008;
            }
            PartKind::UpperLip => {
                transform.scale.x *= 1.0 - pose.lip_round * 0.45 + pose.lip_wide * 0.25;
                transform.scale.y *= 1.0 + pose.lip_round * 0.4;
                transform.translation.z += pose.lip_round * 0.008;
                if let (Some(contour), Some(mesh)) = (upper_contour, mesh)
                    && let Some(mut mesh) = meshes.get_mut(&mesh.0)
                {
                    contour.deform(&mut mesh, pose.jaw_open, transform.scale.y);
                }
            }
            PartKind::LowerLip => {
                transform.translation.y -= pose.jaw_open * 0.041;
                transform.scale.x *= (1.0 - pose.jaw_open * 0.1)
                    * (1.0 - pose.lip_round * 0.45 + pose.lip_wide * 0.25);
                transform.scale.y *= 1.0 + pose.lip_round * 0.4;
                transform.translation.z += pose.lip_round * 0.008;
            }
            PartKind::Teeth => {
                *visibility = studio::oral_visibility(pose.jaw_open);
                *transform = studio::teeth_pose(
                    part.host,
                    part.rest,
                    pose.jaw_open,
                    pose.lip_round,
                    pose.lip_wide,
                );
            }
        }
    }
}

fn move_camera(
    time: Res<Time>,
    session: Res<Session>,
    mut cameras: Query<&mut Transform, With<StudioCamera>>,
) {
    if session.options.shorts {
        return;
    }
    // All layouts are now framed by the one centered camera.
    let (talk_position, talk_target) = if session.options.portrait_preview {
        (Vec3::new(0.0, 2.13, 2.20), Vec3::new(0.0, 1.96, 0.0))
    } else {
        (Vec3::new(0.0, 2.32, 3.85), Vec3::new(0.0, 1.64, 0.0))
    };
    let t = if session.options.demo_setup_preview {
        1.0
    } else {
        session.layout.progress()
    };
    let f = studio::demo_set::framing(t);
    let position = talk_position.lerp(Vec3::new(0.0, 2.15, 6.10), f);
    let target = talk_target.lerp(Vec3::new(0.0, 1.60, 0.0), f);
    for mut transform in &mut cameras {
        let amount = 1.0 - (-time.delta_secs() * 1.3).exp();
        // LayoutMotion is already eased; a second lag would let the chairs
        // move out of frame before the camera catches up.
        transform.translation = if t > 0.0 {
            position
        } else {
            transform.translation.lerp(position, amount)
        };
        transform.look_at(target, Vec3::Y);
    }
}

fn overlay(
    session: Res<Session>,
    diagnostics: Res<DiagnosticsStore>,
    mut overlay: Query<(&mut Text, &mut Node), With<DiagnosticsOverlay>>,
) {
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|diagnostic| diagnostic.smoothed())
        .unwrap_or(0.0);
    for (mut text, mut node) in &mut overlay {
        node.display = if session.overlay {
            Display::Flex
        } else {
            Display::None
        };
        if session.options.shorts {
            // Diagnostics is a compact, naturally wrapping panel on narrow
            // portrait windows, not the wide Classic status line.
            text.0 = format!(
                "SLOFOX / {}  {fps:.0} fps\nJati RMS {:.3}  mouth {:3.0}%\n{}\nOli RMS {:.3}  mouth {:3.0}%\n{}\nF2 settings  F3 recording\nF4/D Talk/Demo  H panel  Esc quit\nF5/- smaller  F6/+ larger\nF7/T tonic: {}",
                session.layout_label(),
                session.levels[0],
                session.poses[0].jaw_open * 100.0,
                session.statuses[0],
                session.levels[1],
                session.poses[1].jaw_open * 100.0,
                session.statuses[1],
                if session.options.shorts_drinks {
                    "On"
                } else {
                    "Off"
                },
            );
            continue;
        }
        text.0 = format!(
            "SLOFOX  /  {}                         {fps:.0} fps\n\
             1  ChatGPT    RMS {:.3}    mouth {:3.0}%    {}\n\
             2  Microphone RMS {:.3}    mouth {:3.0}%    {}\n\
             F2  settings    F3  recording    F4 / D  Talk/Demo    H  hide panel    Esc  quit\n\
             F5 / - smaller    F6 / + larger",
            session.layout_label(),
            session.levels[0],
            session.poses[0].jaw_open * 100.0,
            session.statuses[0],
            session.levels[1],
            session.poses[1].jaw_open * 100.0,
            session.statuses[1],
        );
    }
}

fn finish(mut commands: Commands, mut session: ResMut<Session>, mut exit: MessageWriter<AppExit>) {
    let elapsed = session.started.elapsed().as_secs_f32();
    if elapsed > session.options.screenshot_after
        && !session.screenshot_taken
        && !(session.options.cartoon_avatars
            && session.cartoon_status == studio::cartoon::Status::Loading)
        && !(session.options.cartoon_art
            && !session.options.demo_setup_preview
            && session.art_status == studio::cartoon::Status::Loading)
    {
        if let Some(path) = &session.options.screenshot {
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(path.clone()));
        }
        session.screenshot_taken = true;
    }
    if session
        .options
        .seconds
        .is_some_and(|seconds| elapsed >= seconds)
    {
        exit.write(AppExit::Success);
    }
}

#[cfg(test)]
mod startup_tests {
    use super::*;
    #[test]
    fn bare_launch_and_tuning_are_idle_legacy_sources_explicit() {
        assert!(!legacy_audio_args(
            &Options::command().get_matches_from(["slofox"])
        ));
        assert!(!legacy_audio_args(&Options::command().get_matches_from([
            "slofox",
            "--browser-gain",
            "5"
        ])));
        for flag in [
            "--browser",
            "--microphone",
            "--route-browser-tab",
            "--browser-application",
        ] {
            assert!(legacy_audio_args(
                &Options::command().get_matches_from(["slofox", flag, "explicit"])
            ));
        }
    }
}
