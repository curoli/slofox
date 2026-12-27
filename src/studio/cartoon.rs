//! Optional local 3D head assets. The existing studio/body rig is retained.
//! Personal GLB models remain external; the approved artwork is embedded.
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use bevy::{
    asset::LoadState, gltf::GltfLoaderSettings, prelude::*, world_serialization::WorldInstanceReady,
};
use serde_json::Value;

use crate::Session;

const MAX_MODEL_BYTES: u64 = 48 * 1024 * 1024;
const MAX_JSON_BYTES: usize = 256 * 1024;
const MAX_TEXTURES: usize = 8;
const MAX_MATERIALS: usize = 32;
const MAX_SAMPLERS: usize = 8;
const MAX_TEXTURE_BYTES: u64 = 128 * 1024 * 1024;
const MAX_ACCESSORS: usize = 256;
const MAX_ACCESSOR_COUNT: u64 = 500_000;
const MAX_ACCESSOR_BYTES: u64 = 64 * 1024 * 1024;
const MAX_GEOMETRY_BYTES: u64 = 128 * 1024 * 1024;
const MAX_NODES: usize = 128;
const MAX_PRIMITIVES: usize = 64;
const LOCAL_PREFIX: &str = "embedded://slofox/local-cartoon/";

// Snapshot only bounded regular files before handing anything to Bevy's loader.
// Nonblocking/no-follow opening closes the Unix race with FIFOs and symlinks.
pub(super) fn read_bounded(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let meta = fs::symlink_metadata(path).ok()?;
    if !meta.is_file() || meta.len() > limit {
        return None;
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW);
    }
    let file = options.open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > limit {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}
const FILES: [&str; 2] = ["jati.glb", "oli.glb"];
const RIG_NAMES: [&str; 6] = [
    "EyeLeft",
    "EyeRight",
    "UpperLip",
    "LowerLip",
    "MouthInterior",
    "Teeth",
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Status {
    #[default]
    Unavailable,
    Loading,
    Ready,
    Invalid,
}

#[derive(Resource, Default)]
pub(crate) struct ModelFiles {
    glbs: Option<[Vec<u8>; 2]>,
    has_glb: bool,
    pub(crate) art: Option<super::art::ArtConfig>,
}

impl ModelFiles {
    pub(crate) fn bundled_art_only() -> Self {
        Self {
            art: super::art::ArtConfig::bundled(),
            ..Self::default()
        }
    }

    pub(crate) fn with_bundled_art(mut self) -> Self {
        self.art = super::art::ArtConfig::bundled();
        self
    }

    pub(crate) fn discover(directory: Option<&Path>) -> Self {
        let default_directory = || {
            std::env::var_os("XDG_DATA_HOME")
                .filter(|p| Path::new(p).is_absolute())
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME")
                        .map(PathBuf::from)
                        .map(|p| p.join(".local/share"))
                })
                .map(|p| p.join("slofox/cartoon-models"))
        };
        let explicit = directory.is_some();
        let fallback = || Self {
            art: if explicit {
                None
            } else {
                super::art::ArtConfig::bundled()
            },
            ..Self::default()
        };
        let candidate = directory.map(Path::to_path_buf).or_else(default_directory);
        let Some(candidate) = candidate else {
            return fallback();
        };
        let Ok(directory) = fs::canonicalize(&candidate) else {
            return fallback();
        };
        if directory.to_str().is_none() {
            return fallback();
        }
        let glbs = FILES
            .iter()
            .map(|name| {
                let bytes = read_bounded(&directory.join(name), MAX_MODEL_BYTES)?;
                validate_glb(&bytes).ok()?;
                Some(bytes)
            })
            .collect::<Option<Vec<_>>>()
            .and_then(|v| v.try_into().ok());
        let has_glb = glbs.is_some();
        let art = super::art::ArtConfig::load(&directory).or_else(|| {
            if explicit {
                None
            } else {
                super::art::ArtConfig::bundled()
            }
        });
        if !has_glb && art.is_none() {
            return fallback();
        }
        Self { glbs, has_glb, art }
    }

    pub(crate) fn has_glb(&self) -> bool {
        self.has_glb
    }
    pub(crate) fn art_status(&self) -> Status {
        if self.art.is_some() {
            Status::Loading
        } else {
            Status::Unavailable
        }
    }

    pub(crate) fn status(&self) -> Status {
        if self.has_glb {
            Status::Loading
        } else {
            Status::Unavailable
        }
    }
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

