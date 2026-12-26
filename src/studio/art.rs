//! Artwork-based (2.5D) avatars in the existing 3D studio.
use super::{AnimatedPart, Host, PartKind, StudioCamera};
use crate::Session;
use bevy::{
    asset::{LoadState, RenderAssetUsages},
    ecs::system::SystemParam,
    mesh::{Indices, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use serde_json::Value;
use std::path::{Path, PathBuf};
const NAMES: [&str; 2] = ["jati", "oli"];
const LOOKS: [&str; 3] = ["left", "front", "right"];
const GRID: usize = 48;
// These generated character illustrations are released with Slofox under
// MIT OR Apache-2.0. No source photographs or private GLB files are included.
const BUNDLED_MANIFEST: &[u8] = include_bytes!("../../assets/avatars/cartoon/art.json");
const BUNDLED_PNGS: [(&str, &[u8]); 12] = [
    (
        "jati-art-left-idle.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-left-idle.png"),
    ),
    (
        "jati-art-left-speech.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-left-speech.png"),
    ),
    (
        "jati-art-front-idle.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-front-idle.png"),
    ),
    (
        "jati-art-front-speech.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-front-speech.png"),
    ),
    (
        "jati-art-right-idle.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-right-idle.png"),
    ),
    (
        "jati-art-right-speech.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-right-speech.png"),
    ),
    (
        "oli-art-left-idle.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-left-idle.png"),
    ),
    (
        "oli-art-left-speech.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-left-speech.png"),
    ),
    (
        "oli-art-front-idle.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-idle.png"),
    ),
    (
        "oli-art-front-speech.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-speech.png"),
    ),
    (
        "oli-art-right-idle.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-right-idle.png"),
    ),
    (
        "oli-art-right-speech.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-right-speech.png"),
    ),
];
const BUNDLED_PREFIX: &str = "embedded://slofox/cartoon/";
pub(crate) fn register_bundled_art(app: &mut App) {
    let registry = app
        .world()
        .resource::<bevy::asset::io::embedded::EmbeddedAssetRegistry>();
    for (name, bytes) in BUNDLED_PNGS {
        let asset_path = Path::new("slofox/cartoon").join(name);
        registry.insert_asset(
            PathBuf::from("assets/avatars/cartoon").join(name),
            &asset_path,
            bytes,
        );
    }
}

