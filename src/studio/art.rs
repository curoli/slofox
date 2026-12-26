//! Artwork-based (2.5D) avatars in the existing 3D studio.
use super::{AnimatedPart, Host, PartKind, StudioCamera};
use crate::Session;
use bevy::{
    asset::{LoadState, RenderAssetUsages},
    ecs::system::SystemParam,
    math::Affine3A,
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
use serde_json::Value;
use std::path::{Path, PathBuf};
const NAMES: [&str; 2] = ["jati", "oli"];
const LOOKS: [&str; 3] = ["left", "front", "right"];
const REFINED_LOOKS: [&str; 5] = ["left", "mid-left", "front", "mid-right", "right"];
const GRID: usize = 48;
const LANDMARKS: usize = 10;
// These generated character illustrations are released with Slofox under
// MIT OR Apache-2.0. No source photographs or private GLB files are included.
const BUNDLED_MANIFEST: &[u8] = include_bytes!("../../assets/avatars/cartoon/art.json");
const BUNDLED_PNGS: [(&str, &[u8]); 20] = [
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
    (
        "jati-art-mid-left-idle.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-mid-left-idle.png"),
    ),
    (
        "jati-art-mid-left-speech.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-mid-left-speech.png"),
    ),
    (
        "jati-art-mid-right-idle.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-mid-right-idle.png"),
    ),
    (
        "jati-art-mid-right-speech.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-mid-right-speech.png"),
    ),
    (
        "oli-art-mid-left-idle.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-left-idle.png"),
    ),
    (
        "oli-art-mid-left-speech.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-left-speech.png"),
    ),
    (
        "oli-art-mid-right-idle.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-right-idle.png"),
    ),
    (
        "oli-art-mid-right-speech.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-right-speech.png"),
    ),
];
const BUNDLED_MASKS: [(&str, &[u8]); 10] = [
    (
        "jati-art-left-layers.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-left-layers.png"),
    ),
    (
        "jati-art-mid-left-layers.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-mid-left-layers.png"),
    ),
    (
        "jati-art-front-layers.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-front-layers.png"),
    ),
    (
        "jati-art-mid-right-layers.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-mid-right-layers.png"),
    ),
    (
        "jati-art-right-layers.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-right-layers.png"),
    ),
    (
        "oli-art-left-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-left-layers.png"),
    ),
    (
        "oli-art-mid-left-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-left-layers.png"),
    ),
    (
        "oli-art-front-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-layers.png"),
    ),
    (
        "oli-art-mid-right-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-right-layers.png"),
    ),
    (
        "oli-art-right-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-right-layers.png"),
    ),
];
const BUNDLED_PREFIX: &str = "embedded://slofox/cartoon/";
const BLEND_SHADER: &str = "embedded://slofox/cartoon/art_blend.wgsl";
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub(crate) struct ArtBlend {
    #[uniform(100)]
    params: Vec4,
    #[texture(101)]
    #[sampler(102)]
    from_image: Handle<Image>,
    #[texture(103)]
    #[sampler(104)]
    to_image: Handle<Image>,
    // 0 is the original unmasked artwork; 1..=5 are exclusive semantic layers.
    #[uniform(105)]
    layer: Vec4,
    #[texture(106)]
    mask_from: Handle<Image>,
    #[texture(107)]
    mask_to: Handle<Image>,
    #[texture(108)]
    #[sampler(109)]
    front_image: Handle<Image>,
    #[texture(110)]
    front_mask: Handle<Image>,
}
impl MaterialExtension for ArtBlend {
    fn fragment_shader() -> ShaderRef {
        BLEND_SHADER.into()
    }
}
pub(crate) type ArtMaterial = ExtendedMaterial<StandardMaterial, ArtBlend>;

