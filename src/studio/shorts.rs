//! Dedicated vertical studio. Its camera director consumes the same raw
//! speech activity as the Classic mouth animation, but never changes audio.
use super::{Host, StudioCamera, object};
use bevy::{
    camera::{ScalingMode, Viewport, visibility::RenderLayers},
    prelude::*,
    render::view::NoIndirectDrawing,
    window::PrimaryWindow,
};
use chrono::NaiveDateTime;
use slofox::config::{ShortsView, StudioLayout};
use slofox::signs::StudioSigns;

// Enter a close-up promptly, then favour the active speaker over the
// occasional wider establishing shot. Count speaking time, not jaw motion.
const FIRST_WIDE: f32 = 0.65;
const REPEAT_WIDE: f32 = 1.8;
const CLOSEUP: f32 = 5.0;
const SILENCE_GRACE: f32 = 1.4;
const HEIGHTS: [f32; 2] = [2.78, 2.92];
// Extents of the standing silhouettes, relative to their canvas centre.
const HALF_WIDTHS: [f32; 2] = [0.44, 0.49];

#[derive(Debug)]
pub(crate) struct Director {
    speaker: Option<usize>,
    elapsed: f32,
    silence: f32,
    had_closeup: bool,
    pub view: ShortsView,
}
impl Default for Director {
    fn default() -> Self {
        Self {
            speaker: None,
            elapsed: 0.0,
            silence: 0.0,
            had_closeup: false,
            view: ShortsView::Wide,
        }
    }
}
impl Director {
    fn step(&mut self, raw: [bool; 2], dt: f32) {
        let dt = dt.max(0.0);
        let speaker = match raw {
            [true, false] => 0,
            [false, true] => 1,
            [true, true] => {
                // Both speak: leave either portrait immediately.
                *self = Self::default();
                return;
            }
            [false, false] => {
                // Hold the current view through natural word gaps. Never
                // start a new close-up or advance a periodic cut in silence.
                self.silence += dt;
                if self.silence >= SILENCE_GRACE {
                    *self = Self::default();
                }
                return;
            }
        };
        if self.speaker != Some(speaker) {
            // A different speaker must never inherit the old close-up or
            // its timing, even if the previous speaker's pause was brief.
            *self = Self::default();
            self.speaker = Some(speaker);
        }
        self.silence = 0.0;
        self.elapsed += dt;

        let duration = if self.view != ShortsView::Wide {
            CLOSEUP
        } else if self.had_closeup {
            REPEAT_WIDE
        } else {
            FIRST_WIDE
        };
        if self.elapsed >= duration {
            self.view = if self.view == ShortsView::Wide {
                self.had_closeup = true;
                if speaker == 0 {
                    ShortsView::Jati
                } else {
                    ShortsView::Oli
                }
            } else {
                ShortsView::Wide
            };
            self.elapsed = 0.0;
        }
    }
}

/// A repeatable synthetic conversation: silence, Jati with a short word
/// gap, overlap, Oli, then silence. No microphone or playback capture.
pub(crate) fn demo_level(seconds: f32, index: usize) -> f32 {
    let t = seconds.rem_euclid(26.0);
    let talking = match index {
        0 => (1.0..13.0).contains(&t) && !(5.0..5.20).contains(&t),
        1 => (11.0..23.0).contains(&t),
        _ => false,
    };
    if talking {
        0.045 + 0.070 * (t * 8.7).sin().abs()
    } else {
        0.0
    }
}

pub(crate) fn advance(time: Res<Time>, mut session: ResMut<crate::Session>) {
    if !session.options.shorts {
        return;
    }
    let previous = session.shorts_director.view;
    if session.options.studio_layout == StudioLayout::Demo {
        session.shorts_director = Director::default();
    } else {
        let raw = std::array::from_fn(|i| session.levels[i] > session.options.input_threshold(i));
        session.shorts_director.step(raw, time.delta_secs());
    }
    if previous != session.shorts_director.view {
        info!("Shorts Talk view: {:?}", session.shorts_director.view);
    }
}