fn validate_glb(bytes: &[u8]) -> Result<(), &'static str> {
    if bytes.get(..4) != Some(b"glTF")
        || u32_at(bytes, 4) != Some(2)
        || u32_at(bytes, 8).map(|n| n as usize) != Some(bytes.len())
        || bytes.get(16..20) != Some(b"JSON")
    {
        return Err("not a complete glTF 2 binary");
    }
    let size = u32_at(bytes, 12).ok_or("missing JSON size")? as usize;
    if size > MAX_JSON_BYTES {
        return Err("oversized model metadata");
    }
    let json: Value = serde_json::from_slice(bytes.get(20..20 + size).ok_or("truncated JSON")?)
        .map_err(|_| "invalid model JSON")?;
    // Models are local and self-contained; never import linked files, scene cameras or lights.
    for key in ["buffers", "images"] {
        if let Some(items) = json[key].as_array()
            && items.iter().any(|item| item.get("uri").is_some())
        {
            return Err("external or data URI resources are not supported");
        }
    }
    validate_buffer_extents(&json, bytes, 20 + size)?;
    validate_texture_budget(&json, bytes, 20 + size)?;
    validate_geometry_budget(&json)?;
    validate_material_budget(&json)?;
    if json["cameras"].as_array().is_some_and(|a| !a.is_empty())
        || json["extensionsUsed"]
            .as_array()
            .is_some_and(|a| a.iter().any(|x| x == "KHR_lights_punctual"))
    {
        return Err("model must not contain cameras or lights");
    }
    if json["scenes"].as_array().is_none_or(|a| a.len() != 1) {
        return Err("expected a single scene");
    }
    let nodes = json["nodes"].as_array().ok_or("missing model nodes")?;
    for wanted in RIG_NAMES {
        if nodes
            .iter()
            .filter(|n| n["name"].as_str() == Some(wanted))
            .count()
            != 1
        {
            return Err("missing or duplicate animation pivot");
        }
    }
    Ok(())
}

fn optional_array<'a>(json: &'a Value, key: &str) -> Result<&'a [Value], &'static str> {
    match json.get(key) {
        None => Ok(&[]),
        Some(value) => value
            .as_array()
            .map(Vec::as_slice)
            .ok_or("invalid model array"),
    }
}
fn index_of(value: &Value, len: usize) -> Result<usize, &'static str> {
    value
        .as_u64()
        .and_then(|i| usize::try_from(i).ok())
        .filter(|i| *i < len)
        .ok_or("invalid model index")
}