pub(crate) fn register_bundled_art(app: &mut App) {
    let registry = app
        .world()
        .resource::<bevy::asset::io::embedded::EmbeddedAssetRegistry>();
    let shader_path = Path::new("slofox/cartoon/art_blend.wgsl");
    registry.insert_asset(
        PathBuf::from("src/studio/art_blend.wgsl"),
        shader_path,
        include_bytes!("art_blend.wgsl"),
    );
    for (name, bytes) in BUNDLED_PNGS.into_iter().chain(BUNDLED_MASKS) {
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
    landmarks: [Vec2; LANDMARKS],
    contour: Option<ContourGuides>,
}
#[derive(Clone)]
struct ContourGuides {
    outer: Vec<[f32; 4]>,
    inner: Option<Vec<[f32; 2]>>,
}
const SKIN_LEFT: usize = 15;
const SKIN_RIGHT: usize = 33;
fn default_landmarks(face: Rect, mouth: Rect) -> [Vec2; LANDMARKS] {
    [
        face.sample(0.5, 0.12),
        face.sample(0.30, 0.43),
        face.sample(0.70, 0.43),
        face.sample(0.50, 0.65),
        mouth.sample(0.12, 0.50),
        mouth.sample(0.88, 0.50),
        face.sample(0.50, 0.96),
        face.sample(0.12, 0.65),
        face.sample(0.88, 0.65),
        mouth.center(),
    ]
}
pub(crate) struct ArtConfig {
    hosts: [Vec<ViewSpec>; 2],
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
        let manifest = super::cartoon::read_bounded(&directory.join("art.json"), 64 * 1024)?;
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
        let count = NAMES.iter().all(|name| {
            json["hosts"][*name].get("mid-left").is_some()
                && json["hosts"][*name].get("mid-right").is_some()
        });
        // A legacy three-view manifest remains valid. Midpoint sets are
        // selected atomically for both hosts, never partially.
        let looks: &[&str] = if count { &REFINED_LOOKS } else { &LOOKS };
        if !count
            && NAMES.iter().any(|name| {
                json["hosts"][*name].get("mid-left").is_some()
                    || json["hosts"][*name].get("mid-right").is_some()
            })
        {
            return None;
        }
        for name in NAMES {
            let mut views = Vec::new();
            for &look in looks {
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
                let mut landmarks = default_landmarks(face, idle_patch);
                if let Some(points) = spec.get("landmarks") {
                    let points = points.as_array()?;
                    if points.len() != LANDMARKS - 1 {
                        return None;
                    }
                    for (dst, point) in landmarks.iter_mut().zip(points) {
                        let pair = point.as_array()?;
                        if pair.len() != 2 {
                            return None;
                        }
                        let x = pair[0].as_f64()? as f32;
                        let y = pair[1].as_f64()? as f32;
                        if !x.is_finite()
                            || !y.is_finite()
                            || !(0.0..=1.0).contains(&x)
                            || !(0.0..=1.0).contains(&y)
                        {
                            return None;
                        }
                        *dst = Vec2::new(x, y);
                    }
                }
                let contour = if let Some(value) = spec.get("contour") {
                    let rows = value.as_array()?;
                    if rows.len() != GRID + 1 {
                        return None;
                    }
                    let mut contour = Vec::with_capacity(GRID + 1);
                    for row in rows {
                        let row = row.as_array()?;
                        if row.len() != 4 {
                            return None;
                        }
                        let mut values = [0.0; 4];
                        for (dst, v) in values.iter_mut().zip(row) {
                            *dst = v.as_f64()? as f32;
                        }
                        if values
                            .iter()
                            .any(|v| !v.is_finite() || !(0.0..=1.0).contains(v))
                            || values[0] < bounds.left - 0.00001
                            || values[3] > bounds.right + 0.00001
                            || values.windows(2).any(|p| p[0] > p[1])
                            || values[2] - values[1] < 0.0001
                        {
                            return None;
                        }
                        contour.push(values);
                    }
                    let inner = if let Some(value) = spec.get("inner_contour") {
                        let rows = value.as_array()?;
                        if rows.len() != GRID + 1 {
                            return None;
                        }
                        let mut inner = Vec::with_capacity(GRID + 1);
                        for (row, outer) in rows.iter().zip(&contour) {
                            let row = row.as_array()?;
                            if row.len() != 2 {
                                return None;
                            }
                            let left = row[0].as_f64()? as f32;
                            let right = row[1].as_f64()? as f32;
                            if !left.is_finite()
                                || !right.is_finite()
                                || left < outer[1]
                                || right > outer[2]
                                || right <= left
                            {
                                return None;
                            }
                            inner.push([left, right]);
                        }
                        Some(inner)
                    } else {
                        None
                    };
                    Some(ContourGuides {
                        outer: contour,
                        inner,
                    })
                } else {
                    if spec.get("inner_contour").is_some() {
                        return None;
                    }
                    None
                };
                views.push(ViewSpec {
                    idle: format!("{prefix}{idle}"),
                    speech: format!("{prefix}{speech}"),
                    aspect: w as f32 / h as f32,
                    anchor_x,
                    bounds,
                    face,
                    idle_patch,
                    speech_patch,
                    landmarks,
                    contour,
                });
            }
            if views.iter().any(|v| v.contour.is_some())
                && views.iter().any(|v| v.contour.is_none())
            {
                return None;
            }
            let has_inner = |v: &ViewSpec| v.contour.as_ref().is_some_and(|c| c.inner.is_some());
            if views.iter().any(has_inner) && !views.iter().all(has_inner) {
                return None;
            }
            hosts.push(views);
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
    look_target: f32,
    look_start: f32,
    look_elapsed: f32,
    views: Vec<ArtView>,
    body_mesh: Handle<Mesh>,
    mouth_mesh: Handle<Mesh>,
    body_material: Handle<ArtMaterial>,
    mouth_material: Handle<ArtMaterial>,
    mouth_entity: Entity,
    layered: Option<LayeredRig>,
}
struct LayeredRig {
    materials: [Handle<ArtMaterial>; 5],
    arm_mesh: Handle<Mesh>,
    gesture: super::gestures::GestureState,
}
struct ArtView {
    spec: ViewSpec,
    idle_image: Handle<Image>,
    mouth_image: Handle<Image>,
    mask: Option<Handle<Image>>,
    mouth_rest: Transform,
    landmarks: [Vec2; LANDMARKS],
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
fn smoothstep(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
fn fitted(view: &ViewSpec, uv: Vec2) -> Vec2 {
    // Put the cut edge below the tabletop, while preserving the upper-body
    // height. The opaque desk then occludes the edge in all camera angles.
    let height = 1.20 / view.bounds.height();
    Vec2::new(
        (uv.x - view.anchor_x) * height * view.aspect,
        0.020 + (view.bounds.bottom - uv.y) * height,
    )
}
// Column 1 and GRID-1 are the observed left/right opaque silhouette.
// The two outer strips retain the antialias fringe and any sub-row detail.
fn contour_x(row: [f32; 4], inner: Option<[f32; 2]>, column: usize) -> f32 {
    match (column, inner) {
        (0, _) => row[0],
        (GRID, _) => row[3],
        (_, None) => row[1] + (row[2] - row[1]) * (column - 1) as f32 / (GRID - 2) as f32,
        (_, Some(skin)) => {
            let (a, b, start, end) = if column <= SKIN_LEFT {
                (row[1], skin[0], 1, SKIN_LEFT)
            } else if column <= SKIN_RIGHT {
                (skin[0], skin[1], SKIN_LEFT, SKIN_RIGHT)
            } else {
                (skin[1], row[2], SKIN_RIGHT, GRID - 1)
            };
            a + (b - a) * (column - start) as f32 / (end - start) as f32
        }
    }
}
fn mesh_grid(
    region: Rect,
    uv_rect: Rect,
    fit: impl Fn(Vec2) -> Vec2,
    face: Option<(Rect, Rect)>,
    steps: usize,
    feather: bool,
    contour: Option<&ContourGuides>,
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
            let mut u = region.sample(tx, ty);
            let mut uv = uv_rect.sample(tx, ty);
            if let Some(rows) = contour {
                // Body geometry and texture use identical source coordinates.
                // Row heights are monotone; the mapped columns remain ordered.
                u.x = contour_x(rows.outer[y], rows.inner.as_ref().map(|inner| inner[y]), x);
                uv = u;
            }
            let p = fit(u);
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
                // The affine facial correction is local to the interior of
                // the face. In particular it must never move silhouette
                // vertices, or any of the antialias/transparent border.
                let interior = smoothstep((u.x - face.left) / (face.width() * 0.10))
                    * smoothstep((face.right - u.x) / (face.width() * 0.10))
                    * smoothstep((u.y - face.top) / (face.height() * 0.10))
                    * smoothstep((face.bottom + 0.025 - u.y) / (face.height() * 0.10));
                // The neck is not part of a moving face. In particular the
                // fitted chin landmarks must not extrapolate into the neck.
                let interior = if contour.is_some_and(|c| c.inner.is_some()) {
                    interior * (1.0 - smoothstep((u.y - mouth.center().y) / 0.055))
                } else {
                    interior
                };
                // The internal guides are also geometric constraints. Do
                // not allow MLS, jaw or blink to move the hair/skin or collar
                // interface. Facial expression is confined to the skin band.
                let skin_weight = if contour.is_some_and(|c| c.inner.is_some()) {
                    if x > SKIN_LEFT && x < SKIN_RIGHT {
                        smoothstep((x - SKIN_LEFT).min(SKIN_RIGHT - x) as f32 / 3.0)
                    } else {
                        0.0
                    }
                } else {
                    1.0
                };
                let head = if contour.is_some() {
                    let edge_columns = x.min(steps - x).saturating_sub(1);
                    interior * smoothstep(edge_columns as f32 / 4.0)
                } else {
                    interior
                };
                (
                    xmask * ymask * skin_weight,
                    eye_mask * skin_weight,
                    eye_center_y - p.y,
                    head * skin_weight,
                )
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
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, uvs.clone())
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices));
    (mesh, deform)
}
fn art_material(materials: &mut Assets<ArtMaterial>, image: Handle<Image>) -> Handle<ArtMaterial> {
    materials.add(ExtendedMaterial {
        base: StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        },
        extension: ArtBlend {
            params: Vec4::new(0.0, 1.0, 0.0, 0.0),
            from_image: image.clone(),
            to_image: image.clone(),
            layer: Vec4::ZERO,
            mask_from: image.clone(),
            mask_to: image.clone(),
            front_image: image.clone(),
            front_mask: image,
        },
    })
}
pub(super) fn spawn_host(
    commands: &mut Commands,
    parent: Entity,
    index: usize,
    (config, use_layers): (&ArtConfig, bool),
    server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ArtMaterial>,
) {
    // Layer boundaries were authored for the exact bundled drawings. Never
    // attach them to a custom artwork manifest with unknown proportions.
    let use_layers = use_layers
        && config.hosts[index].len() == 5
        && config.hosts[index]
            .iter()
            .all(|v| v.idle.starts_with(BUNDLED_PREFIX));
    let root = commands
        .spawn((
            Transform::from_xyz(0.0, 0.0, 0.16),
            Visibility::Hidden,
            ChildOf(parent),
        ))
        .id();
    let views: Vec<_> = config.hosts[index]
        .iter()
        .map(|spec| {
            let (_, vertices) = mesh_grid(
                spec.bounds,
                spec.bounds,
                |uv| fitted(spec, uv),
                Some((spec.face, spec.idle_patch)),
                GRID,
                false,
                spec.contour.as_ref(),
            );
            let center = fitted(spec, spec.idle_patch.center());
            ArtView {
                spec: spec.clone(),
                idle_image: server.load(spec.idle.clone()),
                mouth_image: server.load(spec.speech.clone()),
                mask: use_layers
                    .then(|| server.load(spec.idle.replace("-idle.png", "-layers.png"))),
                mouth_rest: Transform::from_xyz(center.x, center.y, 0.002),
                landmarks: spec.landmarks.map(|p| fitted(spec, p)),
                vertices,
            }
        })
        .collect();
    let center_view = views.len() / 2;
    let spec = &views[center_view].spec;
    let (body, _) = mesh_grid(
        spec.bounds,
        spec.bounds,
        |uv| fitted(spec, uv),
        Some((spec.face, spec.idle_patch)),
        GRID,
        false,
        spec.contour.as_ref(),
    );
    let center = fitted(spec, spec.idle_patch.center());
    let (mouth, _) = mesh_grid(
        spec.idle_patch,
        spec.speech_patch,
        |uv| fitted(spec, uv) - center,
        None,
        12,
        true,
        None,
    );
    let arm_mesh = use_layers.then(|| meshes.add(body.clone()));
    let body_mesh = meshes.add(body);
    let mouth_mesh = meshes.add(mouth);
    let body_material = art_material(materials, views[center_view].idle_image.clone());
    let mouth_material = art_material(materials, views[center_view].mouth_image.clone());
    if use_layers {
        // Transparent objects are sorted by their mesh centers (including
        // the raised forearms). A small geometric offset alone cannot ensure
        // the mouth is drawn after all five layers at every camera angle.
        materials.get_mut(&mouth_material).unwrap().base.depth_bias = 0.75;
    }
    commands.spawn((
        ArtLayer,
        Mesh3d(body_mesh.clone()),
        MeshMaterial3d(body_material.clone()),
        Transform::default(),
        if use_layers {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        },
        ChildOf(root),
    ));
    let layered = if use_layers {
        let mask = views[center_view].mask.as_ref().unwrap();
        let layer_materials = std::array::from_fn(|i| {
            let material = art_material(materials, views[center_view].idle_image.clone());
            let mut m = materials.get_mut(&material).unwrap();
            m.extension.layer.x = (i + 1) as f32;
            m.extension.mask_from = mask.clone();
            m.extension.mask_to = mask.clone();
            m.extension.front_image = views[center_view].idle_image.clone();
            m.extension.front_mask = mask.clone();
            material
        });
        let arm_mesh = arm_mesh.expect("layered artwork has a forearm mesh");
        // Rear hair / ears, torso and upper arms, front hair / face, left and right forearm.
        for (i, material) in layer_materials.iter().enumerate() {
            // Keep the original continuous surface at the elbow joins.
            // Only the two forearm labels use the additionally supported
            // hand mesh: clothing must not be dragged onto the tabletop.
            commands.spawn((
                ArtLayer,
                Name::new(
                    [
                        "Rear hair and ears",
                        "Neck, torso and upper arms",
                        "Face and front hair",
                        "Image-left forearm",
                        "Image-right forearm",
                    ][i],
                ),
                Mesh3d(if i >= 3 {
                    arm_mesh.clone()
                } else {
                    body_mesh.clone()
                }),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::Inherited,
                ChildOf(root),
            ));
        }
        Some(LayeredRig {
            materials: layer_materials,
            arm_mesh,
            gesture: Default::default(),
        })
    } else {
        None
    };
    let mouth_entity = commands
        .spawn((
            ArtLayer,
            Name::new("Mouth overlay"),
            Mesh3d(mouth_mesh.clone()),
            MeshMaterial3d(mouth_material.clone()),
            views[center_view].mouth_rest,
            Visibility::Hidden,
            ChildOf(root),
        ))
        .id();
    commands.entity(root).insert(ArtRig {
        index,
        look: 1.0,
        look_target: 1.0,
        look_start: 1.0,
        look_elapsed: 0.0,
        views,
        body_mesh,
        mouth_mesh,
        body_material,
        mouth_material,
        mouth_entity,
        layered,
    });
}
fn unfit(spec: &ViewSpec, point: Vec2) -> Vec2 {
    let height = 1.20 / spec.bounds.height();
    Vec2::new(
        (point.x / (height * spec.aspect) + spec.anchor_x).clamp(0.0, 1.0),
        (spec.bounds.bottom - (point.y - 0.020) / height).clamp(0.0, 1.0),
    )
}
// Moving-least-squares inverse affine morph anchored at actual facial
// landmarks. It ensures both source photographs put the eyes, nose, mouth and
// chin at the same intermediate coordinates, rather than dissolving two faces.
fn mls_point(point: Vec2, target: &[Vec2; LANDMARKS], source: &[Vec2; LANDMARKS]) -> Vec2 {
    let mut weights = [0.0; LANDMARKS];
    let mut total = 0.0;
    for (i, p) in target.iter().enumerate() {
        let d = point.distance_squared(*p);
        if d < 1e-10 {
            return source[i];
        }
        weights[i] = 1.0 / (d + 0.00002);
        total += weights[i];
    }
    let mut pbar = Vec2::ZERO;
    let mut qbar = Vec2::ZERO;
    for i in 0..LANDMARKS {
        weights[i] /= total;
        pbar += target[i] * weights[i];
        qbar += source[i] * weights[i];
    }
    let mut pp0 = Vec2::ZERO;
    let mut pp1 = Vec2::ZERO;
    let mut qp0 = Vec2::ZERO;
    let mut qp1 = Vec2::ZERO;
    for i in 0..LANDMARKS {
        let p = target[i] - pbar;
        let q = source[i] - qbar;
        let w = weights[i];
        pp0 += p * (p.x * w);
        pp1 += p * (p.y * w);
        qp0 += q * (p.x * w);
        qp1 += q * (p.y * w);
    }
    let pp = Mat2::from_cols(pp0, pp1);
    let qp = Mat2::from_cols(qp0, qp1);
    if pp.determinant().abs() < 1e-9 {
        return point + qbar - pbar;
    }
    qbar + qp * pp.inverse() * (point - pbar)
}
fn sample_morphed(
    view: &ArtView,
    source_rest: Vec2,
    target_rest: Vec2,
    landmarks: &[Vec2; LANDMARKS],
    vertex: DeformVertex,
) -> Vec2 {
    if vertex.head_weight <= 0.00001 {
        return unfit(&view.spec, source_rest);
    }
    let mapped = mls_point(target_rest, landmarks, &view.landmarks);
    let source = if mapped.is_finite() {
        let correction = mapped - source_rest;
        let correction = if view
            .spec
            .contour
            .as_ref()
            .is_some_and(|c| c.inner.is_some())
        {
            let face_width = fitted(&view.spec, Vec2::new(view.spec.face.right, 0.0)).x
                - fitted(&view.spec, Vec2::new(view.spec.face.left, 0.0)).x;
            correction.clamp_length_max(face_width * 0.18)
        } else {
            correction
        };
        source_rest + correction * vertex.head_weight
    } else {
        source_rest
    };
    unfit(&view.spec, source)
}