pub(super) fn registration(index: usize) -> super::demo_set::Registration {
    let old = super::demo_set::Registration::host(index);
    // Head registration is measured in the original head texture space.
    // The following offsets keep the same existing animated head in place.
    let (ratio, offset, cut) = if index == 0 {
        (0.80, Vec2::new(191.0, 6.0), Vec2::new(256.0, 296.0))
    } else {
        (0.75, Vec2::new(214.0, 10.0), Vec2::new(210.0, 240.0))
    };
    super::demo_set::Registration {
        source: old.source,
        factor: old.factor * ratio,
        offset,
        height: HEIGHTS[index],
        cut,
    }
}

pub(crate) fn host_x(index: usize, gap: f32) -> f32 {
    let distance = HALF_WIDTHS[0] + HALF_WIDTHS[1] + gap;
    if index == 0 {
        -distance * 0.5
    } else {
        distance * 0.5
    }
}

fn image(bytes: &[u8]) -> Image {
    Image::from_buffer(
        bytes,
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        bevy::image::ImageSampler::linear(),
        bevy::asset::RenderAssetUsages::default(),
    )
    .expect("bundled Shorts artwork must be a PNG")
}

pub(super) fn spawn_body(
    commands: &mut Commands,
    parent: Entity,
    index: usize,
    (center, size): (Vec2, Vec2),
    meshes: &mut Assets<Mesh>,
    (images, materials): (&mut Assets<Image>, &mut Assets<StandardMaterial>),
) -> Entity {
    let (body, arm, drink_arm) = if index == 0 {
        (
            include_bytes!("../../assets/avatars/shorts/jati-standing-body.png").as_slice(),
            include_bytes!("../../assets/avatars/shorts/jati-standing-arm.png").as_slice(),
            include_bytes!("../../assets/avatars/shorts/jati-standing-drink-arm.png").as_slice(),
        )
    } else {
        (
            include_bytes!("../../assets/avatars/shorts/oli-standing-body.png").as_slice(),
            include_bytes!("../../assets/avatars/shorts/oli-standing-arm.png").as_slice(),
            include_bytes!("../../assets/avatars/shorts/oli-standing-drink-arm.png").as_slice(),
        )
    };
    let material =
        |images: &mut Assets<Image>, materials: &mut Assets<StandardMaterial>, bytes, bias| {
            materials.add(StandardMaterial {
                base_color_texture: Some(images.add(image(bytes))),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                depth_bias: bias,
                ..default()
            })
        };
    let mesh = meshes.add(Rectangle::new(size.x, size.y));
    let rear_bytes = if index == 0 {
        include_bytes!("../../assets/avatars/shorts/jati-standing-rear-hair.png").as_slice()
    } else {
        include_bytes!("../../assets/avatars/shorts/oli-standing-rear-hair.png").as_slice()
    };
    let rear_material = material(images, materials, rear_bytes, -2.0);
    let rear = object(
        commands,
        Some(parent),
        &mesh,
        &rear_material,
        Transform::from_xyz(center.x, center.y, -0.035),
    );
    commands.entity(rear).insert((
        super::art::ArtLayer,
        Name::new("Fixed genuine rear hair behind standing neck"),
    ));
    let body_material = material(images, materials, body, -1.0);
    let entity = object(
        commands,
        Some(parent),
        &mesh,
        &body_material,
        Transform::from_xyz(center.x, center.y, -0.02),
    );
    commands.entity(entity).insert((
        super::art::ArtLayer,
        Name::new("Standing torso, outer arm and legs"),
    ));
    let arm_material = material(images, materials, arm, -0.8);
    let drink_material = material(images, materials, drink_arm, -0.8);
    let arm = object(
        commands,
        Some(parent),
        &mesh,
        &arm_material,
        Transform::from_xyz(center.x, center.y, -0.019),
    );
    commands.entity(arm).insert((
        super::art::ArtLayer,
        Name::new("Independent inward arm (standing)"),
        InnerArmPose {
            rest: arm_material,
            drink: drink_material,
        },
    ));
    entity
}