#[derive(Clone, Copy, Debug)]
struct Rect {
    left: f32,
    top: f32,
    right: f32,
    bottom: f32,
}
impl Rect {
    fn parse(value: &Value) -> Option<Self> {
        let a = value.as_array()?;
        if a.len() != 4 {
            return None;
        }
        let values: Vec<f32> = a
            .iter()
            .map(|n| n.as_f64().map(|f| f as f32))
            .collect::<Option<_>>()?;
        if values
            .iter()
            .any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
        {
            return None;
        }
        let r = Self {
            left: values[0],
            top: values[1],
            right: values[2],
            bottom: values[3],
        };
        (r.width() > 0.005 && r.height() > 0.005).then_some(r)
    }
    fn width(self) -> f32 {
        self.right - self.left
    }
    fn height(self) -> f32 {
        self.bottom - self.top
    }
    fn center(self) -> Vec2 {
        Vec2::new(
            (self.left + self.right) * 0.5,
            (self.top + self.bottom) * 0.5,
        )
    }
    fn sample(self, x: f32, y: f32) -> Vec2 {
        Vec2::new(self.left + self.width() * x, self.top + self.height() * y)
    }
}
#[derive(Clone)]
struct ViewSpec {
    idle: String,
    speech: String,
    aspect: f32,
    anchor_x: f32,
    bounds: Rect,
    face: Rect,
    idle_patch: Rect,
    speech_patch: Rect,
}
pub(crate) struct ArtConfig {
    hosts: [[ViewSpec; 3]; 2],
    pub(super) local_images: Vec<(String, Vec<u8>)>,
}
pub(super) fn png_header_dimensions(header: &[u8]) -> Option<(u32, u32)> {
    if header.len() < 29
        || &header[..8] != b"\x89PNG\r\n\x1a\n"
        || &header[8..16] != b"\0\0\0\rIHDR"
        || !matches!(header[24], 1 | 2 | 4 | 8)
    {
        return None;
    }
    let w = u32::from_be_bytes(header[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(header[20..24].try_into().ok()?);
    (w > 0 && h > 0 && w <= 4096 && h <= 4096).then_some((w, h))
}
impl ArtConfig {
    pub(crate) fn load(directory: &Path) -> Option<Self> {
        let manifest = super::cartoon::read_bounded(&directory.join("art.json"), 32 * 1024)?;
        let mut images = Vec::new();
        let mut decoded = 0u64;
        let mut compressed = 0u64;
        let mut art = Self::parse(&manifest, "embedded://slofox/local-cartoon/", |name| {
            let bytes = super::cartoon::read_bounded(&directory.join(name), 20 * 1024 * 1024)?;
            let (w, h) = png_header_dimensions(&bytes)?;
            decoded += u64::from(w) * u64::from(h) * 4;
            compressed += bytes.len() as u64;
            if decoded > 192 * 1024 * 1024 || compressed > 64 * 1024 * 1024 {
                return None;
            }
            images.push((name.to_owned(), bytes));
            Some((w, h))
        })?;
        art.local_images = images;
        Some(art)
    }

    pub(crate) fn bundled() -> Option<Self> {
        Self::parse(BUNDLED_MANIFEST, BUNDLED_PREFIX, |name| {
            let (_, bytes) = BUNDLED_PNGS.iter().find(|(file, _)| *file == name)?;
            png_header_dimensions(bytes)
        })
    }
    fn parse(
        manifest: &[u8],
        prefix: &str,
        mut dimensions: impl FnMut(&str) -> Option<(u32, u32)>,
    ) -> Option<Self> {
        let json: Value = serde_json::from_slice(manifest).ok()?;
        if json["version"].as_u64() != Some(1) {
            return None;
        }
        let mut hosts = Vec::new();
        for name in NAMES {
            let mut views = Vec::new();
            for look in LOOKS {
                let spec = &json["hosts"][name][look];
                // Fixed local filenames only; never read paths from the manifest.
                let idle = format!("{name}-art-{look}-idle.png");
                let speech = format!("{name}-art-{look}-speech.png");
                let (w, h) = dimensions(&idle)?;
                // Separate speech artwork can be cropped independently.
                dimensions(&speech)?;
                let bounds = Rect::parse(&spec["bounds"])?;
                if bounds.height() < 0.35 {
                    return None;
                }
                let face = Rect::parse(&spec["face"])?;
                let anchor_x = spec["anchor_x"]
                    .as_f64()
                    .map(|n| n as f32)
                    .filter(|n| n.is_finite() && (0.0..=1.0).contains(n))
                    .unwrap_or(bounds.center().x);
                let idle_patch = Rect::parse(&spec["idle_patch"])?;
                let speech_patch = Rect::parse(&spec["speech_patch"])?;
                views.push(ViewSpec {
                    idle: format!("{prefix}{idle}"),
                    speech: format!("{prefix}{speech}"),
                    aspect: w as f32 / h as f32,
                    anchor_x,
                    bounds,
                    face,
                    idle_patch,
                    speech_patch,
                });
            }
            hosts.push(views.try_into().ok()?);
        }
        Some(Self {
            hosts: hosts.try_into().ok()?,
            local_images: Vec::new(),
        })
    }
}
#[derive(Component)]
pub(crate) struct ArtLayer;
#[derive(Component)]
pub(crate) struct ArtRig {
    index: usize,
    look: f32,
    views: [ArtView; 3],
}
struct ArtView {
    idle: Entity,
    mouth: Entity,
    idle_material: Handle<StandardMaterial>,
    mouth_material: Handle<StandardMaterial>,
    idle_image: Handle<Image>,
    mouth_image: Handle<Image>,
    mesh: Handle<Mesh>,
    mouth_rest: Transform,
    face_anchor: Vec2,
    vertices: Vec<DeformVertex>,
}
#[derive(Clone, Copy)]
struct DeformVertex {
    rest: [f32; 3],
    jaw_weight: f32,
    eye_weight: f32,
    eye_delta: f32,
    head_weight: f32,
}
fn view_weight(index: usize, lower: usize, upper: usize, blend: f32) -> f32 {
    if lower == upper {
        return if index == lower { 1.0 } else { 0.0 };
    }
    if index == lower {
        1.0 - blend
    } else if index == upper {
        blend
    } else {
        0.0
    }
}
fn smoothstep(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
fn fitted(view: &ViewSpec, uv: Vec2) -> Vec2 {
    let height = 1.13 / view.bounds.height();
    Vec2::new(
        (uv.x - view.anchor_x) * height * view.aspect,
        0.106 + (view.bounds.bottom - uv.y) * height,
    )
}
fn mesh_grid(
    region: Rect,
    uv_rect: Rect,
    fit: impl Fn(Vec2) -> Vec2,
    face: Option<(Rect, Rect)>,
    steps: usize,
    feather: bool,
) -> (Mesh, Vec<DeformVertex>) {
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut indices = Vec::new();
    let mut deform = Vec::new();
    for y in 0..=steps {
        for x in 0..=steps {
            let tx = x as f32 / steps as f32;
            let ty = y as f32 / steps as f32;
            let u = region.sample(tx, ty);
            let p = fit(u);
            let uv = uv_rect.sample(tx, ty);
            positions.push([p.x, p.y, 0.0]);
            uvs.push(uv.to_array());
            normals.push([0.0, 0.0, 1.0]);
            let edge = tx.min(1.0 - tx).min(ty).min(1.0 - ty);
            colors.push([
                1.0,
                1.0,
                1.0,
                if feather {
                    smoothstep(edge / 0.18)
                } else {
                    1.0
                },
            ]);
            let (jaw_weight, eye_weight, eye_delta, head_weight) = if let Some((face, mouth)) = face
            {
                let mid = mouth.center().x;
                let xmask = 1.0
                    - smoothstep(((u.x - mid).abs() - face.width() * 0.16) / (face.width() * 0.34));
                let start = mouth.top - 0.014;
                let ymask = smoothstep((u.y - start) / 0.045)
                    * (1.0 - smoothstep((u.y - face.bottom) / 0.050));
                let ey = face.top + face.height() * 0.43;
                let eye_mask = (1.0 - smoothstep(((u.y - ey).abs() - 0.012) / 0.03))
                    * (1.0
                        - smoothstep(
                            ((u.x - face.center().x).abs() - face.width() * 0.34)
                                / (face.width() * 0.14),
                        ));
                let eye_center_y = fit(Vec2::new(u.x, ey)).y;
                let head = 1.0 - smoothstep((u.y - (face.bottom - 0.01)) / 0.16);
                (xmask * ymask, eye_mask, eye_center_y - p.y, head)
            } else {
                (0.0, 0.0, 0.0, 0.0)
            };
            deform.push(DeformVertex {
                rest: [p.x, p.y, 0.0],
                jaw_weight,
                eye_weight,
                eye_delta,
                head_weight,
            });
            if x < steps && y < steps {
                let i = (y * (steps + 1) + x) as u32;
                let n = (steps + 1) as u32;
                indices.extend([i, i + n, i + 1, i + 1, i + n, i + n + 1]);
            }
        }
    }
    let mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    (mesh, deform)
}
fn art_material(
    materials: &mut Assets<StandardMaterial>,
    image: Handle<Image>,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color_texture: Some(image),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        cull_mode: None,
        ..default()
    })
}
pub(super) fn spawn_host(
    commands: &mut Commands,
    parent: Entity,
    index: usize,
    config: &ArtConfig,
    server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let root = commands
        .spawn((
            Transform::from_xyz(0.0, 0.0, 0.40),
            Visibility::Hidden,
            ChildOf(parent),
        ))
        .id();
    let views = std::array::from_fn(|look| {
        let spec = &config.hosts[index][look];
        let idle_image = server.load(spec.idle.clone());
        let mouth_image = server.load(spec.speech.clone());
        let idle_material = art_material(materials, idle_image.clone());
        let mouth_material = art_material(materials, mouth_image.clone());
        let (mesh, vertices) = mesh_grid(
            spec.bounds,
            spec.bounds,
            |uv| fitted(spec, uv),
            Some((spec.face, spec.idle_patch)),
            GRID,
            false,
        );
        let mesh = meshes.add(mesh);
        let idle = commands
            .spawn((
                ArtLayer,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(idle_material.clone()),
                Transform::default(),
                Visibility::Hidden,
                ChildOf(root),
            ))
            .id();
        let center = fitted(spec, spec.idle_patch.center());
        let (patch, _) = mesh_grid(
            spec.idle_patch,
            spec.speech_patch,
            |uv| fitted(spec, uv) - center,
            None,
            12,
            true,
        );
        let mouth_rest = Transform::from_xyz(center.x, center.y, 0.002);
        let mouth = commands
            .spawn((
                ArtLayer,
                Mesh3d(meshes.add(patch)),
                MeshMaterial3d(mouth_material.clone()),
                mouth_rest,
                Visibility::Hidden,
                ChildOf(root),
            ))
            .id();
        ArtView {
            idle,
            mouth,
            idle_image,
            mouth_image,
            idle_material,
            mouth_material,
            mesh,
            mouth_rest,
            face_anchor: fitted(spec, spec.face.center()),
            vertices,
        }
    });
    commands.entity(root).insert(ArtRig {
        index,
        look: 1.0,
        views,
    });
}
fn target_look(relative: f32) -> f32 {
    if relative > 0.24 {
        2.0
    } else if relative < -0.24 {
        0.0
    } else {
        1.0
    }
}
fn mouth_shape(pose: slofox::audio::SpeechPose) -> (f32, f32, f32) {
    let jaw = pose.jaw_open.clamp(0.0, 1.0);
    let width = (1.0 - 0.18 * pose.lip_round + 0.12 * pose.lip_wide).clamp(0.75, 1.25);
    (jaw, width, 0.66 + 0.34 * jaw)
}
type NonArt = (Without<ArtRig>, Without<ArtLayer>);
type HostQuery<'w, 's> =
    Query<'w, 's, (&'static Host, &'static Transform, &'static Children), NonArt>;
type HeadQuery<'w, 's> = Query<'w, 's, (&'static AnimatedPart, &'static Transform), NonArt>;
type CameraQuery<'w, 's> =
    Query<'w, 's, &'static Transform, (With<StudioCamera>, Without<ArtRig>, Without<ArtLayer>)>;
type LayerQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (With<ArtLayer>, Without<ArtRig>),
>;
#[derive(SystemParam)]
pub(crate) struct ArtQueries<'w, 's> {
    roots: Query<
        'w,
        's,
        (
            &'static ChildOf,
            &'static mut Transform,
            &'static mut Visibility,
            &'static mut ArtRig,
        ),
        Without<ArtLayer>,
    >,
    hosts: HostQuery<'w, 's>,
    heads: HeadQuery<'w, 's>,
    cameras: CameraQuery<'w, 's>,
    layers: LayerQuery<'w, 's>,
    original: Query<'w, 's, &'static mut Visibility, NonArt>,
}

pub(crate) fn update(
    time: Res<Time>,
    mut session: ResMut<Session>,
    server: Res<AssetServer>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut q: ArtQueries,
    mut was_active: Local<bool>,
) {
    use super::cartoon::Status;
    if session.art_status != Status::Unavailable {
        let mut roots = 0;
        let mut ready = true;
        let mut failed = false;
        for (_, _, _, rig) in &q.roots {
            roots += 1;
            for v in &rig.views {
                for id in [v.idle_image.id(), v.mouth_image.id()] {
                    ready &= server.is_loaded_with_dependencies(id);
                    failed |= matches!(server.load_state(id), LoadState::Failed(_));
                }
            }
        }
        session.art_status = if failed {
            Status::Invalid
        } else if ready && roots == 2 {
            Status::Ready
        } else {
            Status::Loading
        };
    }
    let active = session.options.cartoon_art && session.art_status == Status::Ready;
    if active != *was_active {
        for (_, _, children) in &q.hosts {
            for child in children.iter() {
                if let Ok(mut v) = q.original.get_mut(child) {
                    *v = if active {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                }
            }
        }
        if active {
            eprintln!("Artwork avatars: all three gaze directions ready for both hosts");
        }
        *was_active = active;
    }
    let mut yaw = [0.0; 2];
    for (p, t) in &q.heads {
        if matches!(p.kind, PartKind::Head) {
            yaw[p.host] = t.rotation.to_euler(EulerRot::XYZ).1;
        }
    }
    let cam = q.cameras.iter().next().map(|t| t.translation);
    for (parent, mut root, mut visible, mut rig) in &mut q.roots {
        *visible = if active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if !active {
            continue;
        }
        let index = rig.index;
        let pose = session.poses[index];
        let (jaw, width, height) = mouth_shape(pose);
        let Ok((_, host, _)) = q.hosts.get(parent.parent()) else {
            continue;
        };
        let camera_yaw = cam.map_or(0.0, |p| {
            let v = p - host.translation;
            v.x.atan2(v.z)
        });
        let local_camera_yaw = camera_yaw - host.rotation.to_euler(EulerRot::XYZ).1;
        root.rotation = Quat::from_rotation_y(local_camera_yaw);
        let relative = yaw[index] - if session.camera == 0 { 0.0 } else { camera_yaw };
        let target = target_look(relative);
        let delta = time.delta_secs() * 5.0;
        rig.look += (target - rig.look).clamp(-delta, delta);
        let lower = rig.look.floor().clamp(0.0, 2.0) as usize;
        let upper = (lower + 1).min(2);
        let blend = smoothstep(rig.look - lower as f32);
        let face_anchor = rig.views[lower]
            .face_anchor
            .lerp(rig.views[upper].face_anchor, blend);
        let mouth_anchor = rig.views[lower]
            .mouth_rest
            .translation
            .truncate()
            .lerp(rig.views[upper].mouth_rest.translation.truncate(), blend);
        let phase = time.elapsed_secs() + index as f32 * 1.83;
        let blink_phase = phase.rem_euclid(4.7);
        let blink = if blink_phase < 0.16 {
            (blink_phase / 0.16 * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        for (i, v) in rig.views.iter().enumerate() {
            let weight = view_weight(i, lower, upper, blend);
            let z = if i == lower { 0.0 } else { 0.004 };
            let head_shift = face_anchor - v.face_anchor;
            let mouth_shift = mouth_anchor - v.mouth_rest.translation.truncate();
            if let Ok((mut t, mut vis)) = q.layers.get_mut(v.idle) {
                t.translation.z = z;
                *vis = if weight > 0.001 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if let Ok((mut t, mut vis)) = q.layers.get_mut(v.mouth) {
                *t = v.mouth_rest;
                t.translation.x += mouth_shift.x;
                t.translation.y += mouth_shift.y - jaw * 0.012;
                t.translation.z += z;
                t.scale.x *= width;
                t.scale.y *= height;
                *vis = if weight > 0.001 && jaw > 0.015 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            if let Some(mut mat) = materials.get_mut(&v.idle_material) {
                mat.base_color = Color::srgba(1.0, 1.0, 1.0, weight);
            }
            if let Some(mut mat) = materials.get_mut(&v.mouth_material) {
                mat.base_color = Color::srgba(1.0, 1.0, 1.0, weight * smoothstep(jaw / 0.26));
            }
            if weight > 0.001
                && let Some(mut mesh) = meshes.get_mut(&v.mesh)
                && let Some(VertexAttributeValues::Float32x3(positions)) =
                    mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
            {
                for (p, r) in positions.iter_mut().zip(&v.vertices) {
                    *p = r.rest;
                    let shift =
                        head_shift * r.head_weight + (mouth_shift - head_shift) * r.jaw_weight;
                    p[0] += shift.x;
                    p[1] += shift.y - 0.022 * jaw * r.jaw_weight
                        + 0.55 * blink * r.eye_weight * r.eye_delta;
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_fade_transitions_have_no_abrupt_outgoing_silhouette() {
        for blend in [0.0, 0.1, 0.5, 0.9, 1.0] {
            assert_eq!(view_weight(0, 0, 1, blend), 1.0 - blend);
            assert_eq!(view_weight(1, 0, 1, blend), blend);
            assert_eq!(view_weight(2, 0, 1, blend), 0.0);
        }
        for index in 0..3 {
            assert_eq!(view_weight(index, 0, 1, 1.0), view_weight(index, 1, 2, 0.0));
            assert_eq!(view_weight(index, 1, 2, 1.0), view_weight(index, 2, 2, 0.0));
        }
    }
    #[test]
    fn bundled_art_has_all_six_valid_views_and_twelve_images() {
        let art = ArtConfig::bundled().expect("bundled illustrations must be valid");
        for host in &art.hosts {
            for view in host {
                assert!(view.idle.starts_with(BUNDLED_PREFIX));
                assert!(view.speech.starts_with(BUNDLED_PREFIX));
            }
        }
        for (_, bytes) in BUNDLED_PNGS {
            assert!(
                Image::from_buffer(
                    bytes,
                    bevy::image::ImageType::Extension("png"),
                    bevy::image::CompressedImageFormats::NONE,
                    true,
                    bevy::image::ImageSampler::linear(),
                    RenderAssetUsages::default()
                )
                .is_ok()
            );
        }
    }
    #[test]
    fn art_look_changes_direction_and_mouth_responds_to_formants() {
        assert_eq!(
            [target_look(-0.5), target_look(0.0), target_look(0.5)],
            [0.0, 1.0, 2.0]
        );
        let closed = mouth_shape(slofox::audio::SpeechPose {
            jaw_open: 0.0,
            lip_round: 0.0,
            lip_wide: 0.0,
        });
        let round = mouth_shape(slofox::audio::SpeechPose {
            jaw_open: 0.7,
            lip_round: 0.9,
            lip_wide: 0.0,
        });
        let wide = mouth_shape(slofox::audio::SpeechPose {
            jaw_open: 0.7,
            lip_round: 0.0,
            lip_wide: 0.9,
        });
        assert_eq!(closed.0, 0.0);
        assert!(round.1 < wide.1);
        assert!(round.2 > closed.2);
    }
    #[test]
    fn lower_face_deformation_excludes_body() {
        let rect = Rect {
            left: 0.1,
            top: 0.0,
            right: 0.9,
            bottom: 0.98,
        };
        let face = Rect {
            left: 0.35,
            top: 0.1,
            right: 0.65,
            bottom: 0.41,
        };
        let mouth = Rect {
            left: 0.44,
            top: 0.30,
            right: 0.56,
            bottom: 0.37,
        };
        let (_, v) = mesh_grid(rect, rect, |p| p, Some((face, mouth)), GRID, false);
        assert!(v.iter().any(|p| p.jaw_weight > 0.8));
        assert!(
            v.iter()
                .filter(|p| p.rest[1] > 0.6)
                .all(|p| p.jaw_weight == 0.0)
        );
        assert!(v.iter().any(|p| p.eye_weight > 0.5));
    }
}