// Elbow landmarks (image left/right, not anatomical handedness).
fn elbow_uv(index: usize, side: usize, view: usize) -> Vec2 {
    let (x, y) = match (index, side) {
        (0, 0) => (0.265, 0.817),
        (0, _) => (0.779, 0.817),
        (1, 0) => (if view == 4 { 0.219 } else { 0.185 }, 0.823),
        _ => (if view == 4 { 0.838 } else { 0.803 }, 0.823),
    };
    Vec2::new(x, y)
}

fn elbow_shift(point: Vec2, elbow: Vec2, direction: f32, drive: f32) -> Vec2 {
    // Anchor the shoulder and the trunk; only the immediate elbow
    // neighbourhood follows the upper arm. Both adjoining layers share it.
    let influence = smoothstep(1.0 - point.distance(elbow) / 0.16);
    Vec2::new(-direction * 0.021, 0.014) * drive * influence
}
fn forearm_point(point: Vec2, elbow: Vec2, side: usize, drive: f32) -> Vec3 {
    let direction = if side == 0 { 1.0 } else { -1.0 };
    let d = point - elbow;
    // At the cut line, the forearm and upper arm have the same location.
    // Gradually translate toward the hand, without rotating the seam.
    let weight = smoothstep((d.x * direction - 0.009) / 0.13);
    let shift = elbow_shift(point, elbow, direction, drive);
    // Keep the entire hand in one small translational gesture instead of
    // twisting individual fingers with a varying per-vertex rotation.
    let moved =
        point + shift + Vec2::new(-direction * 0.012 * drive, 0.038 + 0.085 * drive) * weight;
    // Forward at the wrist, anchored at the elbow behind the desk.
    moved.extend(0.14 * weight)
}