/// Replace only the original arm layer's material. The host hierarchy,
/// geometry, depth, camera layers and other materials remain identical.
#[derive(Component)]
pub(crate) struct InnerArmPose {
    rest: Handle<StandardMaterial>,
    drink: Handle<StandardMaterial>,
}

fn select_arm_pose(
    enabled: bool,
    arms: &mut Query<(&InnerArmPose, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    for (poses, mut material) in arms {
        let target = if enabled { &poses.drink } else { &poses.rest };
        if &material.0 != target {
            material.0 = target.clone();
        }
    }
}

pub(crate) fn update_drinks(
    session: Res<crate::Session>,
    mut arms: Query<(&InnerArmPose, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    if session.options.shorts {
        select_arm_pose(session.options.shorts_drinks, &mut arms);
    }
}

// Full 2:3 ballroom plate, independent of both articulated avatars. It
// covers the widest allowed 9:16 two-host shot, including its floor,
// and the separately cropped single-speaker and Demo portrait shots.
const BALLROOM_HEIGHT: f32 = 4.2;
const BALLROOM_WIDTH: f32 = BALLROOM_HEIGHT * (2.0 / 3.0);
const BALLROOM_CENTER_Y: f32 = HEIGHTS[1] * 0.5;
const BALLROOM_PLATE: &[u8] = include_bytes!("../../assets/studio/shorts-ballroom-moonlight.png");

#[derive(Component)]
pub(crate) struct MoonBackdrop {
    texture: Handle<Image>,
    utc: NaiveDateTime,
}

fn ballroom_for_moment(utc: NaiveDateTime) -> Image {
    let mut plate = image(BALLROOM_PLATE);
    assert_eq!((plate.width(), plate.height()), (1024, 1536));
    let phase = super::moon::for_moment(utc);
    super::moon::shade_rgba(
        plate.data.as_mut().expect("bundled ballroom pixel data"),
        phase,
    );
    info!(
        "Shorts moon: {utc} UTC, {:.1}% illuminated",
        100.0 * phase.fraction()
    );
    plate
}

/// Date and time share the existing studio settings. Re-decode the
/// original only when the selected instant changes, not on subtitle edits
/// or every frame; all camera views retain the same texture handle.
pub(crate) fn update_moon(
    signs: Res<StudioSigns>,
    mut images: ResMut<Assets<Image>>,
    mut plates: Query<&mut MoonBackdrop>,
) {
    if !signs.is_changed() {
        return;
    }
    let Ok(utc) = signs.utc_datetime() else {
        return;
    };
    for mut plate in &mut plates {
        if plate.utc != utc
            && let Some(mut texture) = images.get_mut(&plate.texture)
        {
            *texture = ballroom_for_moment(utc);
            plate.utc = utc;
        }
    }
}

pub(super) fn setup_background(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    utc: NaiveDateTime,
) {
    // A soft contact shadow beneath each standing figure prevents the
    // silhouettes appearing to float in front of the vertical backdrop.
    let (sw, sh) = (96u32, 32u32);
    let mut shadow = Vec::with_capacity((sw * sh * 4) as usize);
    for y in 0..sh {
        for x in 0..sw {
            let nx = (x as f32 / (sw - 1) as f32) * 2.0 - 1.0;
            let ny = (y as f32 / (sh - 1) as f32) * 2.0 - 1.0;
            let d = nx * nx + ny * ny;
            let alpha = ((1.0 - d).max(0.0).powi(2) * 135.0) as u8;
            shadow.extend([18, 12, 10, alpha]);
        }
    }
    let shadow_image = Image::new(
        bevy::render::render_resource::Extent3d {
            width: sw,
            height: sh,
            depth_or_array_layers: 1,
        },
        bevy::render::render_resource::TextureDimension::D2,
        shadow,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        bevy::asset::RenderAssetUsages::default(),
    );
    let shadow_material = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(shadow_image)),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        depth_bias: -3.0,
        ..default()
    });
    for index in 0..2 {
        let mesh = meshes.add(Rectangle::new(if index == 0 { 0.67 } else { 0.85 }, 0.12));
        let shadow = object(
            commands,
            None,
            &mesh,
            &shadow_material,
            Transform::from_xyz(host_x(index, 0.06), 0.025, -0.45),
        );
        commands.entity(shadow).insert(ShortShadow(index));
    }
    let backdrop = images.add(ballroom_for_moment(utc));
    let back = materials.add(StandardMaterial {
        base_color_texture: Some(backdrop.clone()),
        unlit: true,
        ..default()
    });
    let entity = object(
        commands,
        None,
        &meshes.add(Rectangle::new(BALLROOM_WIDTH, BALLROOM_HEIGHT)),
        &back,
        Transform::from_xyz(0.0, BALLROOM_CENTER_Y, -1.0),
    );
    commands.entity(entity).insert((
        Name::new("Moonlit ballroom backdrop"),
        MoonBackdrop {
            texture: backdrop,
            utc,
        },
    ));
}

