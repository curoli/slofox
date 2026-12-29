//! Demonstration arrangement and reversible layout motion. The existing
//! speech/attention rig remains responsible for both speakers.
use super::{Geometry, matte, object};
use bevy::prelude::*;
use slofox::config::StudioLayout;

pub(crate) const DEMO_HOST_X: f32 = 3.25;
const LAYOUT_DURATION: f32 = 2.8;
const HOST_PHASE: f32 = 0.65;
const SCREEN_WIDTH: f32 = 4.12;
const SCREEN_CENTER: Vec3 = Vec3::new(0.0, 1.91, 1.30);
const SEAT_WIDTH: f32 = 0.70;
const SEAT_DEPTH: f32 = 0.46;
const SEAT_CENTER_Z: f32 = 0.13;

pub(super) fn chair_yaw(side: f32) -> f32 {
    // Both seated bodies are pictured slightly turned toward the other host.
    -side.signum() * 0.40
}

// Give the camera a head start before the hosts slide apart.
pub(crate) fn framing(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}
fn monitor_drop(t: f32) -> f32 {
    // The screen stays out of the picture until the hosts have cleared it.
    4.1 * (1.0 - smooth((t - HOST_PHASE) / (1.0 - HOST_PHASE)))
}

// Keep the neck registration unchanged while shortening or extending only
// the seated body below its neck seam to meet the floor in every frame.
pub(super) fn grounded_body(center: Vec2, bottom: f32, anchor: f32, floor: f32) -> Transform {
    let scale = ((anchor - floor) / (anchor - bottom)).max(0.2);
    Transform::from_xyz(center.x, anchor + (center.y - anchor) * scale, -0.02)
        .with_scale(Vec3::new(1.0, scale, 1.0))
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct LayoutMotion {
    raw: f32,
}
impl LayoutMotion {
    pub(crate) fn advance(&mut self, layout: StudioLayout, dt: f32) {
        let direction = if layout == StudioLayout::Demo {
            1.0
        } else {
            -1.0
        };
        self.raw = (self.raw + direction * dt.max(0.0) / LAYOUT_DURATION).clamp(0.0, 1.0);
    }
    pub(crate) fn progress(self) -> f32 {
        smooth(self.raw / HOST_PHASE)
    }
}
fn smooth(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v * (3.0 - 2.0 * v)
}

#[derive(Clone, Copy)]
pub(super) struct Registration {
    pub source: Vec2,
    pub offset: Vec2,
    pub factor: f32,
    pub height: f32,
    pub cut: Vec2,
}
impl Registration {
    pub(super) fn host(index: usize) -> Self {
        // Correspondences measured on the exact approved front and seated
        // illustrations. The registered old speech head is never redrawn.
        if index == 0 {
            Self {
                source: Vec2::new(1205.0, 1306.0),
                offset: Vec2::new(118.0, 7.0),
                factor: 0.60,
                height: 2.23,
                cut: Vec2::new(320.0, 370.0),
            }
        } else {
            Self {
                source: Vec2::new(1291.0, 1218.0),
                // The seated source faces screen-right. Mirror the body only;
                // anchor its reflected neck centre to the unreflected live head.
                offset: Vec2::new(96.0, 0.0),
                factor: 0.60,
                height: 2.35,
                cut: Vec2::new(280.0, 320.0),
            }
        }
    }
    pub(super) fn uv(self, seated: Vec2) -> Vec2 {
        (seated - self.offset) / (self.factor * self.source)
    }
    pub(super) fn scale(self, fitted_height: f32) -> f32 {
        self.factor * self.source.y * self.height / (1536.0 * fitted_height)
    }
}

pub(super) fn seated_depth(x: f32, t: f32) -> f32 {
    let start = if x < 0.0 { 0.01 } else { 0.06 };
    start + (0.52 - start) * t
}

fn chair_depth(x: f32, t: f32) -> f32 {
    // Match the artwork plane's depth throughout the slide. A chair
    // initially placed at the final depth would pass through the thighs.
    seated_depth(x, t) - 0.52 - 0.22 * t * (1.0 - t)
}

#[derive(Component)]
pub(crate) enum MovingSet {
    Chair { x: f32 },
    Monitor,
}
#[derive(Component)]
pub(crate) struct TalkChair;
#[derive(Component)]
pub(crate) struct ScreenSurface;

pub(crate) fn advance(time: Res<Time>, mut session: ResMut<crate::Session>) {
    if session.options.demo_setup_preview || session.options.shorts {
        return;
    }
    let layout = if session.options.cartoon_art
        && session.options.layered_avatars
        && session.art_status == super::cartoon::Status::Ready
    {
        session.options.studio_layout
    } else {
        StudioLayout::Talk
    };
    session.layout.advance(layout, time.delta_secs());
}

pub(crate) fn update(
    session: Res<crate::Session>,
    mut moving: Query<(&MovingSet, &mut Transform, &mut Visibility), Without<TalkChair>>,
    mut talk: Query<&mut Visibility, With<TalkChair>>,
) {
    if session.options.demo_setup_preview || session.options.shorts {
        return;
    }
    let t = session.layout.progress();
    let unified = session.options.cartoon_art
        && session.options.layered_avatars
        && session.art_status == super::cartoon::Status::Ready;
    for (part, mut transform, mut visible) in &mut moving {
        match *part {
            MovingSet::Chair { x } => {
                *visible = if unified || t > 0.0001 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                transform.translation.x = (x.signum() * 0.76).lerp(x + x.signum() * 0.18, t);
                transform.translation.z = chair_depth(x, t) + SEAT_CENTER_Z;
            }
            MovingSet::Monitor => {
                *visible = if t > 0.0001 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
                transform.translation.y = monitor_drop(session.layout.raw);
            }
        }
    }
    for mut visibility in &mut talk {
        *visibility = if unified || t > 0.0001 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}
type ScreenQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static MeshMaterial3d<StandardMaterial>,
        &'static mut Transform,
    ),
    With<ScreenSurface>,
>;
pub(crate) fn update_screen(
    session: Res<crate::Session>,
    mut surfaces: ScreenQuery,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut last_screen: Local<Option<Option<std::path::PathBuf>>>,
) {
    if session.options.demo_setup_preview || session.options.shorts {
        return;
    }
    let path = &session.options.demo_screen;
    if last_screen.as_ref() != Some(path) {
        *last_screen = Some(path.clone());
        let image = path
            .as_ref()
            .and_then(|path| {
                let result = read_screen(path);
                if let Err(ref err) = result {
                    eprintln!("Demo screen: {err}");
                }
                result.ok()
            })
            .unwrap_or_else(slofox::signs::StudioSigns::demo_preview_image);
        let aspect = image.width() as f32 / image.height().max(1) as f32;
        let screen_aspect = 16.0 / 9.0;
        let image = images.add(image);
        for (material, mut transform) in &mut surfaces {
            transform.scale = Vec3::new(
                (aspect / screen_aspect).min(1.0),
                (screen_aspect / aspect.max(0.001)).min(1.0),
                1.0,
            );
            if let Some(mut m) = materials.get_mut(&material.0) {
                m.base_color_texture = Some(image.clone());
            }
        }
    }
}

pub(crate) fn read_screen(path: &std::path::Path) -> Result<Image, String> {
    let _extension = path
        .extension()
        .and_then(|s| s.to_str())
        .filter(|s| s.eq_ignore_ascii_case("png"))
        .ok_or("choose a PNG image")?;
    let metadata = std::fs::metadata(path).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.len() > 25 * 1024 * 1024 {
        return Err("image must be a regular file no larger than 25 MB".into());
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    super::art::png_header_dimensions(&bytes)
        .ok_or("PNG dimensions must be at most 4096 × 4096")?;
    Image::from_buffer(
        &bytes,
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        bevy::image::ImageSampler::linear(),
        bevy::asset::RenderAssetUsages::default(),
    )
    .map_err(|e| e.to_string())
}

// A restrained olive-toned grade for warm skin pixels. Work in the
// source sRGB space, preserve the alpha channel exactly, and exclude
// saturated reds (dress/lips), dark hair, and neutral whites.
fn olive_skin(pixel: &mut [u8; 4]) {
    let [r, g, b, _] = pixel.map(|v| v as f32 / 255.0);
    let warm = smooth((r - g - 0.045) / 0.07)
        * smooth((g - b - 0.025) / 0.06)
        * smooth((g / r.max(0.001) - 0.43) / 0.13)
        * smooth((r - 0.30) / 0.25);
    for (channel, factor) in pixel[..3].iter_mut().zip([0.72, 0.79, 0.82]) {
        *channel = (*channel as f32 * (1.0 - warm * (1.0 - factor))).round() as u8;
    }
}

// Mirror Oli’s seated body around the image centre, so his shoulders,
// shirt and legs face inward like Jati’s. The live gaze and mouth
// artwork remain unreflected and retain their original coordinates.
fn orient_seated(image: &mut Image, index: usize) {
    if index != 1 {
        return;
    }
    let width = image.width() as usize;
    if let Some(data) = image.data.as_mut() {
        for row in data.chunks_exact_mut(width * 4) {
            let pixels = row.as_chunks_mut::<4>().0;
            pixels.reverse();
        }
    }
}

fn grade_seated_skin(image: &mut Image, index: usize) {
    if index == 0
        && let Some(data) = image.data.as_mut()
    {
        for pixel in data.as_chunks_mut::<4>().0 {
            olive_skin(pixel);
        }
    }
}

pub(super) fn spawn_body(
    commands: &mut Commands,
    parent: Entity,
    index: usize,
    (center, size): (Vec2, Vec2),
    meshes: &mut Assets<Mesh>,
    (images, materials): (&mut Assets<Image>, &mut Assets<StandardMaterial>),
) -> Entity {
    let bytes = if index == 0 {
        include_bytes!("../../assets/avatars/demo/jati-seated.png").as_slice()
    } else {
        include_bytes!("../../assets/avatars/demo/oli-seated-body.png").as_slice()
    };
    let mut image = Image::from_buffer(
        bytes,
        bevy::image::ImageType::Extension("png"),
        bevy::image::CompressedImageFormats::NONE,
        true,
        bevy::image::ImageSampler::linear(),
        bevy::asset::RenderAssetUsages::default(),
    )
    .expect("bundled seated artwork must be a PNG");
    grade_seated_skin(&mut image, index);
    // Oli's already oriented torso is an authored neck-and-shirt-only
    // derivative; do not reconstruct an old face or collar during rendering.
    if index == 0 {
        let width = image.width() as usize;
        let registration = Registration::host(index);
        if let Some(data) = image.data.as_mut() {
            for (i, pixel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                let y = (i / width) as f32;
                let alpha = smooth((y - (registration.cut.x - 20.0)) / 20.0);
                pixel[3] = (pixel[3] as f32 * alpha).round() as u8;
            }
        }
    }
    let handle = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(image)),
        base_color: Color::WHITE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        depth_bias: -1.0,
        ..default()
    });
    let body_mesh = meshes.add(Rectangle::new(size.x, size.y));
    let entity = object(
        commands,
        Some(parent),
        &body_mesh,
        &handle,
        Transform::from_xyz(center.x, center.y, -0.02),
    );
    commands
        .entity(entity)
        .insert((super::art::ArtLayer, Name::new("Registered seated body")));
    if index == 1 {
        let rear = Image::from_buffer(
            include_bytes!("../../assets/avatars/demo/oli-seated-rear-hair.png"),
            bevy::image::ImageType::Extension("png"),
            bevy::image::CompressedImageFormats::NONE,
            true,
            bevy::image::ImageSampler::linear(),
            bevy::asset::RenderAssetUsages::default(),
        )
        .expect("bundled rear hair must be a PNG");
        let rear_material = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(rear)),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            depth_bias: -2.0,
            ..default()
        });
        let hair = object(
            commands,
            Some(entity),
            &meshes.add(Rectangle::new(size.x, size.y)),
            &rear_material,
            Transform::from_xyz(0.0, 0.0, -0.01),
        );
        commands
            .entity(hair)
            .insert(Name::new("Rear hair behind seated neck"));
    }
    entity
}