fn head_transition(front_y: f32) -> f32 {
    smoothstep((front_y - 0.57) / 0.28)
}

fn anchored_body_rest(front: Vec2, morph: Vec2) -> Vec2 {
    // All lower parts use the frontal shape, regardless of gaze. Transition
    // smoothly through the shoulders and neck into the full facial morph.
    let head = head_transition(front.y);
    front.lerp(morph, head)
}

fn wrist_uv(index: usize, side: usize, view: usize) -> Vec2 {
    let x = match (index, side) {
        (0, 0) => 0.42,
        (0, _) => 0.645,
        (1, 0) => {
            if view == 4 {
                0.377
            } else {
                0.335
            }
        }
        _ => {
            if view == 4 {
                0.75
            } else {
                0.715
            }
        }
    };
    Vec2::new(x, 0.94)
}
fn arm_influence(point: Vec2, elbow: Vec2, wrist: Vec2) -> f32 {
    let segment = wrist - elbow;
    let t = ((point - elbow).dot(segment) / segment.length_squared().max(1e-6)).clamp(0.0, 1.0);
    let distance = point.distance(elbow + t * segment);
    // Shared transition across the cut prevents a moving hand from
    // opening a hole in the unpainted torso underneath the original arm.
    let width = 1.0 - smoothstep((distance - 0.080) / 0.075);
    let below = smoothstep((elbow.y - point.y + 0.006) / 0.07);
    width * below
}
fn layered_point(point: Vec2, elbows: [Vec2; 2], wrists: [Vec2; 2], drives: [f32; 2]) -> Vec3 {
    let mut result = point.extend(0.0);
    for side in 0..2 {
        let direction = if side == 0 { 1.0 } else { -1.0 };
        let shift = elbow_shift(point, elbows[side], direction, drives[side]);
        let base = (point + shift).extend(0.0);
        let moved = forearm_point(point, elbows[side], side, drives[side]);
        let influence = arm_influence(point, elbows[side], wrists[side]);
        result += base - point.extend(0.0) + (moved - base) * influence;
    }
    result
}

// Keep each hand's distal region over the table by translating it as a
// whole, not flattening individual fingers onto the tabletop. Use world
// coordinates to keep the sampled fingertips in front of the rear edge
// even at side cameras. Feather each hand's correction near the cut seams.
struct TableSupport {
    world: Affine3A,
    inverse: Affine3A,
    wrists: [Vec2; 2],
    offsets: [Vec2; 2],
}
impl TableSupport {
    fn new(world: Affine3A, elbows: [Vec2; 2], wrists: [Vec2; 2], drives: [f32; 2]) -> Self {
        let offsets = std::array::from_fn(|side| {
            let mut min_y = f32::INFINITY;
            let mut min_z = f32::INFINITY;
            // The original drawing ends at local y=.02. Sample the full
            // width of the distal hand at that edge to determine its lift.
            for dx in [-0.065, 0.0, 0.065] {
                let p = Vec2::new(wrists[side].x + dx, 0.020);
                let p = world.transform_point3(layered_point(p, elbows, wrists, drives));
                min_y = min_y.min(p.y);
                min_z = min_z.min(p.z);
            }
            Vec2::new(
                (super::DESK_SURFACE_Y + 0.013 - min_y).max(0.0),
                (super::desk::BACK_EDGE_Z + 0.065 - min_z).max(0.0),
            )
        });
        Self {
            world,
            inverse: world.inverse(),
            wrists,
            offsets,
        }
    }