#[derive(Component)]
pub(crate) struct ShortShadow(usize);
#[derive(Component)]
pub(crate) struct ShortCamera(Option<usize>);
#[derive(Component)]
pub(crate) struct DemoPanel;
#[derive(Component)]
pub(crate) struct DemoImage;

fn orthographic(height: f32) -> Projection {
    Projection::Orthographic(OrthographicProjection {
        scaling_mode: ScalingMode::FixedVertical {
            viewport_height: height,
        },
        ..OrthographicProjection::default_3d()
    })
}

pub(super) fn setup_cameras(commands: &mut Commands) {
    commands.spawn((
        ShortCamera(None),
        StudioCamera,
        Camera3d::default(),
        orthographic(3.2),
        Camera {
            order: 0,
            ..default()
        },
        RenderLayers::from_layers(&[0, 1, 2]),
        Msaa::Off,
        NoIndirectDrawing,
        Transform::from_xyz(0.0, 1.48, 6.0).looking_at(Vec3::new(0.0, 1.48, 0.0), Vec3::Y),
    ));
    for i in 0..2 {
        commands.spawn((
            ShortCamera(Some(i)),
            Camera3d::default(),
            orthographic(1.38),
            Camera {
                order: 1 + i as isize,
                is_active: false,
                // Both portraits draw to the same full-window render
                // target. The left portrait initializes it; the right
                // portrait must load rather than clear the left half.
                clear_color: if i == 0 {
                    bevy::camera::ClearColorConfig::Default
                } else {
                    bevy::camera::ClearColorConfig::None
                },
                ..default()
            },
            RenderLayers::from_layers(&[0, i + 1]),
            Msaa::Off,
            NoIndirectDrawing,
            Transform::from_xyz(0.0, 2.4, 6.0).looking_at(Vec3::new(0.0, 2.4, 0.0), Vec3::Y),
        ));
    }
    // A window-sized UI camera keeps the existing F2/F3 panels above all
    // viewports. It also draws the aspect-fit top-half demo material.
    commands.spawn((
        Camera2d,
        Camera {
            order: 3,
            clear_color: bevy::camera::ClearColorConfig::None,
            ..default()
        },
        IsDefaultUiCamera,
        RenderLayers::none(),
        // Bevy keys intermediate view targets by the MSAA setting. All
        // four cameras must use the SAME target configuration: otherwise
        // the UI's no-clear camera loads unrelated/stale color contents
        // while the 3D cameras draw to a different intermediate texture.
        Msaa::Off,
    ));
    commands
        .spawn((
            DemoPanel,
            GlobalZIndex(-1),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(50),
                top: px(0),
                left: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb_u8(20, 27, 34)),
        ))
        .with_children(|panel| {
            panel.spawn((
                DemoImage,
                ImageNode::default(),
                Node {
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
            ));
        });
}