fn block(
    commands: &mut Commands,
    geometry: &Geometry,
    material: &Handle<StandardMaterial>,
    position: Vec3,
    size: Vec3,
    parent: Option<Entity>,
) {
    object(
        commands,
        parent,
        &geometry.cube,
        material,
        Transform::from_translation(position).with_scale(size),
    );
}

pub(super) fn setup(
    commands: &mut Commands,
    geometry: &Geometry,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    static_preview: bool,
) {
    let upholstery = matte(materials, Color::srgb_u8(42, 43, 48));
    let frame = matte(materials, Color::srgb_u8(36, 34, 34));
    let screen_frame = matte(materials, Color::srgb_u8(20, 25, 29));
    let feet_y = 0.005;
    for (index, bytes) in [
        include_bytes!("../../assets/avatars/demo/jati-seated.png").as_slice(),
        include_bytes!("../../assets/avatars/demo/oli-seated.png").as_slice(),
    ]
    .into_iter()
    .enumerate()
    {
        let x: f32 = if index == 0 {
            -DEMO_HOST_X
        } else {
            DEMO_HOST_X
        };
        let height = if index == 0 { 2.23 } else { 2.35 };
        let seat_y = if index == 0 { 0.78 } else { 0.88 };
        let z = 0.52;
        let chair = commands
            .spawn((
                Transform::from_xyz(x + x.signum() * 0.18, 0.0, SEAT_CENTER_Z)
                    .with_rotation(Quat::from_rotation_y(chair_yaw(x))),
                if static_preview {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                },
                MovingSet::Chair { x },
                Name::new("Sliding studio chair"),
            ))
            .id();
        // A compact office-chair silhouette, with the front lip immediately
        // behind the artwork plane and the pedestal directly under the hips.
        let seat_x = 0.0;
        let seat_z = 0.0;
        block(
            commands,
            geometry,
            &upholstery,
            Vec3::new(seat_x, seat_y, seat_z),
            Vec3::new(SEAT_WIDTH, 0.13, SEAT_DEPTH),
            Some(chair),
        );
        block(
            commands,
            geometry,
            &upholstery,
            Vec3::new(seat_x + x.signum() * 0.07, seat_y + 0.47, seat_z - 0.26),
            Vec3::new(0.62, 0.90, 0.12),
            Some(chair),
        );
        object(
            commands,
            Some(chair),
            &geometry.cylinder,
            &frame,
            Transform::from_xyz(seat_x, (seat_y + 0.15) / 2.0, seat_z).with_scale(Vec3::new(
                0.055,
                seat_y - 0.15,
                0.055,
            )),
        );
        for leg in 0..5 {
            let angle = leg as f32 * std::f32::consts::TAU / 5.0;
            let radial = Vec3::new(angle.sin(), 0.0, angle.cos());
            object(
                commands,
                Some(chair),
                &geometry.cube,
                &frame,
                Transform::from_translation(
                    Vec3::new(seat_x, 0.105, seat_z - 0.12) + radial * 0.17,
                )
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(Vec3::new(0.07, 0.055, 0.34)),
            );
            object(
                commands,
                Some(chair),
                &geometry.sphere,
                &frame,
                Transform::from_translation(
                    Vec3::new(seat_x, 0.049, seat_z - 0.12) + radial * 0.33,
                )
                .with_scale(Vec3::new(0.064, 0.049, 0.064)),
            );
        }
        if !static_preview {
            continue;
        }
        let mut image = Image::from_buffer(
            bytes,
            bevy::image::ImageType::Extension("png"),
            bevy::image::CompressedImageFormats::NONE,
            true,
            bevy::image::ImageSampler::linear(),
            bevy::asset::RenderAssetUsages::default(),
        )
        .expect("bundled concept artwork must be a PNG");
        orient_seated(&mut image, index);
        grade_seated_skin(&mut image, index);
        let aspect = image.width() as f32 / image.height() as f32;
        let material = materials.add(StandardMaterial {
            base_color_texture: Some(images.add(image)),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        });
        let quad = meshes.add(Rectangle::new(height * aspect, height));
        let entity = object(
            commands,
            None,
            &quad,
            &material,
            Transform::from_xyz(x, feet_y + height * 0.5, z),
        );
        commands.entity(entity).insert(Name::new(if index == 0 {
            "Jati seated concept"
        } else {
            "Oli seated concept"
        }));
    }
    // A wide, opaque 16:9 panel hangs above the table, clear of the avatars.
    let screen_width = SCREEN_WIDTH;
    let screen_height = screen_width * 9.0 / 16.0;
    let center = SCREEN_CENTER;
    let monitor_root = commands
        .spawn((
            Transform::default(),
            if static_preview {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
            MovingSet::Monitor,
            Name::new("Descending monitor"),
        ))
        .id();
    block(
        commands,
        geometry,
        &screen_frame,
        center,
        Vec3::new(screen_width + 0.10, screen_height + 0.10, 0.10),
        Some(monitor_root),
    );
    let screen_material = materials.add(StandardMaterial {
        base_color_texture: Some(images.add(slofox::signs::StudioSigns::demo_preview_image())),
        unlit: true,
        ..default()
    });
    let screen = meshes.add(Rectangle::new(screen_width, screen_height));
    let monitor = object(
        commands,
        Some(monitor_root),
        &screen,
        &screen_material,
        Transform::from_translation(center + Vec3::Z * 0.052),
    );
    commands
        .entity(monitor)
        .insert((ScreenSurface, Name::new("Demonstration screen · 16:9")));
    let top = center.y + (screen_height + 0.1) / 2.0;
    for x in [-1.65, 1.65] {
        block(
            commands,
            geometry,
            &frame,
            Vec3::new(x, (4.0 + top) / 2.0, center.z),
            Vec3::new(0.055, 4.0 - top, 0.055),
            Some(monitor_root),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seated_feet_stay_on_floor_and_neck_seam_does_not_move() {
        let center = Vec2::new(0.2, 0.5);
        let bottom = -1.0;
        let anchor = 1.4;
        for i in 0..=100 {
            let floor = -0.75 - i as f32 * 0.0025;
            let t = grounded_body(center, bottom, anchor, floor);
            let actual_bottom = t.transform_point(Vec3::new(0.0, bottom - center.y, 0.0)).y;
            let actual_anchor = t.transform_point(Vec3::new(0.0, anchor - center.y, 0.0)).y;
            assert!((actual_bottom - floor).abs() < 0.00001);
            assert!((actual_anchor - anchor).abs() < 0.00001);
        }
    }
    #[test]
    fn screen_waits_until_hosts_are_clear_and_camera_opens_early() {
        for i in 0..=65 {
            let t = i as f32 / 100.0;
            assert_eq!(monitor_drop(t), 4.1);
            assert!(framing(t) >= t - 0.00001);
        }
        assert_eq!(monitor_drop(1.0), 0.0);
        assert_eq!(framing(0.0), 0.0);
        assert_eq!(framing(1.0), 1.0);
    }
    #[test]
    fn layout_motion_is_bounded_reversible_and_reaches_both_ends() {
        let mut motion = LayoutMotion::default();
        for _ in 0..30 {
            motion.advance(StudioLayout::Demo, LAYOUT_DURATION * HOST_PHASE / 60.0);
        }
        let middle = motion.progress();
        assert!((middle - 0.5).abs() < 0.001);
        motion.advance(StudioLayout::Talk, 0.03);
        assert!(motion.progress() < middle);
        motion.advance(StudioLayout::Demo, 10.0);
        assert_eq!(motion.progress(), 1.0);
        motion.advance(StudioLayout::Talk, 10.0);
        assert_eq!(motion.progress(), 0.0);
    }
    #[test]
    fn chair_front_remains_behind_the_seated_artwork_throughout_motion() {
        for x in [-DEMO_HOST_X, DEMO_HOST_X] {
            for i in 0..=100 {
                let t = i as f32 / 100.0;
                let start = if x < 0.0 { 0.01 } else { 0.06 };
                let body_z = start + (0.52 - start) * t;
                let yaw = chair_yaw(x).abs();
                let chair_front = chair_depth(x, t)
                    + SEAT_CENTER_Z
                    + SEAT_DEPTH / 2.0 * yaw.cos()
                    + SEAT_WIDTH / 2.0 * yaw.sin();
                assert!(chair_front < body_z - 0.015);
            }
        }
    }
    #[test]
    fn both_chairs_turn_inward_symmetrically() {
        assert_eq!(chair_yaw(-DEMO_HOST_X), -chair_yaw(DEMO_HOST_X));
        let right = Quat::from_rotation_y(chair_yaw(DEMO_HOST_X)) * Vec3::Z;
        let left = Quat::from_rotation_y(chair_yaw(-DEMO_HOST_X)) * Vec3::Z;
        assert!(right.x < 0.0 && left.x > 0.0 && right.z > 0.0 && left.z > 0.0);
    }
    #[test]
    fn seated_body_depth_moves_continuously_with_chair() {
        for x in [-DEMO_HOST_X, DEMO_HOST_X] {
            let start = if x < 0.0 { 0.01 } else { 0.06 };
            assert_eq!(seated_depth(x, 0.0), start);
            assert!((seated_depth(x, 1.0) - 0.52).abs() < 0.00001);
            for i in 1..=100 {
                let t = i as f32 / 100.0;
                let before = seated_depth(x, t - 0.01);
                assert!(seated_depth(x, t) >= before);
            }
        }
    }
    #[test]
    fn olive_grade_only_changes_warm_skin_rgb() {
        let mut skin = [252, 167, 114, 253];
        let old = skin;
        olive_skin(&mut skin);
        assert!(skin[0] < 190 && skin[1] < 140 && skin[2] < 100);
        assert_eq!(skin[3], old[3]);
        for original in [
            [160, 7, 34, 253],
            [125, 107, 104, 252],
            [22, 16, 14, 100],
            [240, 240, 240, 255],
        ] {
            let mut pixel = original;
            olive_skin(&mut pixel);
            assert_eq!(pixel, original);
        }
    }
    #[test]
    fn oli_body_asset_contains_one_extended_neck_without_head() {
        let img = Image::from_buffer(
            include_bytes!("../../assets/avatars/demo/oli-seated-body.png"),
            bevy::image::ImageType::Extension("png"),
            bevy::image::CompressedImageFormats::NONE,
            true,
            bevy::image::ImageSampler::linear(),
            bevy::asset::RenderAssetUsages::default(),
        )
        .unwrap();
        let w = img.width() as usize;
        let data = img.data.as_ref().unwrap();
        assert_eq!((img.width(), img.height()), (1024, 1536));
        assert!(
            data[..185 * w * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[3] == 0)
        );
        assert!(data[(220 * w + 490) * 4 + 3] > 245); // upper neck extends well behind the head
        assert!(data[(270 * w + 490) * 4 + 3] > 245); // continuous neck down to the collar
        assert!(data[(390 * w + 490) * 4 + 3] > 245); // continuous garment below it
        // The hidden upper neck has nearly parallel sides, independent of
        // a particular head pose. It is not a silhouette of one jaw.
        for y in [200, 220, 250] {
            let row = &data[y * w * 4..(y + 1) * w * 4];
            let first = row
                .as_chunks::<4>()
                .0
                .iter()
                .position(|p| p[3] > 200)
                .unwrap();
            let last = row
                .as_chunks::<4>()
                .0
                .iter()
                .rposition(|p| p[3] > 200)
                .unwrap();
            assert!((428..=436).contains(&first), "left edge of fixed neck");
            assert!((548..=556).contains(&last), "right edge of fixed neck");
        }
    }
    #[test]
    fn oli_seated_body_mirrors_exact_rgba_without_modifying_jati() {
        let original = Image::from_buffer(
            include_bytes!("../../assets/avatars/demo/oli-seated.png"),
            bevy::image::ImageType::Extension("png"),
            bevy::image::CompressedImageFormats::NONE,
            true,
            bevy::image::ImageSampler::linear(),
            bevy::asset::RenderAssetUsages::default(),
        )
        .unwrap();
        let mut mirrored = original.clone();
        let mut unchanged = original.clone();
        orient_seated(&mut mirrored, 1);
        orient_seated(&mut unchanged, 0);
        assert_eq!(unchanged.data, original.data);
        assert_ne!(mirrored.data, original.data);
        orient_seated(&mut mirrored, 1);
        assert_eq!(mirrored.data, original.data);
    }
    #[test]
    fn seated_registration_is_invertible_for_both_hosts() {
        for index in 0..2 {
            let r = Registration::host(index);
            let p = Vec2::new(450.0, 260.0);
            assert!((r.uv(p) * r.source * r.factor + r.offset - p).length() < 0.001);
            assert!(r.scale(1.2) > 0.7 && r.scale(1.2) < 1.1);
        }
    }
}