    fn torso_point(&self, rest: Vec2) -> Vec3 {
        // Camera-facing artwork can swing a lower corner in front of the
        // tabletop even when the host root is comfortably behind it. Keep
        // the cut-off garment behind the rear edge, with a soft transition
        // above the table; the forearms have their own supported geometry.
        let mut p = self.world.transform_point3(rest.extend(0.0));
        let clearance = smoothstep((p.y - super::DESK_SURFACE_Y - 0.015) / 0.10);
        let back = super::desk::BACK_EDGE_Z - 0.015;
        p.z -= (p.z - back).max(0.0) * (1.0 - clearance);
        self.inverse.transform_point3(p)
    }

    fn point(&self, rest: Vec2, moved: Vec3) -> Vec3 {
        let mut p = self.world.transform_point3(moved);
        let mut offset = Vec2::ZERO;
        for side in 0..2 {
            let delta = rest - self.wrists[side];
            let radius = Vec2::new(delta.x / 0.127, delta.y / 0.115).length();
            let weight = 1.0 - smoothstep((radius - 1.0) / 0.45);
            offset = offset.max(self.offsets[side] * weight);
        }
        p.y += offset.x;
        p.z += offset.y;
        self.inverse.transform_point3(p)
    }
}

fn gesture_drives(elapsed: f32, host: usize, engagement: f32, demo: Option<f32>) -> [f32; 2] {
    if let Some(gesture) = demo {
        return [
            (1.0 - (gesture - 1.0).abs()).max(0.0),
            (gesture - 1.0).max(0.0),
        ];
    }
    std::array::from_fn(|side| {
        let phase = elapsed * 1.25 + host as f32 * 1.31 + side as f32 * 2.4;
        let pulse = (0.5 + 0.5 * phase.sin()).powi(2);
        engagement * pulse
    })
}

fn update_blend(
    materials: &mut Assets<ArtMaterial>,
    handle: &Handle<ArtMaterial>,
    from: &Handle<Image>,
    to: &Handle<Image>,
    blend: f32,
    opacity: f32,
    prefer_from: Option<bool>,
) {
    if let Some(mut material) = materials.get_mut(handle) {
        material.extension.params = Vec4::new(
            blend,
            opacity,
            if prefer_from.is_some() { 1.0 } else { 0.0 },
            if prefer_from == Some(true) { 1.0 } else { 0.0 },
        );
        material.extension.from_image = from.clone();
        material.extension.to_image = to.clone();
    }
}
fn target_look(relative: f32) -> f32 {
    // Select a well-defined drawn pose; the in-between positions are rendered
    // continuously by the morph, rather than holding a partially blended face.
    if relative > 0.24 {
        2.0
    } else if relative < -0.24 {
        0.0
    } else {
        1.0
    }
}
fn gaze_target(relative: f32, previous: f32) -> f32 {
    // Hysteresis prevents an unstable gaze near a pose boundary.
    if previous == 2.0 && relative > 0.16 {
        2.0
    } else if previous == 0.0 && relative < -0.16 {
        0.0
    } else {
        target_look(relative)
    }
}

fn advance_look(start: f32, target: f32, elapsed: f32) -> f32 {
    // About 0.68 seconds per quarter turn: ample visible frames even at
    // 30 fps. Ease continuously through the authored midpoint.
    let distance = (target - start).abs();
    let duration = (distance * 0.68).max(0.20);
    let t = (elapsed.max(0.0) / duration).clamp(0.0, 1.0);
    let ease = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    start + (target - start) * ease
}