// The prototype supports rigid, dense, triangle-mesh heads, not arbitrary
// glTF scenes. Bound logical decoded data independently of compressed bytes.
fn validate_geometry_budget(json: &Value) -> Result<(), &'static str> {
    for key in ["skins", "animations"] {
        if !optional_array(json, key)?.is_empty() {
            return Err("only rigid head models are supported");
        }
    }
    for key in ["extensionsUsed", "extensionsRequired"] {
        if optional_array(json, key)?
            .iter()
            .any(|e| e != "KHR_materials_specular")
        {
            return Err("unsupported model extension");
        }
    }
    let accessors = optional_array(json, "accessors")?;
    if accessors.len() > MAX_ACCESSORS {
        return Err("too many accessors");
    }
    let views = optional_array(json, "bufferViews")?;
    if views.len() > MAX_ACCESSORS {
        return Err("too many buffer views");
    }
    let mut counts = Vec::new();
    let mut decoded = 0u64;
    for a in accessors {
        // Sparse/implicit accessors can expand tiny inputs into huge streams,
        // and are not needed by the supplied rigid-pivot format.
        if a.get("sparse").is_some() {
            return Err("sparse accessors are not supported");
        }
        let count = a["count"]
            .as_u64()
            .filter(|n| *n > 0 && *n <= MAX_ACCESSOR_COUNT)
            .ok_or("oversized or invalid accessor count")?;
        let components = match a["type"].as_str() {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            _ => return Err("unsupported accessor shape"),
        };
        let component_bytes = match a["componentType"].as_u64() {
            Some(5120 | 5121) => 1,
            Some(5122 | 5123) => 2,
            Some(5125 | 5126) => 4,
            _ => return Err("unsupported accessor component type"),
        };
        let view = &views[index_of(&a["bufferView"], views.len())?];
        let element = component_bytes * components;
        let stride = view
            .get("byteStride")
            .map_or(Some(element), Value::as_u64)
            .filter(|n| *n >= element && *n <= 252)
            .ok_or("invalid accessor stride")?;
        let offset = a
            .get("byteOffset")
            .map_or(Some(0), Value::as_u64)
            .ok_or("invalid accessor offset")?;
        let extent = offset
            .checked_add((count - 1) * stride)
            .and_then(|n| n.checked_add(element))
            .ok_or("invalid accessor extent")?;
        if view["buffer"].as_u64() != Some(0)
            || view["byteLength"].as_u64().is_none_or(|n| extent > n)
        {
            return Err("accessor exceeds its buffer view");
        }
        // Integer attributes can expand into f32 vectors in the loader.
        decoded += count * components * 4;
        if decoded > MAX_ACCESSOR_BYTES {
            return Err("decoded accessor budget exceeded");
        }
        counts.push(count);
    }
    let meshes = optional_array(json, "meshes")?;
    if meshes.len() > MAX_PRIMITIVES {
        return Err("too many meshes");
    }
    let mut mesh_costs = Vec::new();
    let mut primitives = 0;
    let mut geometry = 0u64;
    for mesh in meshes {
        let mut mesh_cost = 0u64;
        for p in optional_array(mesh, "primitives")? {
            primitives += 1;
            if primitives > MAX_PRIMITIVES {
                return Err("too many mesh primitives");
            }
            if !optional_array(p, "targets")?.is_empty()
                || p.get("mode").is_some_and(|m| m.as_u64() != Some(4))
            {
                return Err("only non-morphed triangle meshes are supported");
            }
            let attrs = p["attributes"].as_object().ok_or("missing attributes")?;
            if attrs.keys().any(|key| {
                !matches!(
                    key.as_str(),
                    "POSITION" | "NORMAL" | "TANGENT" | "TEXCOORD_0" | "TEXCOORD_1" | "COLOR_0"
                )
            }) {
                return Err("unsupported vertex attribute");
            }
            let vertices = counts[index_of(&p["attributes"]["POSITION"], counts.len())?];
            for i in attrs.values() {
                if counts[index_of(i, counts.len())?] != vertices {
                    return Err("inconsistent vertex attribute count");
                }
            }
            let indices = p
                .get("indices")
                .map(|i| index_of(i, counts.len()).map(|i| counts[i]))
                .transpose()?
                .unwrap_or(vertices);
            // Flat-normal/tangent generation may duplicate shared vertices.
            // Charge a conservative 96 bytes per expanded vertex plus indices.
            mesh_cost += vertices.max(indices) * 96 + indices * 4;
            if mesh_cost > MAX_GEOMETRY_BYTES {
                return Err("expanded mesh budget exceeded");
            }
        }
        geometry += mesh_cost;
        if geometry > MAX_GEOMETRY_BYTES {
            return Err("decoded mesh budget exceeded");
        }
        mesh_costs.push(mesh_cost);
    }
    let nodes = optional_array(json, "nodes")?;
    if nodes.len() > MAX_NODES {
        return Err("too many scene nodes");
    }
    let mut parents = vec![0u8; nodes.len()];
    let mut edges = vec![Vec::new(); nodes.len()];
    let mut instance_cost = 0u64;
    for (i, node) in nodes.iter().enumerate() {
        if node.get("skin").is_some() {
            return Err("skinned models are not supported");
        }
        if let Some(mesh) = node.get("mesh") {
            instance_cost += mesh_costs[index_of(mesh, mesh_costs.len())?];
            if instance_cost > MAX_GEOMETRY_BYTES {
                return Err("instanced mesh budget exceeded");
            }
        }
        for child in optional_array(node, "children")? {
            let child = index_of(child, nodes.len())?;
            if parents[child] != 0 {
                return Err("scene hierarchy must be a tree");
            }
            parents[child] = 1;
            edges[i].push(child);
        }
    }
    // Reject cycles and duplicate scene roots before scene instantiation.
    let mut pending = parents
        .iter()
        .enumerate()
        .filter_map(|(i, p)| (*p == 0).then_some(i))
        .collect::<Vec<_>>();
    let mut seen = 0usize;
    while let Some(node) = pending.pop() {
        seen += 1;
        pending.extend(edges[node].iter().copied());
    }
    if seen != nodes.len() {
        return Err("cyclic scene hierarchy");
    }
    let mut roots = vec![false; nodes.len()];
    for scene in optional_array(json, "scenes")? {
        for root in optional_array(scene, "nodes")? {
            let root = index_of(root, nodes.len())?;
            if parents[root] != 0 || roots[root] {
                return Err("invalid or duplicate scene root");
            }
            roots[root] = true;
        }
    }
    Ok(())
}