pub(crate) fn assign_host_layers(
    mut commands: Commands,
    session: Res<crate::Session>,
    hosts: Query<(Entity, &Host)>,
    children: Query<&Children>,
) {
    if !session.options.shorts {
        return;
    }
    for (entity, host) in &hosts {
        let mut pending = vec![entity];
        while let Some(entity) = pending.pop() {
            commands
                .entity(entity)
                .insert(RenderLayers::layer(host.index + 1));
            if let Ok(descendants) = children.get(entity) {
                pending.extend(descendants.iter());
            }
        }
    }
}

pub(crate) fn update(
    session: Res<crate::Session>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut shadows: Query<(&ShortShadow, &mut Transform), Without<ShortCamera>>,
    mut cameras: Query<(
        &ShortCamera,
        &mut Camera,
        &mut Projection,
        &mut Transform,
        &mut RenderLayers,
    )>,
) {
    if !session.options.shorts {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let size = window.physical_size();
    if size.x < 2 || size.y < 2 {
        return;
    }
    for (shadow, mut transform) in &mut shadows {
        transform.translation.x = host_x(shadow.0, session.options.shorts_gap);
    }
    let demo = session.options.studio_layout == StudioLayout::Demo;
    let shot = session
        .options
        .shorts_view
        .unwrap_or(session.shorts_director.view);
    let aspect = size.x as f32 / size.y as f32;
    let frame = |index: Option<usize>| {
        if let Some(i) = index {
            (
                host_x(i, session.options.shorts_gap) - if i == 0 { 0.045 } else { 0.015 },
                HEIGHTS[i] - 0.56,
                1.22,
                RenderLayers::from_layers(&[0, i + 1]),
            )
        } else {
            let width = 2.0 * (HALF_WIDTHS[0] + HALF_WIDTHS[1]) + session.options.shorts_gap + 0.12;
            let height = (width / aspect).max(HEIGHTS[1] + 0.20);
            (
                0.0,
                HEIGHTS[1] * 0.5,
                height,
                RenderLayers::from_layers(&[0, 1, 2]),
            )
        }
    };
    for (kind, mut camera, mut projection, mut transform, mut layers) in &mut cameras {
        let index = if let Some(index) = kind.0 {
            camera.is_active = demo;
            let left = size.x / 2;
            let top = size.y / 2;
            camera.viewport = Some(Viewport {
                physical_position: UVec2::new(if index == 0 { 0 } else { left }, top),
                physical_size: UVec2::new(
                    if index == 0 { left } else { size.x - left },
                    size.y - top,
                ),
                ..default()
            });
            Some(index)
        } else {
            camera.is_active = !demo;
            camera.viewport = None;
            match shot {
                ShortsView::Wide => None,
                ShortsView::Jati => Some(0),
                ShortsView::Oli => Some(1),
            }
        };
        let (x, y, h, r) = frame(index);
        *layers = r;
        *projection = orthographic(h);
        *transform = Transform::from_xyz(x, y, 6.0).looking_at(Vec3::new(x, y, 0.0), Vec3::Y);
    }
}

pub(crate) fn update_screen(
    session: Res<crate::Session>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut panels: Query<&mut Node, (With<DemoPanel>, Without<DemoImage>)>,
    mut content: Query<(&mut ImageNode, &mut Node), With<DemoImage>>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Option<(Option<std::path::PathBuf>, f32)>>,
) {
    if !session.options.shorts {
        return;
    }
    let demo = session.options.studio_layout == StudioLayout::Demo;
    for mut panel in &mut panels {
        panel.display = if demo { Display::Flex } else { Display::None };
    }
    if !demo {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let size = window.physical_size();
    if size.x == 0 || size.y == 0 {
        return;
    }
    let path = &session.options.demo_screen;
    if last.as_ref().is_none_or(|(p, _)| p != path) {
        let image = path
            .as_ref()
            .and_then(|p| match super::demo_set::read_screen(p) {
                Ok(image) => Some(image),
                Err(e) => {
                    warn!("Shorts demo screen: {e}");
                    None
                }
            })
            .unwrap_or_else(slofox::signs::StudioSigns::demo_preview_image);
        let aspect = image.width() as f32 / image.height().max(1) as f32;
        let handle = images.add(image);
        for (mut node, _) in &mut content {
            node.image = handle.clone();
        }
        *last = Some((path.clone(), aspect));
    }
    let aspect = last.as_ref().unwrap().1;
    let target = 2.0 * size.x as f32 / size.y as f32;
    for (_, mut node) in &mut content {
        node.width = percent(100.0 * (aspect / target).min(1.0));
        node.height = percent(100.0 * (target / aspect).min(1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run(d: &mut Director, raw: [bool; 2], seconds: f32) {
        for _ in 0..(seconds * 100.0).round() as usize {
            d.step(raw, 0.01);
        }
    }
    #[test]
    fn drink_effect_swaps_only_inner_arm_materials_and_restores_them() {
        use bevy::ecs::system::SystemState;

        let mut world = World::new();
        let mut assets = Assets::<StandardMaterial>::default();
        let mut pairs = Vec::new();
        for index in 0..2 {
            let rest = assets.add(StandardMaterial::default());
            let drink = assets.add(StandardMaterial::default());
            let transform = Transform::from_xyz(index as f32, 1.0, -0.019);
            let entity = world
                .spawn((
                    InnerArmPose {
                        rest: rest.clone(),
                        drink: drink.clone(),
                    },
                    MeshMaterial3d(rest.clone()),
                    transform,
                ))
                .id();
            pairs.push((entity, rest, drink, transform));
        }
        let untouched = assets.add(StandardMaterial::default());
        let body = world.spawn(MeshMaterial3d(untouched.clone())).id();
        let mut state =
            SystemState::<Query<(&InnerArmPose, &mut MeshMaterial3d<StandardMaterial>)>>::new(
                &mut world,
            );
        for enabled in [true, false, true, false] {
            select_arm_pose(enabled, &mut state.get_mut(&mut world).unwrap());
            for (entity, rest, drink, transform) in &pairs {
                let actual = world
                    .get::<MeshMaterial3d<StandardMaterial>>(*entity)
                    .unwrap();
                assert_eq!(&actual.0, if enabled { drink } else { rest });
                assert_eq!(world.get::<Transform>(*entity), Some(transform));
            }
            assert_eq!(
                world
                    .get::<MeshMaterial3d<StandardMaterial>>(body)
                    .unwrap()
                    .0,
                untouched
            );
        }
        for bytes in [
            include_bytes!("../../assets/avatars/shorts/jati-standing-drink-arm.png").as_slice(),
            include_bytes!("../../assets/avatars/shorts/oli-standing-drink-arm.png").as_slice(),
        ] {
            let actual = image(bytes);
            assert_eq!((actual.width(), actual.height()), (1024, 1536));
        }
    }

    #[test]
    fn moon_updates_on_calendar_change_and_restores_original_phase() {
        let start = chrono::NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        let other = chrono::NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();
        let mut app = App::new();
        app.insert_resource(StudioSigns {
            date: start,
            time: chrono::NaiveTime::from_hms_opt(12, 0, 0).unwrap(),
            ..default()
        })
        .init_resource::<Assets<Image>>()
        .add_systems(Update, update_moon);
        let start_utc = app
            .world()
            .resource::<StudioSigns>()
            .utc_datetime()
            .unwrap();
        let full = ballroom_for_moment(start_utc);
        let initial_pixels = full.data.clone();
        let handle = app.world_mut().resource_mut::<Assets<Image>>().add(full);
        let entity = app
            .world_mut()
            .spawn(MoonBackdrop {
                texture: handle.clone(),
                utc: start_utc,
            })
            .id();
        app.update();
        app.world_mut().resource_mut::<StudioSigns>().date = other;
        app.update();
        let changed = app
            .world()
            .resource::<Assets<Image>>()
            .get(&handle)
            .unwrap()
            .data
            .as_ref()
            .unwrap();
        let original = initial_pixels.as_ref().unwrap();
        assert_ne!(changed, original);
        // Pixel changes are strictly local to the moon and its halo.
        for (i, (a, b)) in changed
            .as_chunks::<4>()
            .0
            .iter()
            .zip(original.as_chunks::<4>().0.iter())
            .enumerate()
        {
            if a != b {
                let x = i % 1024;
                let y = i / 1024;
                assert!((436..=589).contains(&x) && (201..=353).contains(&y));
                assert_eq!(a[3], b[3]);
            }
        }
        let changed_pixels = changed.clone();
        app.world_mut().resource_mut::<StudioSigns>().subtitle = "An unrelated edit".into();
        app.update();
        assert_eq!(
            app.world()
                .resource::<Assets<Image>>()
                .get(&handle)
                .unwrap()
                .data
                .as_ref()
                .unwrap(),
            &changed_pixels
        );
        // Change just the time, keeping the date fixed.
        app.world_mut().resource_mut::<StudioSigns>().time =
            chrono::NaiveTime::from_hms_opt(0, 0, 0).unwrap();
        app.update();
        assert_ne!(
            app.world()
                .resource::<Assets<Image>>()
                .get(&handle)
                .unwrap()
                .data
                .as_ref()
                .unwrap(),
            &changed_pixels
        );
        app.world_mut().resource_mut::<StudioSigns>().time =
            chrono::NaiveTime::from_hms_opt(12, 0, 0).unwrap();
        app.world_mut().resource_mut::<StudioSigns>().date = start;
        app.update();
        assert_eq!(
            app.world()
                .resource::<Assets<Image>>()
                .get(&handle)
                .unwrap()
                .data,
            initial_pixels
        );
        assert_eq!(
            app.world().get::<MoonBackdrop>(entity).unwrap().utc,
            start_utc
        );
    }

    #[test]
    fn ballroom_covers_every_supported_shorts_camera_crop() {
        let aspect = 9.0 / 16.0;
        let width = 2.0 * (HALF_WIDTHS[0] + HALF_WIDTHS[1]) + 0.30 + 0.12;
        let height = (width / aspect).max(HEIGHTS[1] + 0.20);
        assert!(BALLROOM_WIDTH >= width);
        assert!(BALLROOM_HEIGHT >= height);
        assert_eq!(BALLROOM_CENTER_Y, HEIGHTS[1] * 0.5);
        for gap in [0.0, 0.06, 0.30] {
            for (i, &host_height) in HEIGHTS.iter().enumerate() {
                let x = host_x(i, gap) - if i == 0 { 0.045 } else { 0.015 };
                let y = host_height - 0.56;
                let half_height = 1.22 * 0.5;
                assert!(x.abs() + half_height * aspect <= BALLROOM_WIDTH * 0.5);
                assert!((y - BALLROOM_CENTER_Y).abs() + half_height <= BALLROOM_HEIGHT * 0.5);
            }
        }
        let plate = image(include_bytes!(
            "../../assets/studio/shorts-ballroom-moonlight.png"
        ));
        assert_eq!(plate.width() * 3, plate.height() * 2);
    }

    #[test]
    fn camera_composition_shares_msaa_and_clears_exactly_once_per_layout() {
        use bevy::ecs::world::CommandQueue;
        let mut world = World::new();
        let mut queue = CommandQueue::default();
        setup_cameras(&mut Commands::new(&mut queue, &world));
        queue.apply(&mut world);

        let mut cameras = world.query::<(
            &Camera,
            &Msaa,
            Option<&ShortCamera>,
            Option<&IsDefaultUiCamera>,
        )>();
        let mut rows = cameras.iter(&world).collect::<Vec<_>>();
        rows.sort_by_key(|(camera, _, _, _)| camera.order);
        assert_eq!(rows.len(), 4);
        for (_, msaa, _, _) in &rows {
            assert_eq!(**msaa, Msaa::Off);
        }
        // Talk: the wide camera clears once, then the UI loads.
        // Demo: the left portrait clears once; the right portrait and UI
        // load previous draws in the same frame, not stale prior frames.
        let clears = |c: &Camera| !matches!(c.clear_color, bevy::camera::ClearColorConfig::None);
        assert!(rows[0].0.is_active && clears(rows[0].0));
        assert!(matches!(rows[0].2, Some(ShortCamera(None))));
        assert!(!rows[1].0.is_active && clears(rows[1].0));
        assert!(matches!(rows[1].2, Some(ShortCamera(Some(0)))));
        assert!(!rows[2].0.is_active && !clears(rows[2].0));
        assert!(matches!(rows[2].2, Some(ShortCamera(Some(1)))));
        assert!(rows[3].0.is_active && !clears(rows[3].0));
        assert!(rows[3].3.is_some());
    }

    #[test]
    fn enters_portraits_quickly_and_favours_them_over_wide_views() {
        let mut d = Director::default();
        run(&mut d, [false, false], 1.0);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [true, false], 0.5);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [true, false], 0.25);
        assert_eq!(d.view, ShortsView::Jati);
        run(&mut d, [true, false], 4.5);
        assert_eq!(d.view, ShortsView::Jati);
        run(&mut d, [true, false], 0.6);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [true, false], 1.4);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [true, false], 0.5);
        assert_eq!(d.view, ShortsView::Jati);
    }

    #[test]
    fn pauses_preserve_current_view_and_speaking_time() {
        let mut d = Director::default();
        run(&mut d, [false, true], 0.55);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [false, false], 1.1);
        assert_eq!(d.view, ShortsView::Wide); // no new portrait in silence
        run(&mut d, [false, true], 0.2);
        assert_eq!(d.view, ShortsView::Oli);
        run(&mut d, [false, true], 4.7);
        assert_eq!(d.view, ShortsView::Oli);
        run(&mut d, [false, false], 1.2);
        assert_eq!(d.view, ShortsView::Oli); // even near a scheduled cut
        run(&mut d, [false, true], 0.05);
        assert_eq!(d.view, ShortsView::Oli); // pause did not advance cut
        run(&mut d, [false, false], 1.0);
        assert_eq!(d.view, ShortsView::Oli);
        run(&mut d, [false, false], 0.5);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [false, true], 0.5);
        assert_eq!(d.view, ShortsView::Wide); // long silence reset onset
        run(&mut d, [false, true], 0.25);
        assert_eq!(d.view, ShortsView::Oli);
    }

    #[test]
    fn new_speaker_and_overlap_cancel_portraits_on_the_first_frame() {
        let mut d = Director::default();
        run(&mut d, [true, false], 1.0);
        assert_eq!(d.view, ShortsView::Jati);
        run(&mut d, [false, false], 0.2);
        assert_eq!(d.view, ShortsView::Jati);
        d.step([false, true], 0.01);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [false, true], 0.5);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [false, true], 0.25);
        assert_eq!(d.view, ShortsView::Oli);
        d.step([true, true], 0.01);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [true, true], 5.0);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [true, false], 0.5);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [true, false], 0.25);
        assert_eq!(d.view, ShortsView::Jati);
    }

    #[test]
    fn brief_interjection_cancels_closeup_without_flashing_other_portrait() {
        let mut d = Director::default();
        run(&mut d, [true, false], 1.0);
        assert_eq!(d.view, ShortsView::Jati);
        d.step([false, true], 0.01);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [false, true], 0.09);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [true, false], 0.5);
        assert_eq!(d.view, ShortsView::Wide);
        run(&mut d, [true, false], 0.25);
        assert_eq!(d.view, ShortsView::Jati);
    }

    #[test]
    fn rapid_turns_never_cut_to_the_wrong_host() {
        let mut d = Director::default();
        for _ in 0..10 {
            run(&mut d, [true, false], 0.5);
            assert_eq!(d.view, ShortsView::Wide);
            run(&mut d, [false, true], 0.5);
            assert_eq!(d.view, ShortsView::Wide);
        }
        run(&mut d, [false, true], 0.3);
        assert_eq!(d.view, ShortsView::Oli);
        d.step([true, false], 0.01);
        assert_eq!(d.view, ShortsView::Wide);
    }
}