fn mouth_shape(pose: slofox::audio::SpeechPose, index: usize) -> (f32, f32, f32) {
    let jaw = pose.jaw_open.clamp(0.0, 1.0);
    if index == 0 {
        let width = (1.0 - 0.18 * pose.lip_round + 0.12 * pose.lip_wide).clamp(0.75, 1.25);
        return (jaw, width, 0.66 + 0.34 * jaw);
    }
    // Oli's source art contains a narrower opening. Emphasize quieter
    // syllables and expand the mouth downward without changing Jati's pose.
    let jaw = (1.0 - (1.0 - jaw).powf(1.7)).clamp(0.0, 1.0);
    let width = (1.0 - 0.32 * pose.lip_round + 0.18 * pose.lip_wide).clamp(0.68, 1.24);
    (jaw, width, 0.60 + 0.98 * jaw)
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
    mut materials: ResMut<Assets<ArtMaterial>>,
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
                for id in [v.idle_image.id(), v.mouth_image.id()]
                    .into_iter()
                    .chain(v.mask.iter().map(|m| m.id()))
                {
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
            eprintln!("Artwork avatars: all gaze keyframes ready for both hosts");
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
        let mut pose = session.poses[index];
        if rig.layered.is_some()
            && session.options.demo
            && let Some(jaw) = session.options.demo_jaw
        {
            pose.jaw_open = jaw;
        }
        let (jaw, width, height) = mouth_shape(pose, index);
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
        let desired = gaze_target(relative, rig.look_target);
        if desired != rig.look_target {
            rig.look_start = rig.look;
            rig.look_target = desired;
            rig.look_elapsed = 0.0;
        }
        rig.look_elapsed = (rig.look_elapsed + time.delta_secs()).min(2.0);
        rig.look = advance_look(rig.look_start, rig.look_target, rig.look_elapsed);
        // Deterministic inspection of the same production morph, without
        // routing audio or racing the synthetic conversation's turn timing.
        if session.options.demo
            && let Some(gaze) = session.options.demo_gaze
        {
            rig.look = gaze;
        }
        let last = rig.views.len() - 1;
        let key = (rig.look * last as f32 * 0.5).clamp(0.0, last as f32);
        let lower = key.floor() as usize;
        let upper = (lower + 1).min(last);
        // The global gaze already eases at each end. Do not pause at the
        // independently drawn intermediate keys.
        let blend = key - lower as f32;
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
        let drives = rig.layered.as_mut().map(|layered| {
            let engagement = layered.gesture.update(time.delta_secs(), pose.jaw_open);
            gesture_drives(
                time.elapsed_secs(),
                index,
                engagement,
                session.options.demo_gesture,
            )
        });
        let a = &rig.views[lower];
        let b = &rig.views[upper];
        let center_view = last / 2;
        let front = &rig.views[center_view];
        let elbows: [Vec2; 2] =
            std::array::from_fn(|side| fitted(&front.spec, elbow_uv(index, side, center_view)));
        let wrists: [Vec2; 2] =
            std::array::from_fn(|side| fitted(&front.spec, wrist_uv(index, side, center_view)));
        let landmarks = std::array::from_fn(|i| a.landmarks[i].lerp(b.landmarks[i], blend));
        let jaw_displacement = if index == 0 { 0.022 } else { 0.043 };
        // One mesh and a single fragment shader blend opaque overlapping
        // pixels correctly; unlike two translucent layers, the background
        // cannot show through the middle of the face during a turn.
        let mut arm_update = None;
        if let Some(mut mesh) = meshes.get_mut(&rig.body_mesh) {
            let mut positions = Vec::with_capacity(a.vertices.len());
            let mut uvs_a = Vec::with_capacity(a.vertices.len());
            let mut uvs_b = Vec::with_capacity(b.vertices.len());
            let mut front_data = rig
                .layered
                .as_ref()
                .map(|_| Vec::with_capacity(a.vertices.len()));
            for (vertex_index, (p0, p1)) in a.vertices.iter().zip(&b.vertices).enumerate() {
                let a_rest = Vec2::new(p0.rest[0], p0.rest[1]);
                let b_rest = Vec2::new(p1.rest[0], p1.rest[1]);
                let morph = a_rest.lerp(b_rest, blend);
                let rest = if rig.layered.is_some() {
                    let p = front.vertices[vertex_index].rest;
                    let p = Vec2::new(p[0], p[1]);
                    if let Some(data) = &mut front_data {
                        let uv = unfit(&front.spec, p);
                        data.push([uv.x, uv.y, head_transition(p.y), 1.0]);
                    }
                    anchored_body_rest(p, morph)
                } else {
                    morph
                };
                let jaw_weight = p0.jaw_weight + (p1.jaw_weight - p0.jaw_weight) * blend;
                let eye_weight = p0.eye_weight + (p1.eye_weight - p0.eye_weight) * blend;
                let eye_delta = p0.eye_delta + (p1.eye_delta - p0.eye_delta) * blend;
                positions.push([
                    rest.x,
                    rest.y - jaw_displacement * jaw * jaw_weight
                        + 0.55 * blink * eye_weight * eye_delta,
                    0.0,
                ]);
                if blend <= 0.0001 || lower == upper {
                    uvs_a.push(unfit(&a.spec, a_rest).to_array());
                    uvs_b.push(unfit(&b.spec, b_rest).to_array());
                } else {
                    uvs_a.push(sample_morphed(a, a_rest, morph, &landmarks, *p0).to_array());
                    uvs_b.push(sample_morphed(b, b_rest, morph, &landmarks, *p1).to_array());
                }
            }
            // The torso and forearms still share their continuous elbow
            // deformation. The latter use separately supported distal
            // geometry so a hand reaching forward cannot pull a patch of
            // dress or trousers onto the opaque desk.
            if let (Some(drives), Some(layered)) = (drives, &rig.layered) {
                let support = TableSupport::new(
                    host.compute_affine() * root.compute_affine(),
                    elbows,
                    wrists,
                    drives,
                );
                let mut arms = Vec::with_capacity(positions.len());
                for p in &mut positions {
                    let rest = Vec2::new(p[0], p[1]);
                    let moved = layered_point(rest, elbows, wrists, drives);
                    arms.push(support.point(rest, moved).to_array());
                    // The torso is not part of the distal gesture. Keep
                    // the original garment behind the table, sharing only
                    // the little elbow translation at the attachment.
                    let attached = rest
                        + elbow_shift(rest, elbows[0], 1.0, drives[0])
                        + elbow_shift(rest, elbows[1], -1.0, drives[1]);
                    *p = support.torso_point(attached).to_array();
                }
                arm_update = Some((
                    layered.arm_mesh.clone(),
                    arms,
                    uvs_a.clone(),
                    uvs_b.clone(),
                    front_data.clone(),
                ));
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs_a);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b);
            if let Some(data) = front_data {
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, data);
            }
        }
        if let Some((handle, arms, uvs_a, uvs_b, data)) = arm_update
            && let Some(mut arms_mesh) = meshes.get_mut(&handle)
        {
            arms_mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, arms);
            arms_mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs_a);
            arms_mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b);
            if let Some(data) = data {
                arms_mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, data);
            }
        }
        update_blend(
            &mut materials,
            &rig.body_material,
            &a.idle_image,
            &b.idle_image,
            blend,
            1.0,
            a.spec
                .contour
                .as_ref()
                .filter(|c| c.inner.is_some())
                .map(|_| lower.abs_diff(last / 2) <= upper.abs_diff(last / 2)),
        );
        if let (Some(layered), Some(ma), Some(mb)) = (&rig.layered, &a.mask, &b.mask) {
            for handle in &layered.materials {
                update_blend(
                    &mut materials,
                    handle,
                    &a.idle_image,
                    &b.idle_image,
                    blend,
                    1.0,
                    a.spec
                        .contour
                        .as_ref()
                        .filter(|c| c.inner.is_some())
                        .map(|_| lower.abs_diff(last / 2) <= upper.abs_diff(last / 2)),
                );
                if let Some(mut material) = materials.get_mut(handle) {
                    material.extension.mask_from = ma.clone();
                    material.extension.mask_to = mb.clone();
                }
            }
        }
        if let Some(mut mesh) = meshes.get_mut(&rig.mouth_mesh) {
            let mut positions = Vec::with_capacity(169);
            let mut uvs_a = Vec::with_capacity(169);
            let mut uvs_b = Vec::with_capacity(169);
            for y in 0..=12 {
                for x in 0..=12 {
                    let tx = x as f32 / 12.0;
                    let ty = y as f32 / 12.0;
                    let pa = fitted(&a.spec, a.spec.idle_patch.sample(tx, ty))
                        - a.mouth_rest.translation.truncate();
                    let pb = fitted(&b.spec, b.spec.idle_patch.sample(tx, ty))
                        - b.mouth_rest.translation.truncate();
                    let p = pa.lerp(pb, blend);
                    positions.push([p.x, p.y, 0.0]);
                    uvs_a.push(a.spec.speech_patch.sample(tx, ty).to_array());
                    uvs_b.push(b.spec.speech_patch.sample(tx, ty).to_array());
                }
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs_a);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b);
        }
        if let Ok((mut t, mut vis)) = q.layers.get_mut(rig.mouth_entity) {
            *t = Transform::from_xyz(
                mouth_anchor.x,
                mouth_anchor.y - jaw * if index == 0 { 0.012 } else { 0.024 },
                if rig.layered.is_some() { 0.005 } else { 0.002 },
            )
            .with_scale(Vec3::new(width, height, 1.0));
            *vis = if jaw > 0.015 {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
        update_blend(
            &mut materials,
            &rig.mouth_material,
            &a.mouth_image,
            &b.mouth_image,
            blend,
            smoothstep(jaw / if index == 0 { 0.26 } else { 0.19 }),
            None,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layered_torso_is_anchored_but_head_follows_gaze() {
        let front = Vec2::new(0.1, 0.3);
        assert_eq!(anchored_body_rest(front, front + Vec2::X * 0.1), front);
        let head = Vec2::new(0.1, 1.0);
        let target = head + Vec2::X * 0.1;
        assert_eq!(anchored_body_rest(head, target), target);
        assert!(
            BUNDLED_MASKS
                .iter()
                .all(|(_, bytes)| png_header_dimensions(bytes) == Some((768, 768)))
        );
    }
    #[test]
    fn forearm_stays_attached_and_moves_independently() {
        let elbow = Vec2::new(-0.2, 0.25);
        let hand = elbow + Vec2::new(0.2, -0.1);
        for drive in [0.0, 0.5, 1.0] {
            let moved_elbow = forearm_point(elbow, elbow, 0, drive);
            assert!(
                (moved_elbow.truncate() - (elbow + elbow_shift(elbow, elbow, 1.0, drive))).length()
                    < 1e-6
            );
            assert_eq!(moved_elbow.z, 0.0);
        }
        let idle = forearm_point(hand, elbow, 0, 0.0);
        let raised = forearm_point(hand, elbow, 0, 1.0);
        assert!(raised.y > idle.y && raised.z > 0.1);
        assert_eq!(gesture_drives(5.0, 0, 1.0, Some(0.0)), [0.0, 0.0]);
        assert_eq!(gesture_drives(5.0, 0, 1.0, Some(1.0)), [1.0, 0.0]);
        assert_eq!(gesture_drives(5.0, 0, 1.0, Some(2.0)), [0.0, 1.0]);
        let elbows = [Vec2::new(-0.3, 0.22), Vec2::new(0.3, 0.22)];
        let wrists = [Vec2::new(-0.1, 0.07), Vec2::new(0.1, 0.07)];
        let face = Vec2::new(0.0, 1.0);
        assert_eq!(
            layered_point(face, elbows, wrists, [1.0, 1.0]),
            face.extend(0.0)
        );
        assert_eq!(
            layered_point(wrists[1], elbows, wrists, [0.0, 0.0]),
            layered_point(wrists[1], elbows, wrists, [1.0, 0.0])
        );
    }

    #[test]
    fn supported_fingertips_stay_above_the_table_at_sampled_camera_angles() {
        let config = ArtConfig::bundled().unwrap();
        for (index, views) in config.hosts.iter().enumerate() {
            let view = &views[2];
            let elbows = std::array::from_fn(|side| fitted(view, elbow_uv(index, side, 2)));
            let wrists = std::array::from_fn(|side| fitted(view, wrist_uv(index, side, 2)));
            let host = super::super::host_rest(index);
            for yaw in [-0.85_f32, -0.4, 0.0, 0.4, 0.85] {
                let root =
                    Transform::from_xyz(0.0, 0.0, 0.16).with_rotation(Quat::from_rotation_y(yaw));
                let world = host.compute_affine() * root.compute_affine();
                for drives in [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.5, 0.5], [1.0, 1.0]] {
                    let support = TableSupport::new(world, elbows, wrists, drives);
                    for side in 0..2 {
                        for dx in [-0.035, 0.0, 0.035] {
                            let uv = Vec2::new(wrist_uv(index, side, 2).x + dx, view.bounds.bottom);
                            let point = fitted(view, uv);
                            let moved = layered_point(point, elbows, wrists, drives);
                            let p = world.transform_point3(support.point(point, moved));
                            assert!(
                                p.y >= super::super::DESK_SURFACE_Y + 0.007,
                                "host {index}, yaw {yaw}, hand {side}: {p:?}"
                            );
                            assert!(
                                p.z >= super::super::desk::BACK_EDGE_Z + 0.05,
                                "host {index}, yaw {yaw}, hand {side}: {p:?}"
                            );
                        }
                    }
                    // The obscured garment cut is behind the table, not a
                    // black or red patch protruding on top of it.
                    for x in [-0.35, -0.15, 0.0, 0.15, 0.35] {
                        let torso = world.transform_point3(support.torso_point(Vec2::new(x, 0.02)));
                        assert!(torso.z < super::super::desk::BACK_EDGE_Z - 0.014);
                    }
                    let face = Vec3::new(0.0, 1.0, 0.0);
                    assert!((support.point(face.truncate(), face) - face).length() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn normalized_alpha_blend_preserves_opaque_overlap() {
        for blend in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let overlap = 1.0 * (1.0 - blend) + 1.0 * blend;
            assert_eq!(overlap, 1.0);
            assert_eq!(1.0 * (1.0 - blend) + 0.0 * blend, 1.0 - blend);
        }
    }
    #[test]
    fn edge_aware_alpha_keeps_endpoints_and_opaque_overlap() {
        let alpha = |a: f32, b: f32, blend: f32| {
            let normal = a + (b - a) * blend;
            normal + (a.min(b) - normal) * 0.95 * 4.0 * blend * (1.0 - blend)
        };
        assert_eq!(alpha(0.2, 0.9, 0.0), 0.2);
        assert!((alpha(0.2, 0.9, 1.0) - 0.9).abs() < 0.000001);
        for blend in [0.0, 0.25, 0.5, 0.75, 1.0] {
            assert_eq!(alpha(1.0, 1.0, blend), 1.0);
        }
        assert!(alpha(0.0, 1.0, 0.5) < 0.03);
        assert!(alpha(1.0, 0.0, 0.5) < 0.03);
    }
    #[test]
    fn bundled_art_has_all_ten_valid_views_and_twenty_images() {
        let art = ArtConfig::bundled().expect("bundled illustrations must be valid");
        for host in &art.hosts {
            assert_eq!(host.len(), 5);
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
    fn oli_art_mouth_opens_more_without_changing_jati_or_silence() {
        let quiet = slofox::audio::SpeechPose {
            jaw_open: 0.15,
            lip_round: 0.1,
            lip_wide: 0.0,
        };
        let jati = mouth_shape(quiet, 0);
        let oli = mouth_shape(quiet, 1);
        assert_eq!(jati.0, quiet.jaw_open);
        assert!(oli.0 > jati.0);
        let loud = slofox::audio::SpeechPose {
            jaw_open: 0.9,
            ..quiet
        };
        assert!(mouth_shape(loud, 1).2 > 1.4);
        for host in 0..2 {
            assert_eq!(
                mouth_shape(slofox::audio::SpeechPose::default(), host).0,
                0.0
            );
        }
    }
    #[test]
    fn gaze_moves_through_intermediate_poses_without_threshold_jump() {
        assert_eq!(gaze_target(0.23, 1.0), 1.0);
        assert_eq!(gaze_target(0.25, 1.0), 2.0);
        assert_eq!(gaze_target(0.23, 2.0), 2.0);
        assert_eq!(gaze_target(0.15, 2.0), 1.0);
        let first = advance_look(1.0, 2.0, 1.0 / 30.0);
        assert!(first > 1.0 && first < 1.1);
        assert!((advance_look(1.0, 2.0, 0.34) - 1.5).abs() < 0.0001);
        let elapsed_30 = (0..20).fold(0.0, |t, _| t + 1.0 / 30.0);
        let elapsed_60 = (0..40).fold(0.0, |t, _| t + 1.0 / 60.0);
        assert!(
            (advance_look(1.0, 2.0, elapsed_30) - advance_look(1.0, 2.0, elapsed_60)).abs() < 0.001
        );
        assert_eq!(advance_look(1.0, 2.0, 0.68), 2.0);
    }
    #[test]
    fn affine_morph_maps_landmarks_to_the_same_intermediate_face() {
        let source = std::array::from_fn(|i| Vec2::new((i % 3) as f32 * 0.1, (i / 3) as f32 * 0.1));
        let destination = source.map(|p| p * Vec2::new(1.2, 0.8) + Vec2::new(0.03, -0.05));
        for i in 0..LANDMARKS {
            assert!(mls_point(destination[i], &destination, &source).distance(source[i]) < 0.0001);
        }
        let point = Vec2::new(0.16, 0.17);
        let expected = (point - Vec2::new(0.03, -0.05)) / Vec2::new(1.2, 0.8);
        assert!(mls_point(point, &destination, &source).distance(expected) < 0.001);
    }
    #[test]
    fn outer_and_inner_contour_vertices_interpolate_without_overshoot() {
        let art = ArtConfig::bundled().unwrap();
        for views in &art.hosts {
            let vertices = |spec: &ViewSpec| {
                mesh_grid(
                    spec.bounds,
                    spec.bounds,
                    |uv| fitted(spec, uv),
                    Some((spec.face, spec.idle_patch)),
                    GRID,
                    false,
                    spec.contour.as_ref(),
                )
                .1
            };
            for pair in views.windows(2) {
                let a = &pair[0];
                let b = &pair[1];
                let av = vertices(a);
                let bv = vertices(b);
                for t in [0.0, 0.125, 0.25, 0.5, 0.75, 0.875, 1.0] {
                    for row in 0..=GRID {
                        let offset = row * (GRID + 1);
                        let mut previous = f32::NEG_INFINITY;
                        for col in 0..=GRID {
                            let v = av[offset + col];
                            let w = bv[offset + col];
                            let x = v.rest[0] + (w.rest[0] - v.rest[0]) * t;
                            assert!(x >= previous - 0.000001, "folded contour row");
                            previous = x;
                            if matches!(col, 0 | 1 | SKIN_LEFT | SKIN_RIGHT | 47 | 48) {
                                assert_eq!(v.head_weight, 0.0);
                                assert_eq!(w.head_weight, 0.0);
                                assert_eq!(v.jaw_weight, 0.0);
                                assert_eq!(w.jaw_weight, 0.0);
                                assert_eq!(v.eye_weight, 0.0);
                                assert_eq!(w.eye_weight, 0.0);
                                assert!(x >= v.rest[0].min(w.rest[0]) - 0.000001);
                                assert!(x <= v.rest[0].max(w.rest[0]) + 0.000001);
                                let point = Vec2::new(v.rest[0], v.rest[1]);
                                let uv = unfit(a, point);
                                assert!(
                                    (uv.x
                                        - contour_x(
                                            a.contour.as_ref().unwrap().outer[row],
                                            a.contour
                                                .as_ref()
                                                .unwrap()
                                                .inner
                                                .as_ref()
                                                .map(|inner| inner[row]),
                                            col
                                        ))
                                    .abs()
                                        < 0.000001
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn malformed_or_incomplete_contour_guides_are_rejected() {
        let mut json: Value = serde_json::from_slice(BUNDLED_MANIFEST).unwrap();
        let parse = |value: &Value| {
            ArtConfig::parse(
                &serde_json::to_vec(value).unwrap(),
                BUNDLED_PREFIX,
                |name| {
                    let (_, bytes) = BUNDLED_PNGS.iter().find(|(file, _)| *file == name)?;
                    png_header_dimensions(bytes)
                },
            )
        };
        json["hosts"]["jati"]["front"]["contour"][0][1] = serde_json::json!(0.99);
        assert!(parse(&json).is_none());
        let mut json: Value = serde_json::from_slice(BUNDLED_MANIFEST).unwrap();
        json["hosts"]["jati"]["front"]
            .as_object_mut()
            .unwrap()
            .remove("contour");
        assert!(parse(&json).is_none());
    }
    #[test]
    fn invalid_inner_guides_cannot_cross_the_outer_contour() {
        let mut json: Value = serde_json::from_slice(BUNDLED_MANIFEST).unwrap();
        let parse = |value: &Value| {
            ArtConfig::parse(
                &serde_json::to_vec(value).unwrap(),
                BUNDLED_PREFIX,
                |name| {
                    let (_, bytes) = BUNDLED_PNGS.iter().find(|(file, _)| *file == name)?;
                    png_header_dimensions(bytes)
                },
            )
        };
        json["hosts"]["oli"]["left"]["inner_contour"][20][0] = serde_json::json!(0.0);
        assert!(parse(&json).is_none());
        let mut json: Value = serde_json::from_slice(BUNDLED_MANIFEST).unwrap();
        json["hosts"]["jati"]["right"]
            .as_object_mut()
            .unwrap()
            .remove("inner_contour");
        assert!(parse(&json).is_none());
    }
    #[test]
    fn artwork_cut_edge_is_below_table_height() {
        let art = ArtConfig::bundled().unwrap();
        for (host, views) in art.hosts.iter().enumerate() {
            let transform = super::super::host_rest(host);
            for view in views {
                let bottom = fitted(view, Vec2::new(view.anchor_x, view.bounds.bottom));
                let point = transform.transform_point(Vec3::new(bottom.x, bottom.y, 0.16));
                assert!(point.y < super::super::DESK_SURFACE_Y - 0.05);
                assert!(point.z < super::super::desk::BACK_EDGE_Z);
            }
        }
    }
    #[test]
    fn art_look_changes_direction_and_mouth_responds_to_formants() {
        assert_eq!(
            [target_look(-0.5), target_look(0.0), target_look(0.5)],
            [0.0, 1.0, 2.0]
        );
        let closed = mouth_shape(
            slofox::audio::SpeechPose {
                jaw_open: 0.0,
                lip_round: 0.0,
                lip_wide: 0.0,
            },
            0,
        );
        let round = mouth_shape(
            slofox::audio::SpeechPose {
                jaw_open: 0.7,
                lip_round: 0.9,
                lip_wide: 0.0,
            },
            0,
        );
        let wide = mouth_shape(
            slofox::audio::SpeechPose {
                jaw_open: 0.7,
                lip_round: 0.0,
                lip_wide: 0.9,
            },
            0,
        );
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
        let (_, v) = mesh_grid(rect, rect, |p| p, Some((face, mouth)), GRID, false, None);
        assert!(v.iter().any(|p| p.jaw_weight > 0.8));
        assert!(
            v.iter()
                .filter(|p| p.rest[1] > 0.6)
                .all(|p| p.jaw_weight == 0.0)
        );
        assert!(v.iter().any(|p| p.eye_weight > 0.5));
    }
}
