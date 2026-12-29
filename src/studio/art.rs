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
include!("oli_jaw_guides.rs");
include!("oli_face_sides.rs");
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
const OLI_SEATED_HEADS: [(&str, &[u8]); 5] = [
    (
        "oli-art-left-head.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-left-head.png"),
    ),
    (
        "oli-art-mid-left-head.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-left-head.png"),
    ),
    (
        "oli-art-front-head.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-head.png"),
    ),
    (
        "oli-art-mid-right-head.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-right-head.png"),
    ),
    (
        "oli-art-right-head.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-right-head.png"),
    ),
];
const OLI_SPLIT_HEADS: [(&str, &[u8]); 10] = [
    (
        "oli-art-left-face.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-left-face.png"),
    ),
    (
        "oli-art-left-rear.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-left-rear.png"),
    ),
    (
        "oli-art-mid-left-face.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-left-face.png"),
    ),
    (
        "oli-art-mid-left-rear.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-left-rear.png"),
    ),
    (
        "oli-art-front-face.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-face.png"),
    ),
    (
        "oli-art-front-rear.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-rear.png"),
    ),
    (
        "oli-art-mid-right-face.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-right-face.png"),
    ),
    (
        "oli-art-mid-right-rear.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-right-rear.png"),
    ),
    (
        "oli-art-right-face.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-right-face.png"),
    ),
    (
        "oli-art-right-rear.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-right-rear.png"),
    ),
];
// Physically separated standing heads. Classic retains its exact existing assets.
const SHORTS_SPLIT_HEADS: [(&str, &[u8]); 20] = [
    (
        "jati-art-left-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-left-shorts-face.png"),
    ),
    (
        "jati-art-left-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-left-shorts-rear.png"),
    ),
    (
        "jati-art-mid-left-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-mid-left-shorts-face.png"),
    ),
    (
        "jati-art-mid-left-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-mid-left-shorts-rear.png"),
    ),
    (
        "jati-art-front-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-front-shorts-face.png"),
    ),
    (
        "jati-art-front-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-front-shorts-rear.png"),
    ),
    (
        "jati-art-mid-right-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-mid-right-shorts-face.png"),
    ),
    (
        "jati-art-mid-right-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-mid-right-shorts-rear.png"),
    ),
    (
        "jati-art-right-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-right-shorts-face.png"),
    ),
    (
        "jati-art-right-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-right-shorts-rear.png"),
    ),
    (
        "oli-art-left-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-left-shorts-face.png"),
    ),
    (
        "oli-art-left-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-left-shorts-rear.png"),
    ),
    (
        "oli-art-mid-left-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-mid-left-shorts-face.png"),
    ),
    (
        "oli-art-mid-left-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-mid-left-shorts-rear.png"),
    ),
    (
        "oli-art-front-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-front-shorts-face.png"),
    ),
    (
        "oli-art-front-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-front-shorts-rear.png"),
    ),
    (
        "oli-art-mid-right-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-mid-right-shorts-face.png"),
    ),
    (
        "oli-art-mid-right-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-mid-right-shorts-rear.png"),
    ),
    (
        "oli-art-right-shorts-face.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-right-shorts-face.png"),
    ),
    (
        "oli-art-right-shorts-rear.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-right-shorts-rear.png"),
    ),
];
// Signed distance of the exact Shorts face alpha; stored in linear alpha.
const SHORTS_FACE_SDFS: [(&str, &[u8]); 10] = [
    (
        "jati-art-front-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-front-shorts-sdf.png"),
    ),
    (
        "jati-art-left-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-left-shorts-sdf.png"),
    ),
    (
        "jati-art-mid-left-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-mid-left-shorts-sdf.png"),
    ),
    (
        "jati-art-mid-right-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-mid-right-shorts-sdf.png"),
    ),
    (
        "jati-art-right-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/jati-art-right-shorts-sdf.png"),
    ),
    (
        "oli-art-front-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-front-shorts-sdf.png"),
    ),
    (
        "oli-art-left-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-left-shorts-sdf.png"),
    ),
    (
        "oli-art-mid-left-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-mid-left-shorts-sdf.png"),
    ),
    (
        "oli-art-mid-right-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-mid-right-shorts-sdf.png"),
    ),
    (
        "oli-art-right-shorts-sdf.png",
        include_bytes!("../../assets/avatars/shorts/oli-art-right-shorts-sdf.png"),
    ),
];
const OLI_SEATED_HEAD_MASKS: [(&str, &[u8]); 5] = [
    (
        "oli-art-left-head-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-left-head-layers.png"),
    ),
    (
        "oli-art-mid-left-head-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-left-head-layers.png"),
    ),
    (
        "oli-art-front-head-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-head-layers.png"),
    ),
    (
        "oli-art-mid-right-head-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-right-head-layers.png"),
    ),
    (
        "oli-art-right-head-layers.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-right-head-layers.png"),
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
const BUNDLED_LAYER_MOUTHS: [(&str, &[u8]); 6] = [
    (
        "jati-art-left-layer-mouth.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-left-layer-mouth.png"),
    ),
    (
        "jati-art-front-layer-mouth.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-front-layer-mouth.png"),
    ),
    (
        "jati-art-right-layer-mouth.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-right-layer-mouth.png"),
    ),
    (
        "oli-art-left-layer-mouth.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-left-layer-mouth.png"),
    ),
    (
        "oli-art-front-layer-mouth.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-layer-mouth.png"),
    ),
    (
        "oli-art-right-layer-mouth.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-right-layer-mouth.png"),
    ),
];
// Underpaint only the narrow, formerly hidden clothing under the forearms.
const BUNDLED_TORSO_UNDERPAINT: [(&str, &[u8]); 4] = [
    (
        "jati-art-front-underpaint.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-front-underpaint.png"),
    ),
    (
        "jati-art-front-underpaint-mask.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-front-underpaint-mask.png"),
    ),
    (
        "oli-art-front-underpaint.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-underpaint.png"),
    ),
    (
        "oli-art-front-underpaint-mask.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-underpaint-mask.png"),
    ),
];
const BUNDLED_ARM_OVERLAP: [(&str, &[u8]); 2] = [
    (
        "jati-art-front-arm-overlap.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-front-arm-overlap.png"),
    ),
    (
        "oli-art-front-arm-overlap.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-arm-overlap.png"),
    ),
];
const BUNDLED_MOUTH_CLEAN: [(&str, &[u8]); 10] = [
    (
        "jati-art-left-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-left-mouth-clean.png"),
    ),
    (
        "jati-art-mid-left-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-mid-left-mouth-clean.png"),
    ),
    (
        "jati-art-front-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-front-mouth-clean.png"),
    ),
    (
        "jati-art-mid-right-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-mid-right-mouth-clean.png"),
    ),
    (
        "jati-art-right-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/jati-art-right-mouth-clean.png"),
    ),
    (
        "oli-art-left-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-left-mouth-clean.png"),
    ),
    (
        "oli-art-mid-left-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-left-mouth-clean.png"),
    ),
    (
        "oli-art-front-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-front-mouth-clean.png"),
    ),
    (
        "oli-art-mid-right-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-mid-right-mouth-clean.png"),
    ),
    (
        "oli-art-right-mouth-clean.png",
        include_bytes!("../../assets/avatars/cartoon/oli-art-right-mouth-clean.png"),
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
    #[texture(111)]
    clean_from: Handle<Image>,
    #[texture(112)]
    clean_to: Handle<Image>,
    #[uniform(113)]
    clean_from_rect: Vec4,
    #[uniform(114)]
    clean_to_rect: Vec4,
    #[texture(115)]
    lips_from: Handle<Image>,
    #[texture(116)]
    lips_to: Handle<Image>,
    #[uniform(117)]
    lips_from_u: Vec4,
    #[uniform(118)]
    lips_from_v: Vec4,
    #[uniform(119)]
    lips_to_u: Vec4,
    #[uniform(120)]
    lips_to_v: Vec4,
    #[uniform(121)]
    lips_from_seam: Vec4,
    #[uniform(122)]
    lips_to_seam: Vec4,
    // Source upper-lip curvature for each view, lower-only opening and cavity depth.
    #[uniform(123)]
    lip_opening: Vec4,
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
    for (name, bytes) in BUNDLED_PNGS
        .into_iter()
        .chain(BUNDLED_MASKS)
        .chain(OLI_SEATED_HEADS)
        .chain(OLI_SPLIT_HEADS)
        .chain(SHORTS_SPLIT_HEADS)
        .chain(SHORTS_FACE_SDFS)
        .chain(OLI_SEATED_HEAD_MASKS)
        .chain(BUNDLED_LAYER_MOUTHS)
        .chain(BUNDLED_TORSO_UNDERPAINT)
        .chain(BUNDLED_MOUTH_CLEAN)
        .chain(BUNDLED_ARM_OVERLAP)
    {
        let asset_path = Path::new("slofox/cartoon").join(name);
        registry.insert_asset(
            PathBuf::from(if name.contains("-shorts-") {
                "assets/avatars/shorts"
            } else {
                "assets/avatars/cartoon"
            })
            .join(name),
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
    gaze: GazeMotion,
    views: Vec<ArtView>,
    body_mesh: Handle<Mesh>,
    mouth_mesh: Handle<Mesh>,
    body_material: Handle<ArtMaterial>,
    mouth_material: Handle<ArtMaterial>,
    mouth_entity: Entity,
    layered: Option<LayeredRig>,
}
struct LayeredRig {
    seated_body: Entity,
    materials: [Handle<ArtMaterial>; 5],
    arm_meshes: [Handle<Mesh>; 2],
    rear_mesh: Option<Handle<Mesh>>,
    gesture: super::gestures::GestureState,
    mouth: MouthVisibility,
}
struct ArtView {
    spec: ViewSpec,
    idle_image: Handle<Image>,
    split_face: Option<Handle<Image>>,
    split_rear: Option<Handle<Image>>,
    mouth_image: Handle<Image>,
    mask: Option<Handle<Image>>,
    clean_mouth: Option<Handle<Image>>,
    mouth_rest: Transform,
    source_corners: Option<[Vec2; 2]>,
    target_corners: Option<[Vec2; 2]>,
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
            front_mask: image.clone(),
            clean_from: image.clone(),
            clean_to: image.clone(),
            lips_from: image.clone(),
            lips_to: image,
            lips_from_u: Vec4::ZERO,
            lips_from_v: Vec4::ZERO,
            lips_to_u: Vec4::ZERO,
            lips_to_v: Vec4::ZERO,
            lips_from_seam: Vec4::ZERO,
            lips_to_seam: Vec4::ZERO,
            lip_opening: Vec4::new(0.0, 0.0, 1.0, 0.0),
            clean_from_rect: Vec4::new(0.0, 0.0, 1.0, 1.0),
            clean_to_rect: Vec4::new(0.0, 0.0, 1.0, 1.0),
        },
    })
}
pub(super) fn spawn_host(
    commands: &mut Commands,
    parent: Entity,
    index: usize,
    (config, use_layers, shorts_mode): (&ArtConfig, bool, bool),
    server: &AssetServer,
    (meshes, materials): (&mut Assets<Mesh>, &mut Assets<ArtMaterial>),
    (images, standard_materials): (&mut Assets<Image>, &mut Assets<StandardMaterial>),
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
        .enumerate()
        .map(|(key, spec)| {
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
                idle_image: server.load(if use_layers && index == 1 {
                    spec.idle.replace("-idle.png", "-head.png")
                } else {
                    spec.idle.clone()
                }),
                split_face: (use_layers && (index == 1 || shorts_mode)).then(|| {
                    server.load(spec.idle.replace(
                        "-idle.png",
                        if shorts_mode {
                            "-shorts-face.png"
                        } else {
                            "-face.png"
                        },
                    ))
                }),
                split_rear: (use_layers && (index == 1 || shorts_mode)).then(|| {
                    server.load(spec.idle.replace(
                        "-idle.png",
                        if shorts_mode {
                            "-shorts-rear.png"
                        } else {
                            "-rear.png"
                        },
                    ))
                }),
                mouth_image: if use_layers {
                    let source = if key == 0 {
                        "left"
                    } else if key == 4 {
                        "right"
                    } else {
                        "front"
                    };
                    server.load(format!(
                        "{BUNDLED_PREFIX}{}-art-{source}-layer-mouth.png",
                        NAMES[index]
                    ))
                } else {
                    server.load(spec.speech.clone())
                },
                mask: use_layers.then(|| {
                    server.load(spec.idle.replace(
                        "-idle.png",
                        if shorts_mode {
                            "-shorts-sdf.png"
                        } else if index == 1 {
                            "-head-layers.png"
                        } else {
                            "-layers.png"
                        },
                    ))
                }),
                clean_mouth: use_layers
                    .then(|| server.load(spec.idle.replace("-idle.png", "-mouth-clean.png"))),
                mouth_rest: Transform::from_xyz(center.x, center.y, 0.002),
                source_corners: use_layers.then(|| speech_corners(index, key)),
                target_corners: use_layers
                    .then(|| idle_speech_corners(index, key).map(|p| fitted(spec, p))),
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
        !use_layers,
        None,
    );
    let arm_meshes = use_layers.then(|| std::array::from_fn(|_| meshes.add(body.clone())));
    let rear_mesh = (use_layers && (index == 1 || shorts_mode)).then(|| meshes.add(body.clone()));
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
        let registration = if shorts_mode {
            super::shorts::registration(index)
        } else {
            super::demo_set::Registration::host(index)
        };
        let center = fitted(spec, registration.uv(Vec2::new(512.0, 768.0)));
        let top_left = fitted(spec, registration.uv(Vec2::ZERO));
        let bottom_right = fitted(spec, registration.uv(Vec2::new(1024.0, 1536.0)));
        let body = if shorts_mode {
            super::shorts::spawn_body
        } else {
            super::demo_set::spawn_body
        };
        let seated_body = body(
            commands,
            root,
            index,
            (center, (bottom_right - top_left).abs()),
            meshes,
            (images, standard_materials),
        );
        let mask = views[center_view].mask.as_ref().unwrap();
        let layer_materials = std::array::from_fn(|i| {
            let material = art_material(materials, views[center_view].idle_image.clone());
            let mut m = materials.get_mut(&material).unwrap();
            m.extension.layer.x = (i + 1) as f32;
            if (index == 1 || shorts_mode) && i == 0 {
                m.base.depth_bias = -1.5;
            }

            m.extension.mask_from = mask.clone();
            m.extension.mask_to = mask.clone();
            m.extension.front_image = views[center_view].idle_image.clone();
            m.extension.front_mask = mask.clone();
            if i == 1 {
                m.extension.front_image = server.load(format!(
                    "{BUNDLED_PREFIX}{}-art-front-underpaint.png",
                    NAMES[index]
                ));
                m.extension.front_mask = server.load(format!(
                    "{BUNDLED_PREFIX}{}-art-front-underpaint-mask.png",
                    NAMES[index]
                ));
            }
            // The complete hand (including its thin antialiased edge)
            // must composite over the clothing underpaint, not behind it.
            if i >= 3 {
                m.base.depth_bias = 0.25;
                m.extension.front_mask = server.load(format!(
                    "{BUNDLED_PREFIX}{}-art-front-arm-overlap.png",
                    NAMES[index]
                ));
            }
            material
        });
        let arm_meshes = arm_meshes.expect("layered artwork has two forearm meshes");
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
                    arm_meshes[i - 3].clone()
                } else if i == 0 {
                    rear_mesh.clone().unwrap_or_else(|| body_mesh.clone())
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
            seated_body,
            materials: layer_materials,
            arm_meshes,
            rear_mesh,
            gesture: Default::default(),
            mouth: Default::default(),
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
        gaze: Default::default(),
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
// Signed vertical distance to the authored jaw silhouette.  The samples
// are generated from the very same curve used to cut the source PNG.
fn jaw_edge_distance(key: usize, uv: Vec2) -> Option<(f32, f32)> {
    let guide = &OLI_JAW_GUIDES[key];
    let left = guide[0][0];
    let right = guide[guide.len() - 1][0];
    if !(left..=right).contains(&uv.x) {
        return None;
    }
    let position = (uv.x - left) / (right - left) * (guide.len() - 1) as f32;
    let low = (position.floor() as usize).min(guide.len() - 1);
    let high = (low + 1).min(guide.len() - 1);
    let edge_y = guide[low][1] + (guide[high][1] - guide[low][1]) * (position - low as f32);
    let distance = uv.y - edge_y;
    // Keep eyes, upper lip, outer hair and the endpoint near each joint
    // fixed. Only the small zone around the lower jaw is registered.
    let weight = smoothstep((uv.x - left) / 0.018)
        * smoothstep((right - uv.x) / 0.018)
        * (1.0 - smoothstep((distance.abs() - 0.010) / 0.026));
    Some((distance, weight))
}

fn align_oli_jaw_samples(lower: usize, upper: usize, blend: f32, a: Vec2, b: Vec2) -> (Vec2, Vec2) {
    // At any fixed pose the original image stays registered exactly.
    if lower == upper || blend <= 0.0001 || blend >= 0.9999 {
        return (a, b);
    }
    let (Some((da, wa)), Some((db, wb))) =
        (jaw_edge_distance(lower, a), jaw_edge_distance(upper, b))
    else {
        return (a, b);
    };
    let weight = wa.min(wb) * smoothstep((a.y.min(b.y) - 0.340) / 0.018);
    let distance = da + (db - da) * blend;
    (
        a + Vec2::new(0.0, (distance - da) * weight),
        b + Vec2::new(0.0, (distance - db) * weight),
    )
}

fn oli_side_distance(key: usize, uv: Vec2) -> Option<(f32, f32, f32)> {
    if !(0.23..=0.36).contains(&uv.y) {
        return None;
    }
    let rows = &OLI_FACE_SIDES[key];
    let row = (uv.y - 0.23) / 0.13 * (rows.len() - 1) as f32;
    let low = (row.floor() as usize).min(rows.len() - 1);
    let high = (low + 1).min(rows.len() - 1);
    let t = row - low as f32;
    let left = rows[low][0] + (rows[high][0] - rows[low][0]) * t;
    let right = rows[low][1] + (rows[high][1] - rows[low][1]) * t;
    let side = if uv.x < (left + right) * 0.5 {
        1.0
    } else {
        -1.0
    };
    let edge = if side > 0.0 { left } else { right };
    let d = (uv.x - edge) * side;
    let weight = (1.0 - smoothstep((d.abs() - 0.007) / 0.022))
        * smoothstep((uv.y - 0.23) / 0.012)
        * (1.0 - smoothstep((uv.y - 0.348) / 0.012));
    Some((d, weight, side))
}

fn align_oli_cheek_samples(
    lower: usize,
    upper: usize,
    blend: f32,
    a: Vec2,
    b: Vec2,
) -> (Vec2, Vec2) {
    if lower == upper || blend <= 0.0001 || blend >= 0.9999 {
        return (a, b);
    }
    let (Some((da, wa, sa)), Some((db, wb, sb))) =
        (oli_side_distance(lower, a), oli_side_distance(upper, b))
    else {
        return (a, b);
    };
    if sa != sb {
        return (a, b);
    }
    let weight = wa.min(wb);
    let d = da + (db - da) * blend;
    (
        a + Vec2::new((d - da) * weight * sa, 0.0),
        b + Vec2::new((d - db) * weight * sb, 0.0),
    )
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

fn head_transition(_index: usize, _front_y: f32, front_uv_y: f32) -> f32 {
    // Both chins and upper necks must move together with the authored
    // gaze. Mixing frontal neck pixels behind a turning jaw leaves a
    // second edge. Blend towards the stationary shoulders only below it.
    1.0 - smoothstep((front_uv_y - 0.415) / 0.105)
}

fn anchored_body_rest(front: Vec2, morph: Vec2, head: f32) -> Vec2 {
    // All lower parts use the frontal shape, regardless of gaze. Transition
    // smoothly through the shoulders and neck into the full facial morph.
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
// Keep each hand's distal region over the table by translating it as a
// whole, not flattening individual fingers onto the tabletop. Use world
// coordinates to keep the sampled fingertips in front of the rear edge
// even at side cameras. Feather each hand's correction near the cut seams.
struct TableSupport {
    world: Affine3A,
    inverse: Affine3A,
    wrists: [Vec2; 2],
    elbows: [Vec2; 2],
    offsets: [Vec3; 2],
}
impl TableSupport {
    fn new(world: Affine3A, elbows: [Vec2; 2], wrists: [Vec2; 2], drives: [f32; 2]) -> Self {
        let offsets = std::array::from_fn(|side| {
            let wrist = wrists[side];
            let direction = if side == 0 { 1.0 } else { -1.0 };
            let local_shift = Vec3::new(-direction * 0.012 * drives[side], 0.0, 0.10);
            let mut min_y = f32::INFINITY;
            let mut min_z = f32::INFINITY;
            // Keep the entire distal hand rigid, including fingertip
            // vertices past the wrist, rather than compressing each one.
            for dx in [-0.125, 0.0, 0.125] {
                let p = Vec2::new(wrist.x + dx, 0.020).extend(0.0) + local_shift;
                let p = world.transform_point3(p);
                min_y = min_y.min(p.y);
                min_z = min_z.min(p.z);
            }
            // The bottom of each painted hand is the contact landmark.
            // Correct in both directions: the old positive-only clearance
            // caused raised hands even at zero engagement. A small motion
            // is allowed above the tabletop only during a gesture.
            let contact = super::DESK_SURFACE_Y + 0.003 + 0.035 * drives[side];
            world.transform_vector3(local_shift)
                + Vec3::new(
                    0.0,
                    contact - min_y,
                    (super::desk::BACK_EDGE_Z + 0.035 - min_z).max(0.0),
                )
        });
        Self {
            world,
            inverse: world.inverse(),
            wrists,
            elbows,
            offsets,
        }
    }

    fn torso_point(&self, rest: Vec2) -> Vec3 {
        // Camera-facing artwork can swing a lower corner in front of the
        // tabletop even when the host root is comfortably behind it. Keep
        // the cut-off garment behind the rear edge, with a soft transition
        // above the table; the forearms have their own supported geometry.
        let mut p = self.world.transform_point3(rest.extend(0.0));
        let clearance = smoothstep((p.y - super::DESK_SURFACE_Y - 0.035) / 0.10);
        let back = super::desk::BACK_EDGE_Z - 0.015;
        p.z -= (p.z - back).max(0.0) * (1.0 - clearance);
        // Hide the painted horizontal garment cut below the tabletop even
        // when seen obliquely; leave the wrist and upper body joined.
        p.y -= 0.075 * (1.0 - clearance);
        self.inverse.transform_point3(p)
    }

    fn point(&self, rest: Vec2, side: usize) -> Vec3 {
        // Evaluate the forearm alone along its elbow-to-wrist bone. Apply
        // the SAME displacement to an entire cross section, not a radial
        // falloff which can bend or notch the skin's outer silhouette.
        let base = self.world.transform_point3(rest.extend(0.0));
        let elbow = self.elbows[side];
        let fixed_elbow = self.world.transform_point3(self.torso_point(elbow));
        let elbow_base = self.world.transform_point3(elbow.extend(0.0));
        let segment = self.wrists[side] - elbow;
        let t = (rest - elbow).dot(segment) / segment.length_squared().max(1e-6);
        // Short fixed attachment region; gradual affine motion along the
        // forearm, then exactly rigid motion for the entire hand.
        let weight = smoothstep((t - 0.08) / 0.74);
        let displacement = (fixed_elbow - elbow_base).lerp(self.offsets[side], weight);
        self.inverse.transform_point3(base + displacement)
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

struct GazeMotion {
    current: f32,
    start: f32,
    target: f32,
    elapsed: f32,
    hold: f32,
}
impl Default for GazeMotion {
    fn default() -> Self {
        Self {
            current: 1.0,
            start: 1.0,
            target: 1.0,
            elapsed: 0.0,
            hold: 0.12,
        }
    }
}
impl GazeMotion {
    fn update(&mut self, desired: f32, dt: f32, bounded: bool) -> f32 {
        if self.current == self.target {
            self.hold = (self.hold + dt).min(1.0);
        }
        // A committed turn always arrives at an authored endpoint. Do not
        // perpetually restart an interpolated view during speaker changes.
        if desired != self.target
            && (!bounded || (self.current == self.target && self.hold >= 0.12))
        {
            self.start = self.current;
            self.target = desired;
            self.elapsed = 0.0;
            self.hold = 0.0;
        }
        self.elapsed = (self.elapsed + dt).min(2.0);
        // Shorter transitions in the experiment; full left-to-right takes
        // less than a second, even if the requested direction jitters.
        let elapsed = if bounded {
            self.elapsed * 1.6
        } else {
            self.elapsed
        };
        self.current = advance_look(self.start, self.target, elapsed);
        self.current
    }
}

fn advance_look(start: f32, target: f32, elapsed: f32) -> f32 {
    // About 0.68 seconds per quarter turn: ample visible frames even at
    // 30 fps. Ease continuously through the authored midpoint.
    let distance = (target - start).abs();
    let duration = (distance * 0.68).max(0.20);
    let t = (elapsed.max(0.0) / duration).clamp(0.0, 1.0);
    if t >= 1.0 {
        return target;
    }
    let ease = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
    start + (target - start) * ease
}

// Coordinates in the six original losslessly cropped speaking textures.
fn speech_corners(host: usize, key: usize) -> [Vec2; 2] {
    let (a, b, w, h) = match (host, key) {
        (0, 0) => ((29., 36.), (130., 24.), 154., 97.),
        (0, 4) => ((31., 47.), (125., 26.), 148., 103.),
        (0, _) => ((25., 47.), (142., 25.), 168., 104.),
        (1, 0) => ((39., 40.), (126., 30.), 157., 96.),
        (1, 4) => ((36., 41.), (123., 28.), 155., 100.),
        _ => ((43., 54.), (171., 36.), 212., 124.),
    };
    [Vec2::new(a.0 / w, a.1 / h), Vec2::new(b.0 / w, b.1 / h)]
}

// Actual commissures measured in the original closed-mouth artwork.
fn idle_speech_corners(host: usize, key: usize) -> [Vec2; 2] {
    match (host, key) {
        (0, 0) => [Vec2::new(0.407469, 0.329250), Vec2::new(0.496266, 0.322358)],
        (0, 1) => [Vec2::new(0.435556, 0.332409), Vec2::new(0.528272, 0.318705)],
        (0, 2) => [Vec2::new(0.458091, 0.332312), Vec2::new(0.553527, 0.316233)],
        (0, 3) => [Vec2::new(0.500490, 0.331529), Vec2::new(0.596195, 0.319294)],
        (0, _) => [Vec2::new(0.555187, 0.330781), Vec2::new(0.637345, 0.313936)],
        (1, 0) => [Vec2::new(0.400436, 0.330200), Vec2::new(0.497834, 0.313750)],
        (1, 1) => [Vec2::new(0.419010, 0.319139), Vec2::new(0.528031, 0.307602)],
        (1, 2) => [Vec2::new(0.447713, 0.320201), Vec2::new(0.555385, 0.306244)],
        (1, 3) => [Vec2::new(0.478036, 0.319963), Vec2::new(0.586446, 0.305954)],
        _ => [Vec2::new(0.522731, 0.325500), Vec2::new(0.621215, 0.300825)],
    }
}

// The maxilla (nose and upper lip) is stationary during a jaw opening.
// Leave an entire mesh cell of margin below the lowest commissure so an
// interpolated triangle cannot drag the upper lip or the nose down.
// Increase toward the chin; then ease locally back to the fixed neck.
fn layered_jaw_weight(spec: &ViewSpec, corners: [Vec2; 2], uv: Vec2, column: usize) -> f32 {
    let pinned =
        corners[0].y.max(corners[1].y) + 0.009 + spec.bounds.height() / GRID as f32 + 0.006;
    let lower = smoothstep((uv.y - pinned) / 0.019);
    let neck = 1.0 - smoothstep((uv.y - spec.face.bottom) / 0.030);
    // The authored inner guides follow the visible face at every height
    // and gaze angle. Move the complete mandible across that band, rather
    // than pulling only the tissue around the mouth. Taper just outside the
    // skin/hair interface so the jaw contour stays continuous with adjacent
    // hair, and keep the far hair silhouette stationary.
    let outside = (SKIN_LEFT.saturating_sub(column)).max(column.saturating_sub(SKIN_RIGHT));
    let jaw_width = 1.0 - smoothstep(outside as f32 / 3.0);
    // Approximate the projected rotation about the two temporomandibular
    // joints: maximum travel at the chin, less toward the lateral ramus.
    let across =
        ((column as f32 - SKIN_LEFT as f32) / (SKIN_RIGHT - SKIN_LEFT) as f32).clamp(0.0, 1.0);
    let lateral = 0.62 + 0.38 * (1.0 - (2.0 * across - 1.0).powi(2));
    lower * neck * jaw_width * lateral
}

// The upper edge of the opening dips slightly between the commissures.
// These measured offsets are expressed in the speaking crop's UV space.
fn upper_lip_curve(host: usize, key: usize) -> f32 {
    match (host, key) {
        (0, 0) => 0.125,
        (0, 4) => 0.105,
        (0, _) => 0.11,
        (1, 0) => 0.095,
        (1, 4) => 0.09,
        _ => 0.075,
    }
}

fn mouth_seam(corners: [Vec2; 2]) -> Vec4 {
    Vec4::new(corners[0].x, corners[0].y, corners[1].x, corners[1].y)
}

fn registered_mouth_point(view: &ArtView, tx: f32, ty: f32, width: f32, height: f32) -> Vec2 {
    let spec = &view.spec;
    let [a, b] = view.source_corners.expect("bundled mouth corners");
    let to_idle = |uv: Vec2| {
        let local = (uv - Vec2::new(spec.speech_patch.left, spec.speech_patch.top))
            / Vec2::new(spec.speech_patch.width(), spec.speech_patch.height());
        fitted(spec, spec.idle_patch.sample(local.x, local.y))
    };
    let a = to_idle(a);
    let b = to_idle(b);
    let center = (a + b) * 0.5;
    let basis = (b - a).normalize();
    let normal = Vec2::new(-basis.y, basis.x);
    let source = fitted(spec, spec.idle_patch.sample(tx, ty)) - center;
    let [target_a, target_b] = view.target_corners.expect("bundled idle lip corners");
    let target_basis = (target_b - target_a).normalize();
    let target_normal = Vec2::new(-target_basis.y, target_basis.x);
    let ratio = (target_b - target_a).length() / (b - a).length().max(1e-6);
    let target_center = (target_a + target_b) * 0.5;
    // Keep the feathered outer lip coverage registered to the original
    // corners; jaw/formants change shape without dragging a square of skin.
    target_center
        + target_basis * source.dot(basis) * ratio * width.clamp(0.98, 1.12)
        + target_normal * source.dot(normal) * ratio * height.clamp(0.58, 1.45)
}

// Inverse of the affine registration, from an idle face UV to the
// speaking crop. The face's own triangle interpolation, gaze morph and jaw
// displacement now carry this texture, including the commissures, together.
fn mouth_uv_transform(view: &ArtView, width: f32, height: f32) -> [Vec4; 2] {
    let point = |x, y| {
        unfit(
            &view.spec,
            registered_mouth_point(view, x, y, width, height),
        )
    };
    let origin = point(0.0, 0.0);
    let inv = Mat2::from_cols(point(1.0, 0.0) - origin, point(0.0, 1.0) - origin).inverse();
    let r = view.spec.speech_patch;
    let base = Vec2::new(r.left, r.top) - (inv * origin) * Vec2::new(r.width(), r.height());
    [
        Vec4::new(
            inv.x_axis.x * r.width(),
            inv.y_axis.x * r.width(),
            base.x,
            0.0,
        ),
        Vec4::new(
            inv.x_axis.y * r.height(),
            inv.y_axis.y * r.height(),
            base.y,
            0.0,
        ),
    ]
}

#[derive(Default)]
struct MouthVisibility {
    requested: bool,
    target: bool,
    opacity: f32,
}
impl MouthVisibility {
    fn update(&mut self, jaw: f32, dt: f32) -> f32 {
        if jaw >= 0.035 {
            self.requested = true;
        } else if jaw <= 0.015 {
            self.requested = false;
        }
        // Like gaze, complete a started crossfade before reversing it.
        // Continuous quiet speech changes the mouth geometry, not opacity.
        if self.opacity == if self.target { 1.0 } else { 0.0 } {
            self.target = self.requested;
        }
        let step = (dt / 0.075).clamp(0.0, 1.0);
        self.opacity = (self.opacity + if self.target { step } else { -step }).clamp(0.0, 1.0);
        self.opacity
    }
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
            if let Some(layered) = &rig.layered {
                for i in [1, 3, 4] {
                    if let Some(material) = materials.get(&layered.materials[i]) {
                        for id in [
                            material.extension.front_image.id(),
                            material.extension.front_mask.id(),
                        ] {
                            ready &= server.is_loaded_with_dependencies(id);
                            failed |= matches!(server.load_state(id), LoadState::Failed(_));
                        }
                    } else {
                        ready = false;
                    }
                }
            }
            for v in &rig.views {
                for id in [v.idle_image.id(), v.mouth_image.id()]
                    .into_iter()
                    .chain(v.split_face.iter().map(|m| m.id()))
                    .chain(v.split_rear.iter().map(|m| m.id()))
                    .chain(v.mask.iter().map(|m| m.id()))
                    .chain(v.clean_mouth.iter().map(|m| m.id()))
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
    if active != *was_active || session.options.shorts {
        for (_, _, children) in &q.hosts {
            for child in children.iter() {
                if let Ok(mut v) = q.original.get_mut(child) {
                    *v = if active || session.options.shorts {
                        Visibility::Hidden
                    } else {
                        Visibility::Inherited
                    };
                }
            }
        }
        if active && active != *was_active {
            info!("Artwork avatars: all gaze keyframes ready for both hosts");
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
        let mouth_opacity = if let Some(layered) = &mut rig.layered {
            layered.mouth.update(jaw, time.delta_secs())
        } else {
            smoothstep(jaw / if index == 0 { 0.26 } else { 0.19 })
        };
        let Ok((_, host, _)) = q.hosts.get(parent.parent()) else {
            continue;
        };
        let camera_yaw = cam.map_or(0.0, |p| {
            let v = p - host.translation;
            v.x.atan2(v.z)
        });
        let local_camera_yaw = camera_yaw - host.rotation.to_euler(EulerRot::XYZ).1;
        let layout = if rig.layered.is_some() {
            session.layout.progress()
        } else {
            0.0
        };
        let body_mix = if rig.layered.is_some() { 1.0 } else { 0.0 };
        root.rotation = Quat::from_rotation_y(local_camera_yaw);
        root.translation = Vec3::new(0.0, 0.0, 0.16);
        root.scale = Vec3::ONE;
        if let Some(layered) = &rig.layered {
            let spec = &rig.views[rig.views.len() / 2].spec;
            let registration = if session.options.shorts {
                super::shorts::registration(index)
            } else {
                super::demo_set::Registration::host(index)
            };
            let scale = registration.scale(1.20 / spec.bounds.height());
            let center = fitted(spec, registration.uv(Vec2::new(512.0, 768.0)));
            // One seated illustration and one live head rig throughout
            // Talk and Demo; only their position changes, never the pose art.
            root.rotation = Quat::IDENTITY;
            root.scale = Vec3::splat(scale) / host.scale;
            let target = Vec3::new(
                host.translation.x,
                0.005 + registration.height * 0.5,
                if session.options.shorts {
                    0.0
                } else {
                    super::demo_set::seated_depth(host.translation.x, layout)
                },
            );
            root.translation =
                (target - host.translation - center.extend(0.0) * scale) / host.scale;
            if !session.options.shorts
                && let Ok((mut body, _)) = q.layers.get_mut(layered.seated_body)
            {
                let bottom = fitted(spec, registration.uv(Vec2::new(512.0, 1536.0))).y;
                let anchor = fitted(spec, registration.uv(Vec2::new(512.0, registration.cut.y))).y;
                let floor = ((0.005 - host.translation.y) / host.scale.y - root.translation.y)
                    / root.scale.y;
                *body = super::demo_set::grounded_body(center, bottom, anchor, floor);
            }
        }
        let relative = yaw[index];
        let desired = gaze_target(relative, rig.gaze.target);
        let layered_mode = rig.layered.is_some();
        let live_look = rig.gaze.update(desired, time.delta_secs(), layered_mode);
        // Fixed inspection poses never modify the live transition state.
        let look = if session.options.demo {
            session.options.demo_gaze.unwrap_or(live_look)
        } else {
            live_look
        };
        let last = rig.views.len() - 1;
        let key = (look * last as f32 * 0.5).clamp(0.0, last as f32);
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
        let jaw_displacement = match (index, layered_mode) {
            (0, _) => 0.022,
            // A local jaw field already provides deformation of the chin;
            // limit the displacement so it cannot stretch the lip itself.
            (1, true) => 0.028,
            _ => 0.043,
        };
        // One mesh and a single fragment shader blend opaque overlapping
        // pixels correctly; unlike two translucent layers, the background
        // cannot show through the middle of the face during a turn.
        let mut arm_update = None;
        let mut rear_update = None;
        let split_head = layered_mode
            && (session.options.shorts || (index == 1 && (lower != 0 || blend > 0.0001)));
        if let Some(mut mesh) = meshes.get_mut(&rig.body_mesh) {
            let mut positions = Vec::with_capacity(a.vertices.len());
            let mut uvs_a = Vec::with_capacity(a.vertices.len());
            let mut uvs_b = Vec::with_capacity(b.vertices.len());
            let mut rear_positions = Vec::with_capacity(a.vertices.len());
            let mut rear_ua = Vec::with_capacity(a.vertices.len());
            let mut rear_ub = Vec::with_capacity(a.vertices.len());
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
                    let uv = unfit(&front.spec, p);
                    // The separate head has no neck; all of its artwork follows gaze.
                    let head = if index == 1 {
                        1.0
                    } else {
                        head_transition(index, p.y, uv.y)
                    };
                    if let Some(data) = &mut front_data {
                        data.push([uv.x, uv.y, head, 1.0]);
                    }
                    anchored_body_rest(p, morph, head)
                } else {
                    morph
                };
                let (uv_a, uv_b) = if blend <= 0.0001 || lower == upper {
                    (unfit(&a.spec, a_rest), unfit(&b.spec, b_rest))
                } else {
                    (
                        sample_morphed(a, a_rest, morph, &landmarks, *p0),
                        sample_morphed(b, b_rest, morph, &landmarks, *p1),
                    )
                };
                if split_head {
                    // The rear hair and ears rotate with the head, not
                    // with the mandible or the eyelids. Keep the original
                    // gaze registration of their texture.
                    rear_positions.push([rest.x, rest.y, 0.0]);
                    rear_ua.push(uv_a.to_array());
                    rear_ub.push(uv_b.to_array());
                }
                let (uv_a, uv_b) = if layered_mode && index == 1 {
                    let (ua, ub) = align_oli_cheek_samples(lower, upper, blend, uv_a, uv_b);
                    align_oli_jaw_samples(lower, upper, blend, ua, ub)
                } else {
                    (uv_a, uv_b)
                };
                let (weight_a, weight_b) = if layered_mode {
                    let col = vertex_index % (GRID + 1);
                    (
                        layered_jaw_weight(&a.spec, idle_speech_corners(index, lower), uv_a, col),
                        layered_jaw_weight(&b.spec, idle_speech_corners(index, upper), uv_b, col),
                    )
                } else {
                    (p0.jaw_weight, p1.jaw_weight)
                };
                let jaw_weight = weight_a + (weight_b - weight_a) * blend;
                let eye_weight = p0.eye_weight + (p1.eye_weight - p0.eye_weight) * blend;
                let eye_delta = p0.eye_delta + (p1.eye_delta - p0.eye_delta) * blend;
                positions.push([
                    rest.x,
                    rest.y - jaw_displacement * jaw * jaw_weight
                        + 0.55 * blink * eye_weight * eye_delta,
                    0.0,
                ]);
                uvs_a.push(uv_a.to_array());
                uvs_b.push(uv_b.to_array());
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
                let mut arms: [Vec<[f32; 3]>; 2] =
                    std::array::from_fn(|_| Vec::with_capacity(positions.len()));
                for p in &mut positions {
                    let rest = Vec2::new(p[0], p[1]);
                    for (side, arm) in arms.iter_mut().enumerate() {
                        arm.push(
                            support
                                .point(rest, side)
                                .lerp(rest.extend(0.0), body_mix)
                                .to_array(),
                        );
                    }
                    // The torso (including garment) is invariant under arm
                    // drives. Arms meet it at a fixed elbow attachment.
                    *p = support
                        .torso_point(rest)
                        .lerp(rest.extend(0.0), body_mix)
                        .to_array();
                }
                arm_update = Some((
                    layered.arm_meshes.clone(),
                    arms,
                    uvs_a.clone(),
                    uvs_b.clone(),
                    front_data.clone(),
                ));
            }
            if let Some(handle) = rig
                .layered
                .as_ref()
                .and_then(|layer| layer.rear_mesh.clone())
            {
                // In the accepted left fixed view preserve the old shared
                // vertex positions exactly; other poses use rigid rear hair.
                let (positions, ua, ub) = if split_head {
                    (rear_positions, rear_ua, rear_ub)
                } else {
                    (positions.clone(), uvs_a.clone(), uvs_b.clone())
                };
                rear_update = Some((handle, positions, ua, ub, front_data.clone()));
            }
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs_a);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b);
            if let Some(data) = front_data {
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, data);
            }
        }
        if let Some((handle, positions, ua, ub, data)) = rear_update
            && let Some(mut mesh) = meshes.get_mut(&handle)
        {
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, ua);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, ub);
            if let Some(data) = data {
                mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, data);
            }
        }
        if let Some((handles, arms, uvs_a, uvs_b, data)) = arm_update {
            for (handle, positions) in handles.iter().zip(arms) {
                if let Some(mut mesh) = meshes.get_mut(handle) {
                    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
                    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs_a.clone());
                    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, uvs_b.clone());
                    if let Some(data) = &data {
                        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, data.clone());
                    }
                }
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
            for (layer_index, handle) in layered.materials.iter().enumerate() {
                // Preserve the approved left endpoint's exact rendering.
                // Every other Oli pose uses two independent RGBA textures
                // with a small underlap behind the visible face.
                let pick = |view: &ArtView| match (split_head, layer_index) {
                    (true, 0) => view.split_rear.clone().unwrap(),
                    (true, 2) => view.split_face.clone().unwrap(),
                    _ => view.idle_image.clone(),
                };
                let image_a = pick(a);
                let image_b = pick(b);
                update_blend(
                    &mut materials,
                    handle,
                    &image_a,
                    &image_b,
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
                    material.extension.layer.z = body_mix;
                    material.extension.layer.w = if session.options.shorts && layered_mode {
                        if index == 0 { 4.0 } else { 5.0 }
                    } else if split_head {
                        3.0
                    } else {
                        index as f32
                    };
                    if layer_index == 2 {
                        // Composite the complete speaking expression in
                        // the same warped UVs as the face itself.
                        if let (Some(ca), Some(cb)) = (&a.clean_mouth, &b.clean_mouth) {
                            material.extension.clean_from = ca.clone();
                            material.extension.clean_to = cb.clone();
                            let rect = |r: Rect| Vec4::new(r.left, r.top, r.width(), r.height());
                            material.extension.clean_from_rect = rect(a.spec.idle_patch);
                            material.extension.clean_to_rect = rect(b.spec.idle_patch);
                            material.extension.layer.y = mouth_opacity;
                            material.extension.lips_from = a.mouth_image.clone();
                            material.extension.lips_to = b.mouth_image.clone();
                            // Fix the upper lip vertically. The shader expands
                            // only below the authored upper-lip seam.
                            let [u, v] = mouth_uv_transform(a, width, 1.0);
                            material.extension.lips_from_u = u;
                            material.extension.lips_from_v = v;
                            let [u, v] = mouth_uv_transform(b, width, 1.0);
                            material.extension.lips_to_u = u;
                            material.extension.lips_to_v = v;
                            material.extension.lips_from_seam =
                                mouth_seam(a.source_corners.expect("bundled lip corners"));
                            material.extension.lips_to_seam =
                                mouth_seam(b.source_corners.expect("bundled lip corners"));
                            material.extension.lip_opening = Vec4::new(
                                upper_lip_curve(index, lower),
                                upper_lip_curve(index, upper),
                                (1.25 * height - 0.15).clamp(0.35, 1.5),
                                if index == 0 { 0.15 } else { 0.20 },
                            );
                        }
                    }
                }
            }
        }
        if layered_mode {
            // The experimental mouth is a texture layer on the face mesh,
            // never a second independently deformed surface.
            continue;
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
                0.002,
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
            mouth_opacity,
            None,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jati_upper_neck_and_jaw_follow_the_same_gaze_art() {
        let config = ArtConfig::bundled().expect("bundled art");
        let front = &config.hosts[0][2];
        // Exercise the real authored mesh rows, not just arbitrary positions.
        for row in 0..=GRID {
            let uv_y = front.bounds.top + front.bounds.height() * row as f32 / GRID as f32;
            let p = fitted(front, Vec2::new(0.5, uv_y));
            let w = head_transition(0, p.y, uv_y);
            if uv_y <= 0.415 {
                assert_eq!(w, 1.0, "jaw/upper neck row {row}");
            } else if uv_y >= 0.52 {
                assert_eq!(w, 0.0, "anchored torso row {row}");
            } else {
                assert!(w > 0.0 && w < 1.0, "neck transition row {row}");
            }
        }
        // The chin and both neighboring mesh rows are entirely gaze-driven.
        let chin = front.landmarks[6].y;
        assert_eq!(
            head_transition(0, 0.0, chin + front.bounds.height() / GRID as f32),
            1.0
        );
    }
    #[test]
    fn seated_oli_head_assets_keep_native_uvs_and_have_no_lower_body() {
        for (name, bytes) in OLI_SEATED_HEADS {
            let original = name.replace("-head.png", "-idle.png");
            let src = BUNDLED_PNGS.iter().find(|(n, _)| *n == original).unwrap().1;
            assert_eq!(png_header_dimensions(bytes), png_header_dimensions(src));
            let img = Image::from_buffer(
                bytes,
                bevy::image::ImageType::Extension("png"),
                bevy::image::CompressedImageFormats::NONE,
                true,
                bevy::image::ImageSampler::linear(),
                bevy::asset::RenderAssetUsages::default(),
            )
            .unwrap();
            let width = img.width() as usize;
            let height = img.height() as usize;
            let data = img.data.as_ref().unwrap();
            assert!(
                data[(height / 2) * width * 4..]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|p| p[3] == 0),
                "{name}: body pixels retained"
            );
            assert!(
                data[..(height / 4) * width * 4]
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[3] > 200),
                "{name}: head missing"
            );
        }
    }
    #[test]
    fn oli_front_mid_right_interpolation_registers_the_same_jaw_edge() {
        let a = Vec2::from_array(OLI_JAW_GUIDES[2][16]) + Vec2::new(0.0, 0.008);
        let b = Vec2::from_array(OLI_JAW_GUIDES[3][16]) - Vec2::new(0.0, 0.008);
        let (aa, bb) = align_oli_jaw_samples(2, 3, 0.5, a, b);
        assert!(jaw_edge_distance(2, aa).unwrap().0.abs() < 1e-5);
        assert!(jaw_edge_distance(3, bb).unwrap().0.abs() < 1e-5);
        assert_eq!(align_oli_jaw_samples(0, 1, 0.0, a, b), (a, b));
        assert_eq!(align_oli_jaw_samples(2, 3, 0.0, a, b).0, a);
        assert_eq!(align_oli_jaw_samples(2, 3, 1.0, a, b), (a, b));
        let lip_a = Vec2::new(a.x, 0.31);
        let lip_b = Vec2::new(b.x, 0.31);
        assert_eq!(
            align_oli_jaw_samples(2, 3, 0.5, lip_a, lip_b),
            (lip_a, lip_b)
        );
    }

    #[test]
    fn oli_cheek_registration_aligns_the_lateral_skin_edge() {
        let row = 14;
        let y = 0.23 + 0.13 * row as f32 / 26.0;
        let a = Vec2::new(OLI_FACE_SIDES[2][row][0] + 0.004, y);
        let b = Vec2::new(OLI_FACE_SIDES[3][row][0] - 0.004, y);
        let (aa, bb) = align_oli_cheek_samples(2, 3, 0.5, a, b);
        assert!(oli_side_distance(2, aa).unwrap().0.abs() < 1e-5);
        assert!(oli_side_distance(3, bb).unwrap().0.abs() < 1e-5);
        assert_eq!(align_oli_cheek_samples(2, 3, 0.0, a, b), (a, b));
    }
    #[test]
    fn oli_independent_face_and_rear_hair_have_real_overlap_and_no_torso() {
        for pair in OLI_SPLIT_HEADS.chunks(2) {
            let (face_name, face) = pair[0];
            let (rear_name, rear) = pair[1];
            assert_eq!(png_header_dimensions(face), png_header_dimensions(rear));
            let (width, height) = png_header_dimensions(face).unwrap();
            let decode = |bytes| {
                Image::from_buffer(
                    bytes,
                    bevy::image::ImageType::Extension("png"),
                    bevy::image::CompressedImageFormats::NONE,
                    true,
                    bevy::image::ImageSampler::linear(),
                    bevy::asset::RenderAssetUsages::default(),
                )
                .unwrap()
                .data
                .unwrap()
            };
            let face = decode(face);
            let rear = decode(rear);
            let index = (width * height / 2 * 4) as usize;
            assert!(face[index..].as_chunks::<4>().0.iter().all(|p| p[3] == 0));
            assert!(rear[index..].as_chunks::<4>().0.iter().all(|p| p[3] == 0));
            let overlap = face
                .as_chunks::<4>()
                .0
                .iter()
                .zip(rear.as_chunks::<4>().0)
                .filter(|(f, r)| f[3] > 200 && r[3] > 100)
                .count();
            assert!(
                overlap > 100,
                "{face_name}, {rear_name}: insufficient overlap"
            );
        }
    }

    #[test]
    fn shorts_heads_keep_source_face_pixels_and_separate_hair_from_neck() {
        let decode = |bytes| {
            Image::from_buffer(
                bytes,
                bevy::image::ImageType::Extension("png"),
                bevy::image::CompressedImageFormats::NONE,
                true,
                bevy::image::ImageSampler::linear(),
                bevy::asset::RenderAssetUsages::default(),
            )
            .unwrap()
            .data
            .unwrap()
        };
        for pair in SHORTS_SPLIT_HEADS.chunks(2) {
            let (face_name, face) = pair[0];
            let (rear_name, rear) = pair[1];
            let original_name = face_name.replace("-shorts-face.png", "-idle.png");
            let original = BUNDLED_PNGS
                .iter()
                .find(|(name, _)| *name == original_name)
                .unwrap()
                .1;
            let (width, height) = png_header_dimensions(face).unwrap();
            assert_eq!(png_header_dimensions(face), png_header_dimensions(rear));
            assert_eq!(png_header_dimensions(face), png_header_dimensions(original));
            let (face, rear, raw) = (decode(face), decode(rear), decode(original));
            let face_pixels = face.as_chunks::<4>().0;
            let rear_pixels = rear.as_chunks::<4>().0;
            let original_pixels = raw.as_chunks::<4>().0;
            let face_end = (width * (height * 43 / 100 + 1)) as usize;
            let rear_end = (width * (height / 2)) as usize;
            assert!(
                face_pixels[face_end..].iter().all(|p| p[3] == 0),
                "{face_name}"
            );
            assert!(
                rear_pixels[rear_end..].iter().all(|p| p[3] == 0),
                "{rear_name}"
            );
            let overlap = face_pixels
                .iter()
                .zip(rear_pixels)
                .filter(|(f, r)| f[3] > 200 && r[3] > 100)
                .count();
            assert!(
                overlap > 100,
                "{face_name}, {rear_name}: insufficient overlap"
            );
            for (f, o) in face_pixels.iter().zip(original_pixels) {
                if f[3] == o[3] && o[3] > 230 {
                    assert_eq!(&f[..3], &o[..3], "{face_name}: source face core changed");
                }
            }
        }
    }

    #[test]
    fn shorts_signed_distance_atlas_matches_face_coverage() {
        let decode = |bytes| {
            Image::from_buffer(
                bytes,
                bevy::image::ImageType::Extension("png"),
                bevy::image::CompressedImageFormats::NONE,
                true,
                bevy::image::ImageSampler::linear(),
                bevy::asset::RenderAssetUsages::default(),
            )
            .unwrap()
            .data
            .unwrap()
        };
        for (name, atlas) in SHORTS_FACE_SDFS {
            let face_name = name.replace("-sdf.png", "-face.png");
            let face = SHORTS_SPLIT_HEADS
                .iter()
                .find(|(n, _)| *n == face_name)
                .unwrap()
                .1;
            let (w, h) = png_header_dimensions(face).unwrap();
            assert_eq!(png_header_dimensions(atlas), Some((1000, 1000)));
            let face = decode(face);
            let sdf = decode(atlas);
            let mut inside = 0;
            let mut outside = 0;
            for y in (16..984).step_by(7) {
                for x in (16..984).step_by(7) {
                    let fx = x * w as usize / 1000;
                    let fy = y * h as usize / 1000;
                    let a = face[4 * (fy * w as usize + fx) + 3];
                    let d = sdf[4 * (y * 1000 + x) + 3];
                    if d > 165 {
                        assert!(a >= 128, "{name} positive distance outside face");
                        inside += 1;
                    } else if d < 90 {
                        assert!(a < 128, "{name} negative distance inside face");
                        outside += 1;
                    }
                }
            }
            assert!(inside > 500 && outside > 500, "{name}");
        }
    }

    #[test]
    fn oli_head_coverage_has_a_soft_face_hair_boundary() {
        for ((head_name, head), (mask_name, mask)) in
            OLI_SEATED_HEADS.iter().zip(OLI_SEATED_HEAD_MASKS.iter())
        {
            assert_eq!(png_header_dimensions(head), png_header_dimensions(mask));
            let decode = |bytes| {
                Image::from_buffer(
                    bytes,
                    bevy::image::ImageType::Extension("png"),
                    bevy::image::CompressedImageFormats::NONE,
                    true,
                    bevy::image::ImageSampler::linear(),
                    bevy::asset::RenderAssetUsages::default(),
                )
                .unwrap()
                .data
                .unwrap()
            };
            let head = decode(head);
            let coverage = decode(mask);
            let mut opaque_face = 0;
            let mut opaque_hair = 0;
            let mut transition = 0;
            for (p, m) in head
                .as_chunks::<4>()
                .0
                .iter()
                .zip(coverage.as_chunks::<4>().0)
            {
                if p[3] < 128 {
                    continue;
                }
                match m[1] {
                    0 => opaque_hair += 1,
                    255 => opaque_face += 1,
                    _ => transition += 1,
                }
            }
            assert!(
                opaque_face > 1000 && opaque_hair > 1000 && transition > 100,
                "{head_name}: {mask_name} needs both layers and a continuous boundary"
            );
        }
    }

    #[test]
    fn layered_torso_is_anchored_but_head_follows_gaze() {
        let front = Vec2::new(0.1, 0.3);
        assert_eq!(
            anchored_body_rest(
                front,
                front + Vec2::X * 0.1,
                head_transition(1, front.y, 0.8)
            ),
            front
        );
        let head = Vec2::new(0.1, 1.0);
        let target = head + Vec2::X * 0.1;
        assert_eq!(
            anchored_body_rest(head, target, head_transition(1, head.y, 0.2)),
            target
        );
        for (name, bytes) in BUNDLED_MASKS {
            let expected = if name.contains("-front-") {
                let source = name.replace("-layers.png", "-idle.png");
                png_header_dimensions(BUNDLED_PNGS.iter().find(|(n, _)| *n == source).unwrap().1)
            } else {
                Some((768, 768))
            };
            assert_eq!(png_header_dimensions(bytes), expected);
        }
        for (name, bytes) in BUNDLED_TORSO_UNDERPAINT {
            let prefix = name.split("-underpaint").next().unwrap();
            let source = format!("{prefix}-idle.png");
            assert_eq!(
                png_header_dimensions(bytes),
                png_header_dimensions(BUNDLED_PNGS.iter().find(|(n, _)| *n == source).unwrap().1)
            );
        }
    }
    #[test]
    fn forearm_stays_attached_and_moves_independently() {
        let world = super::super::host_rest(0).compute_affine()
            * Transform::from_xyz(0.0, 0.0, 0.16).compute_affine();
        let elbows = [Vec2::new(-0.3, 0.25), Vec2::new(0.3, 0.25)];
        let wrists = [Vec2::new(-0.15, 0.08), Vec2::new(0.15, 0.08)];
        let idle = TableSupport::new(world, elbows, wrists, [0.0, 0.0]);
        let left = TableSupport::new(world, elbows, wrists, [1.0, 0.0]);
        let right = TableSupport::new(world, elbows, wrists, [0.0, 1.0]);
        for (side, elbow) in elbows.iter().enumerate() {
            for pose in [&idle, &left, &right] {
                assert!(pose.point(*elbow, side).distance(pose.torso_point(*elbow)) < 1e-5);
            }
        }
        // Exact body-mesh invariance across all arm gestures, not merely
        // sampled visual equality around the face.
        for y in 0..=48 {
            for x in 0..=48 {
                let p = Vec2::new(x as f32 / 48.0 - 0.5, y as f32 / 48.0 * 1.2);
                assert_eq!(idle.torso_point(p), left.torso_point(p));
                assert_eq!(idle.torso_point(p), right.torso_point(p));
            }
        }
        for (side, elbow) in elbows.iter().enumerate() {
            let segment = wrists[side] - *elbow;
            let orthogonal = Vec2::new(-segment.y, segment.x).normalize() * 0.06;
            let middle = *elbow + segment * 0.50;
            let a = middle - orthogonal;
            let b = middle + orthogonal;
            for pose in [&idle, &left, &right] {
                assert!(
                    (pose.point(a, side).distance(pose.point(b, side)) - a.distance(b)).abs()
                        < 1e-5
                );
            }
        }
        assert_eq!(idle.point(wrists[1], 1), left.point(wrists[1], 1));
        assert_eq!(idle.point(wrists[0], 0), right.point(wrists[0], 0));
        assert!(left.point(wrists[0], 0).y > idle.point(wrists[0], 0).y);
        assert!(right.point(wrists[1], 1).y > idle.point(wrists[1], 1).y);
        assert_eq!(gesture_drives(5.0, 0, 1.0, Some(0.0)), [0.0, 0.0]);
        assert_eq!(gesture_drives(5.0, 0, 1.0, Some(1.0)), [1.0, 0.0]);
        assert_eq!(gesture_drives(5.0, 0, 1.0, Some(2.0)), [0.0, 1.0]);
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
                    for (side, drive) in drives.iter().enumerate() {
                        for dx in [-0.035, 0.0, 0.035] {
                            let uv = Vec2::new(wrist_uv(index, side, 2).x + dx, view.bounds.bottom);
                            let point = fitted(view, uv);
                            let p = world.transform_point3(support.point(point, side));
                            assert!(
                                p.y >= super::super::DESK_SURFACE_Y + 0.001,
                                "host {index}, yaw {yaw}, hand {side}: {p:?}"
                            );
                            if *drive == 0.0 {
                                assert!(
                                    (p.y - super::super::DESK_SURFACE_Y - 0.003).abs() < 0.005,
                                    "resting host {index}, yaw {yaw}, hand {side}: {p:?}"
                                );
                            }
                            assert!(
                                p.z >= super::super::desk::BACK_EDGE_Z + 0.034,
                                "host {index}, yaw {yaw}, hand {side}: {p:?}"
                            );
                        }
                    }
                    // The obscured garment cut is behind the table, not a
                    // black or red patch protruding on top of it.
                    for x in [-0.35, -0.15, 0.0, 0.15, 0.35] {
                        let torso = world.transform_point3(support.torso_point(Vec2::new(x, 0.02)));
                        assert!(torso.z < super::super::desk::BACK_EDGE_Z - 0.014);
                        assert!(torso.y < super::super::DESK_SURFACE_Y - 0.10);
                    }
                    let face = Vec3::new(0.0, 1.0, 0.0);
                    assert!((support.torso_point(face.truncate()) - face).length() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn layered_gaze_reaches_an_endpoint_even_when_requests_alternate() {
        let mut gaze = GazeMotion::default();
        let mut since_endpoint = 0;
        let mut reached = 0;
        for frame in 0..240 {
            let desired = if frame % 2 == 0 { 0.0 } else { 2.0 };
            let look = gaze.update(desired, 1.0 / 60.0, true);
            if look == gaze.target {
                reached += 1;
                since_endpoint = 0;
            } else {
                since_endpoint += 1;
            }
            // Even a full left-to-right transition cannot exceed 0.85 s.
            assert!(since_endpoint <= 52);
        }
        assert!(reached > 15);
        for _ in 0..120 {
            gaze.update(1.0, 1.0 / 60.0, true);
        }
        assert_eq!(gaze.current, 1.0);
    }

    #[test]
    fn mouth_overlay_is_not_a_persistent_crossfade_at_low_jaw() {
        let mut mouth = MouthVisibility::default();
        for _ in 0..8 {
            mouth.update(0.09, 1.0 / 60.0);
        }
        assert_eq!(mouth.opacity, 1.0);
        for _ in 0..120 {
            mouth.update(0.09, 1.0 / 60.0);
        }
        assert_eq!(mouth.opacity, 1.0);
        for _ in 0..8 {
            mouth.update(0.0, 1.0 / 60.0);
        }
        assert_eq!(mouth.opacity, 0.0);
        assert!(
            BUNDLED_LAYER_MOUTHS
                .iter()
                .all(|(_, b)| png_header_dimensions(b).is_some())
        );
    }

    #[test]
    fn mouth_fade_finishes_even_when_speech_threshold_jitters() {
        let mut mouth = MouthVisibility::default();
        let mut non_endpoint = 0;
        for frame in 0..120 {
            let jaw = if frame % 2 == 0 { 0.09 } else { 0.0 };
            let opacity = mouth.update(jaw, 1.0 / 60.0);
            if opacity == 0.0 || opacity == 1.0 {
                non_endpoint = 0;
            } else {
                non_endpoint += 1;
            }
            assert!(non_endpoint <= 5);
        }
    }

    #[test]
    fn layered_mouth_registration_matches_the_traced_lip_corners() {
        let art = ArtConfig::bundled().unwrap();
        for (host, views) in art.hosts.iter().enumerate() {
            for (key, spec) in views.iter().enumerate() {
                let targets = idle_speech_corners(host, key).map(|p| fitted(spec, p));
                let source = speech_corners(host, key);
                let view = ArtView {
                    spec: spec.clone(),
                    idle_image: Handle::default(),
                    split_face: None,
                    split_rear: None,
                    mouth_image: Handle::default(),
                    mask: None,
                    clean_mouth: None,
                    mouth_rest: Transform::default(),
                    source_corners: Some(source),
                    target_corners: Some(targets),
                    landmarks: spec.landmarks.map(|p| fitted(spec, p)),
                    vertices: Vec::new(),
                };
                for i in 0..2 {
                    let tx = (source[i].x - spec.speech_patch.left) / spec.speech_patch.width();
                    let ty = (source[i].y - spec.speech_patch.top) / spec.speech_patch.height();
                    let p = registered_mouth_point(&view, tx, ty, 1.0, 1.0);
                    assert!(p.distance(targets[i]) < 1e-5);
                    let [u, v] = mouth_uv_transform(&view, 1.0, 1.0);
                    let idle = unfit(spec, targets[i]);
                    let q = Vec2::new(
                        u.truncate().dot(idle.extend(1.0)),
                        v.truncate().dot(idle.extend(1.0)),
                    );
                    assert!(q.distance(source[i]) < 1e-4);
                }
            }
        }
    }

    #[test]
    fn layered_jaw_pins_upper_lip_and_nose_but_moves_chin() {
        let art = ArtConfig::bundled().unwrap();
        for (host, views) in art.hosts.iter().enumerate() {
            for (key, spec) in views.iter().enumerate() {
                let (_, verts) = mesh_grid(
                    spec.bounds,
                    spec.bounds,
                    |uv| fitted(spec, uv),
                    Some((spec.face, spec.idle_patch)),
                    GRID,
                    false,
                    spec.contour.as_ref(),
                );
                let corners = idle_speech_corners(host, key);
                let uvs: Vec<_> = verts
                    .iter()
                    .map(|p| unfit(spec, Vec2::new(p.rest[0], p.rest[1])))
                    .collect();
                let weights: Vec<_> = uvs
                    .iter()
                    .enumerate()
                    .map(|(i, uv)| layered_jaw_weight(spec, corners, *uv, i % (GRID + 1)))
                    .collect();
                // Reproduce interpolation inside the triangles actually used
                // by mesh_grid, rather than only testing the weight function.
                let at = |p: Vec2| {
                    for row in 0..GRID {
                        for col in 0..GRID {
                            let i = row * (GRID + 1) + col;
                            let n = GRID + 1;
                            for [a, b, c] in [[i, i + n, i + 1], [i + 1, i + n, i + n + 1]] {
                                let mat = Mat2::from_cols(uvs[b] - uvs[a], uvs[c] - uvs[a]);
                                if mat.determinant().abs() < 1e-10 {
                                    continue;
                                }
                                let q = mat.inverse() * (p - uvs[a]);
                                if q.x >= -1e-5 && q.y >= -1e-5 && q.x + q.y <= 1.00001 {
                                    return weights[a] * (1.0 - q.x - q.y)
                                        + weights[b] * q.x
                                        + weights[c] * q.y;
                                }
                            }
                        }
                    }
                    panic!("point outside mesh: host {host} key {key} {p:?}");
                };
                assert!(at(spec.landmarks[3]).abs() < 1e-6);
                for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
                    let upper_lip =
                        corners[0].lerp(corners[1], t) + Vec2::Y * 0.009 * 4.0 * t * (1.0 - t);
                    assert!(
                        at(upper_lip).abs() < 1e-6,
                        "upper lip moves: {host}, {key}, {t}"
                    );
                }
                let chin = spec.landmarks[6];
                let chin_weight = at(chin);
                assert!(chin_weight > 0.35, "chin must move: {host}, {key}");
                // Compare rasterized displacement along the actual skin band
                // at chin height: both jaw margins should follow the chin,
                // including the skin/hair interface, not remain pinned.
                let inner = spec.contour.as_ref().unwrap().inner.as_ref().unwrap();
                let row = (chin.y - spec.bounds.top) / spec.bounds.height() * GRID as f32;
                let lo = row.floor() as usize;
                let t = row.fract();
                let left = inner[lo][0] * (1.0 - t) + inner[lo + 1][0] * t;
                let right = inner[lo][1] * (1.0 - t) + inner[lo + 1][1] * t;
                let across = |fraction| at(Vec2::new(left + (right - left) * fraction, chin.y));
                let center_weight = across(0.5);
                for margin in [0.0, 1.0] {
                    let edge_weight = across(margin);
                    assert!(
                        edge_weight >= center_weight * 0.55 && edge_weight <= center_weight * 0.75,
                        "jaw margins must move, but less than the center: {host}, {key}, {margin}: {edge_weight}/{center_weight}"
                    );
                }
                assert!(across(0.0) < across(0.1) && across(0.1) < across(0.25));
                assert!(across(0.25) < center_weight && across(0.75) < center_weight);
                assert!(across(1.0) < across(0.9) && across(0.9) < across(0.75));
                for col in [0, 1, SKIN_LEFT - 3, SKIN_RIGHT + 3, GRID - 1, GRID] {
                    assert_eq!(weights[lo * (GRID + 1) + col], 0.0);
                }
            }
        }
    }

    #[test]
    fn layered_neutralization_covers_both_resting_commissures() {
        let art = ArtConfig::bundled().unwrap();
        for (host, views) in art.hosts.iter().enumerate() {
            for (key, spec) in views.iter().enumerate() {
                let (_, png) = BUNDLED_MOUTH_CLEAN[host * 5 + key];
                let img = Image::from_buffer(
                    png,
                    bevy::image::ImageType::Extension("png"),
                    bevy::image::CompressedImageFormats::NONE,
                    true,
                    bevy::image::ImageSampler::linear(),
                    RenderAssetUsages::default(),
                )
                .unwrap();
                let size = img.texture_descriptor.size;
                let data = img.data.as_ref().unwrap();
                assert_eq!(data.len(), (size.width * size.height * 4) as usize);
                for corner in idle_speech_corners(host, key) {
                    let local = (corner - Vec2::new(spec.idle_patch.left, spec.idle_patch.top))
                        / Vec2::new(spec.idle_patch.width(), spec.idle_patch.height());
                    let x = (local.x * size.width as f32) as u32;
                    let y = (local.y * size.height as f32) as u32;
                    assert!(x < size.width && y < size.height);
                    assert!(
                        data[((y * size.width + x) * 4 + 3) as usize] >= 248,
                        "resting lip corner not suppressed: host {host}, key {key}"
                    );
                }
            }
        }
    }

    #[test]
    fn distal_hand_region_preserves_vertex_distances() {
        let world = Affine3A::IDENTITY;
        let elbows = [Vec2::new(-0.3, 0.25), Vec2::new(0.3, 0.25)];
        let wrists = [Vec2::new(-0.15, 0.08), Vec2::new(0.15, 0.08)];
        for drives in [[0., 0.], [1., 0.], [0., 1.]] {
            let support = TableSupport::new(world, elbows, wrists, drives);
            for (side, w) in wrists.into_iter().enumerate() {
                let a = w + Vec2::new(-0.04, -0.025);
                let b = w + Vec2::new(0.04, -0.025);
                let a1 = support.point(a, side);
                let b1 = support.point(b, side);
                assert!((a1.distance(b1) - a.distance(b)).abs() < 1e-5);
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