fn validate_material_budget(json: &Value) -> Result<(), &'static str> {
    let materials = optional_array(json, "materials")?;
    if materials.len() > MAX_MATERIALS {
        return Err("too many materials");
    }
    let mut used = vec![false; materials.len()];
    for mesh in optional_array(json, "meshes")? {
        for primitive in optional_array(mesh, "primitives")? {
            if let Some(material) = primitive.get("material") {
                used[index_of(material, materials.len())?] = true;
            }
        }
    }
    if used.iter().any(|used| !used) {
        return Err("unused materials are not supported");
    }
    Ok(())
}

fn bin_chunk(bytes: &[u8], header: usize) -> Result<&[u8], &'static str> {
    let length = u32_at(bytes, header).ok_or("missing binary chunk")? as usize;
    if bytes.get(header + 4..header + 8) != Some(b"BIN\0") {
        return Err("missing binary chunk");
    }
    let start = header + 8;
    let end = start
        .checked_add(length)
        .ok_or("invalid binary chunk length")?;
    bytes.get(start..end).ok_or("truncated binary chunk")
}
fn validate_buffer_extents(
    json: &Value,
    bytes: &[u8],
    bin_header: usize,
) -> Result<(), &'static str> {
    let buffers = optional_array(json, "buffers")?;
    let views = optional_array(json, "bufferViews")?;
    if buffers.is_empty() && views.is_empty() {
        return Ok(());
    }
    if buffers.len() != 1 {
        return Err("expected one embedded binary buffer");
    }
    let bin = bin_chunk(bytes, bin_header)?;
    let declared = buffers[0]["byteLength"]
        .as_u64()
        .ok_or("missing buffer length")?;
    if declared > bin.len() as u64 || bin.len() as u64 - declared > 3 {
        return Err("binary buffer length mismatch");
    }
    for view in views {
        if view["buffer"].as_u64() != Some(0) {
            return Err("invalid buffer view");
        }
        let start = view
            .get("byteOffset")
            .map_or(Some(0), Value::as_u64)
            .ok_or("invalid buffer view offset")?;
        let len = view["byteLength"]
            .as_u64()
            .ok_or("missing buffer view length")?;
        if start.checked_add(len).is_none_or(|end| end > declared) {
            return Err("buffer view exceeds binary data");
        }
    }
    Ok(())
}

fn validate_texture_budget(
    json: &Value,
    bytes: &[u8],
    bin_header: usize,
) -> Result<(), &'static str> {
    let images = optional_array(json, "images")?;
    let textures = optional_array(json, "textures")?;
    let samplers = optional_array(json, "samplers")?;
    if images.len() > MAX_TEXTURES || textures.len() > MAX_TEXTURES || samplers.len() > MAX_SAMPLERS
    {
        return Err("too many embedded images, texture instances or samplers");
    }
    if images.is_empty() {
        return if textures.is_empty() {
            Ok(())
        } else {
            Err("textures require source images")
        };
    }
    let bin = bin_chunk(bytes, bin_header)?;
    let views = json["bufferViews"]
        .as_array()
        .ok_or("missing buffer views")?;
    let mut image_bytes_decoded = Vec::new();
    for image in images {
        if image["mimeType"] != "image/png" {
            return Err("only embedded PNG textures are supported");
        }
        let index = image["bufferView"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or("invalid image buffer view")?;
        let view = views.get(index).ok_or("invalid image buffer view")?;
        if view["buffer"].as_u64() != Some(0) {
            return Err("invalid image buffer");
        }
        let offset = view
            .get("byteOffset")
            .map_or(Some(0), Value::as_u64)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or("invalid image offset")?;
        let size = view["byteLength"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or("invalid image size")?;
        let end = offset.checked_add(size).ok_or("invalid image extent")?;
        let image_bytes = bin.get(offset..end).ok_or("truncated image")?;
        let (w, h) = super::art::png_header_dimensions(image_bytes)
            .ok_or("invalid or oversized PNG texture")?;
        image_bytes_decoded.push(u64::from(w) * u64::from(h) * 4);
    }
    // Bevy decodes each glTF texture separately, including aliases of the
    // same source image (e.g. distinct samplers). Charge each instance.
    let mut used = vec![false; images.len()];
    let mut decoded = 0u64;
    for texture in textures {
        let source = index_of(&texture["source"], images.len())?;
        if let Some(sampler) = texture.get("sampler") {
            index_of(sampler, samplers.len())?;
        }
        used[source] = true;
        decoded += image_bytes_decoded[source];
        if decoded > MAX_TEXTURE_BYTES {
            return Err("decoded texture instance budget exceeded");
        }
    }
    if used.iter().any(|used| !used) {
        return Err("unused source images are not supported");
    }
    Ok(())
}

pub(crate) fn register_local_assets(app: &mut App) {
    let (glbs, images) = {
        let mut files = app.world_mut().resource_mut::<ModelFiles>();
        (
            files.glbs.take(),
            files
                .art
                .as_mut()
                .map(|art| std::mem::take(&mut art.local_images))
                .unwrap_or_default(),
        )
    };
    let registry = app
        .world()
        .resource::<bevy::asset::io::embedded::EmbeddedAssetRegistry>();
    let register = |name: &str, bytes: Vec<u8>| {
        let path = Path::new("slofox/local-cartoon").join(name);
        registry.insert_asset(path.clone(), &path, bytes);
    };
    if let Some(glbs) = glbs {
        for (name, bytes) in FILES.into_iter().zip(glbs) {
            register(name, bytes);
        }
    }
    for (name, bytes) in images {
        register(&name, bytes);
    }
}

#[derive(Component)]
pub(crate) struct VariantVisibility {
    pub cartoon: bool,
}

#[derive(Component)]
pub(crate) struct VariantMesh {
    pub classic: Handle<Mesh>,
    pub cartoon: Handle<Mesh>,
}

#[derive(Component)]
pub(crate) struct VariantMaterial {
    pub classic: Handle<StandardMaterial>,
    pub cartoon: Handle<StandardMaterial>,
}

#[derive(Component)]
pub(crate) struct CartoonScene {
    index: usize,
}

#[derive(Component)]
pub(crate) struct BoundRig(bool);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Eye,
    UpperLip,
    LowerLip,
    Interior,
    Teeth,
    Hair,
}

fn kind(name: &str) -> Option<Kind> {
    Some(match name {
        "EyeLeft" | "EyeRight" => Kind::Eye,
        "UpperLip" => Kind::UpperLip,
        "LowerLip" => Kind::LowerLip,
        "MouthInterior" => Kind::Interior,
        "Teeth" => Kind::Teeth,
        "HairSwing" => Kind::Hair,
        _ => return None,
    })
}

#[derive(Component)]
pub(crate) struct CartoonPart {
    host: usize,
    kind: Kind,
    rest: Transform,
}

pub(super) fn spawn_head(
    commands: &mut Commands,
    parent: Entity,
    assets: &AssetServer,
    index: usize,
) {
    let handle = assets
        .load_builder()
        .with_settings(|settings: &mut GltfLoaderSettings| {
            settings.load_cameras = false;
            settings.load_lights = false;
            settings.load_animations = false;
        })
        .load(format!("{LOCAL_PREFIX}{}#Scene0", FILES[index]));
    commands.spawn((
        CartoonScene { index },
        VariantVisibility { cartoon: true },
        WorldAssetRoot(handle),
        Transform::default(),
        Visibility::Hidden,
        ChildOf(parent),
    ));
}

pub(crate) fn bind_rig(
    ready: On<WorldInstanceReady>,
    roots: Query<&CartoonScene>,
    spawner: Res<WorldInstanceSpawner>,
    nodes: Query<(&Name, &Transform)>,
    mut commands: Commands,
) {
    let Ok(root) = roots.get(ready.entity) else {
        return;
    };
    let mut found = [0usize; 6];
    let mut parts = Vec::new();
    for entity in spawner.iter_instance_entities(ready.instance_id) {
        let Ok((name, transform)) = nodes.get(entity) else {
            continue;
        };
        let name = name.as_str();
        if let Some(index) = RIG_NAMES.iter().position(|&s| s == name) {
            found[index] += 1;
        }
        if let Some(kind) = kind(name) {
            parts.push((
                entity,
                CartoonPart {
                    host: root.index,
                    kind,
                    rest: *transform,
                },
            ));
        }
    }
    let valid = found == [1; 6];
    if valid {
        for (entity, part) in parts {
            commands
                .entity(entity)
                .insert((part, Visibility::Inherited));
        }
        eprintln!(
            "Cartoon model {}: animation pivots ready",
            FILES[root.index]
        );
    } else {
        eprintln!(
            "Cartoon model {}: incomplete animation rig",
            FILES[root.index]
        );
    }
    commands.entity(ready.entity).insert(BoundRig(valid));
}

// A switch is atomic for both characters. Pending/failed assets never conceal the classic hosts.
pub(crate) fn refresh(
    mut session: ResMut<Session>,
    server: Res<AssetServer>,
    roots: Query<(&WorldAssetRoot, Option<&BoundRig>), With<CartoonScene>>,
    mut variants: Query<(&VariantVisibility, &mut Visibility)>,
    mut meshes: Query<(&VariantMesh, &mut Mesh3d)>,
    mut materials: Query<(&VariantMaterial, &mut MeshMaterial3d<StandardMaterial>)>,
) {
    if session.cartoon_status != Status::Unavailable {
        let mut count = 0;
        let mut failed = false;
        for (handle, bound) in &roots {
            if bound.is_some_and(|b| b.0) {
                count += 1;
            }
            failed |= bound.is_some_and(|b| !b.0)
                || matches!(server.load_state(handle.id()), LoadState::Failed(_));
        }
        session.cartoon_status = if failed {
            Status::Invalid
        } else if count == 2 {
            Status::Ready
        } else {
            Status::Loading
        };
    }
    let enabled = session.options.cartoon_avatars && session.cartoon_status == Status::Ready;
    for (style, mut visibility) in &mut variants {
        let next = if style.cartoon == enabled {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != next {
            *visibility = next;
        }
    }
    for (style, mut mesh) in &mut meshes {
        let next = if enabled {
            &style.cartoon
        } else {
            &style.classic
        };
        if &mesh.0 != next {
            mesh.0 = next.clone();
        }
    }
    for (style, mut material) in &mut materials {
        let next = if enabled {
            &style.cartoon
        } else {
            &style.classic
        };
        if &material.0 != next {
            material.0 = next.clone();
        }
    }
}

pub(crate) fn animate(
    time: Res<Time>,
    session: Res<Session>,
    mut parts: Query<(&CartoonPart, &mut Transform, &mut Visibility)>,
) {
    let elapsed = time.elapsed_secs();
    for (part, mut transform, mut visibility) in &mut parts {
        let pose = session.poses[part.host];
        let jaw = pose.jaw_open.clamp(0.0, 1.0);
        let mouth_width = 1.0 - pose.lip_round * 0.35 + pose.lip_wide * 0.20;
        let phase = elapsed + part.host as f32 * 1.83;
        let blink_phase = phase.rem_euclid(4.7);
        let blink = if blink_phase < 0.16 {
            (blink_phase / 0.16 * std::f32::consts::PI).sin()
        } else {
            0.0
        };
        *transform = part.rest;
        match part.kind {
            Kind::Eye => transform.scale.y *= 1.0 - blink * 0.94,
            Kind::UpperLip => {
                transform.scale.x *= mouth_width;
                transform.translation.y += jaw * 0.003;
                transform.translation.z += pose.lip_round * 0.004;
            }
            Kind::LowerLip => {
                transform.scale.x *= mouth_width;
                transform.translation.y -= jaw * if part.host == 0 { 0.024 } else { 0.027 };
                transform.translation.z += pose.lip_round * 0.004;
            }
            Kind::Interior => {
                transform.scale.x *= mouth_width;
                if part.host == 0 {
                    transform.scale.y *= 1.0 + jaw * 4.5;
                } else {
                    // The Oli interior is authored at a small resting scale;
                    // interpolate to full-height rather than assuming unit rest.
                    transform.scale.y = part.rest.scale.y + (1.05 - part.rest.scale.y) * jaw;
                }
                transform.translation.y -= jaw * if part.host == 0 { 0.006 } else { 0.011 };
                *visibility = if jaw > 0.02 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            Kind::Teeth => {
                transform.scale.x *= mouth_width;
                // The Oli rig uses a compressed resting tooth row. Expand it with speech.
                if part.rest.scale.y < 0.02 {
                    transform.scale.y = part.rest.scale.y.max((jaw * 2.5).clamp(0.0, 0.6));
                }
                *visibility = if jaw > 0.10 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                };
            }
            Kind::Hair => {
                transform.rotation = part.rest.rotation
                    * Quat::from_rotation_z(
                        0.018 * (phase * 1.2).sin() + 0.006 * jaw * (phase * 3.0).sin(),
                    )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mock_glb(value: Value) -> Vec<u8> {
        let mut json = serde_json::to_vec(&value).unwrap();
        while !json.len().is_multiple_of(4) {
            json.push(b' ');
        }
        let mut bytes = b"glTF".to_vec();
        bytes.extend(2u32.to_le_bytes());
        bytes.extend(((20 + json.len()) as u32).to_le_bytes());
        bytes.extend((json.len() as u32).to_le_bytes());
        bytes.extend(b"JSON");
        bytes.extend(json);
        bytes
    }
    fn textured_glb(dimensions: &[(u32, u32)], depth: u8) -> Vec<u8> {
        let mut bin = Vec::new();
        let mut views = Vec::new();
        let mut images = Vec::new();
        for (i, &(w, h)) in dimensions.iter().enumerate() {
            let start = bin.len();
            bin.extend(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
            bin.extend(w.to_be_bytes());
            bin.extend(h.to_be_bytes());
            bin.extend([depth, 6, 0, 0, 0, 0, 0, 0]);
            views.push(serde_json::json!({"buffer":0,"byteOffset":start,"byteLength":32}));
            images.push(serde_json::json!({"mimeType":"image/png","bufferView":i}));
        }
        let nodes = RIG_NAMES.map(|name| serde_json::json!({"name":name}));
        let textures = (0..images.len())
            .map(|i| serde_json::json!({"source":i}))
            .collect::<Vec<_>>();
        let mut bytes = mock_glb(
            serde_json::json!({"scenes":[{}],"nodes":nodes,"images":images,"textures":textures,"bufferViews":views,"buffers":[{"byteLength":bin.len()}]}),
        );
        bytes.extend((bin.len() as u32).to_le_bytes());
        bytes.extend(b"BIN\0");
        bytes.extend(bin);
        let length = bytes.len() as u32;
        bytes[8..12].copy_from_slice(&length.to_le_bytes());
        bytes
    }
    #[test]
    fn texture_budget_bounds_count_dimensions_bit_depth_and_total_decoded_size() {
        assert!(validate_glb(&textured_glb(&[(1024, 1024); 4], 8)).is_ok());
        assert!(validate_glb(&textured_glb(&[(1, 1); 9], 8)).is_err());
        assert!(validate_glb(&textured_glb(&[(4097, 1)], 8)).is_err());
        assert!(validate_glb(&textured_glb(&[(1, 1)], 16)).is_err());
        assert!(validate_glb(&textured_glb(&[(4096, 4096); 2], 8)).is_ok());
        assert!(validate_glb(&textured_glb(&[(4096, 4096); 3], 8)).is_err());
        let mut invalid = textured_glb(&[(1, 1)], 8);
        invalid.pop();
        assert!(validate_glb(&invalid).is_err());
    }
    #[test]
    fn aliased_texture_instances_and_materials_are_bounded() {
        let bytes = textured_glb(&[(4096, 4096)], 8);
        let size = u32_at(&bytes, 12).unwrap() as usize;
        let mut metadata: Value = serde_json::from_slice(&bytes[20..20 + size]).unwrap();
        assert!(validate_texture_budget(&metadata, &bytes, 20 + size).is_ok());
        metadata["textures"] = serde_json::json!([{"source":0},{"source":0}]);
        assert!(validate_texture_budget(&metadata, &bytes, 20 + size).is_ok());
        metadata["textures"] = serde_json::json!([{"source":0},{"source":0},{"source":0}]);
        assert!(validate_texture_budget(&metadata, &bytes, 20 + size).is_err());
        metadata["textures"] = serde_json::json!(vec![serde_json::json!({"source":0}); 9]);
        assert!(validate_texture_budget(&metadata, &bytes, 20 + size).is_err());
        let mut material =
            serde_json::json!({"materials":[{}],"meshes":[{"primitives":[{"material":0}]}]});
        assert!(validate_material_budget(&material).is_ok());
        material["materials"] = serde_json::json!([{}, {}]);
        assert!(validate_material_budget(&material).is_err());
        material["materials"] = serde_json::json!(vec![serde_json::json!({}); MAX_MATERIALS + 1]);
        assert!(validate_material_budget(&material).is_err());
    }
    #[test]
    fn binary_buffer_views_must_fit_the_actual_chunk() {
        let mut bin = 4u32.to_le_bytes().to_vec();
        bin.extend(b"BIN\0");
        bin.extend([1, 2, 3, 4]);
        let mut metadata = serde_json::json!({"buffers":[{"byteLength":4}],"bufferViews":[{"buffer":0,"byteOffset":1,"byteLength":3}]});
        assert!(validate_buffer_extents(&metadata, &bin, 0).is_ok());
        metadata["bufferViews"][0]["byteLength"] = serde_json::json!(4);
        assert!(validate_buffer_extents(&metadata, &bin, 0).is_err());
        metadata["buffers"][0]["byteLength"] = serde_json::json!(5);
        assert!(validate_buffer_extents(&metadata, &bin, 0).is_err());
    }
    #[test]
    fn geometry_budget_rejects_sparse_oversized_repeated_and_cyclic_models() {
        let base = serde_json::json!({"bufferViews":[{"buffer":0,"byteLength":6_000_000}],"accessors":[{"bufferView":0,"type":"VEC3","componentType":5126,"count":500_000}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"nodes":[{"mesh":0}],"scenes":[{"nodes":[0]}]});
        assert!(validate_geometry_budget(&base).is_ok());
        let mut bad = base.clone();
        bad["accessors"][0]["count"] = serde_json::json!(500_001);
        assert!(validate_geometry_budget(&bad).is_err());
        let mut bad = base.clone();
        bad["accessors"][0]["sparse"] = serde_json::json!({"count":1});
        assert!(validate_geometry_budget(&bad).is_err());
        let mut bad = base.clone();
        bad["accessors"][0]["byteOffset"] = serde_json::json!(1);
        assert!(validate_geometry_budget(&bad).is_err());
        let mut bad = base.clone();
        bad["meshes"][0]["primitives"] =
            serde_json::json!(vec![base["meshes"][0]["primitives"][0].clone(); 3]);
        assert!(validate_geometry_budget(&bad).is_err());
        let mut bad = base.clone();
        bad["nodes"] = serde_json::json!([{"mesh":0},{"mesh":0},{"mesh":0}]);
        assert!(validate_geometry_budget(&bad).is_err());
        let mut bad = base.clone();
        bad["nodes"] = serde_json::json!([{"children":[1]},{"children":[0]}]);
        assert!(validate_geometry_budget(&bad).is_err());
        let mut bad = base;
        bad["nodes"] = serde_json::json!([{"children":[2]},{"children":[2]},{}]);
        assert!(validate_geometry_budget(&bad).is_err());
    }
    #[test]
    fn bounded_assets_reject_oversized_files_and_non_regular_entries() {
        let root = std::env::temp_dir().join(format!("slofox-asset-bounds-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let data = root.join("regular");
        fs::write(&data, b"12345").unwrap();
        assert_eq!(read_bounded(&data, 5).unwrap(), b"12345");
        assert!(read_bounded(&data, 4).is_none());
        assert!(read_bounded(&root, 5).is_none());
        #[cfg(unix)]
        {
            let symlink = root.join("symlink");
            std::os::unix::fs::symlink(&data, &symlink).unwrap();
            assert!(read_bounded(&symlink, 5).is_none());
            let fifo = root.join("fifo");
            assert!(
                std::process::Command::new("mkfifo")
                    .arg(&fifo)
                    .status()
                    .unwrap()
                    .success()
            );
            assert!(read_bounded(&fifo, 5).is_none());
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn rejects_external_resources_and_incomplete_rig() {
        let nodes = RIG_NAMES.map(|name| serde_json::json!({"name":name}));
        let good = serde_json::json!({"scenes":[{}],"nodes":nodes});
        assert!(validate_glb(&mock_glb(good.clone())).is_ok());
        let mut bad = good.clone();
        bad["images"] = serde_json::json!([{"uri":"../../secret.png"}]);
        assert!(validate_glb(&mock_glb(bad)).is_err());
        let mut bad = good.clone();
        bad["cameras"] = serde_json::json!([{}]);
        assert!(validate_glb(&mock_glb(bad)).is_err());
        let mut bad = good;
        bad["nodes"] = serde_json::json!([{"name":"EyeLeft"}]);
        assert!(validate_glb(&mock_glb(bad)).is_err());
        assert!(validate_glb(b"glTF").is_err());
    }
}
