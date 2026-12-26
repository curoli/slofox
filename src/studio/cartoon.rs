//! Optional local 3D head assets. The existing studio/body rig is retained.
//! Personal GLB models remain external; the approved artwork is embedded.
use std::{
    fs,
    path::{Path, PathBuf},
};

use bevy::{
    asset::LoadState, gltf::GltfLoaderSettings, prelude::*, world_serialization::WorldInstanceReady,
};
use serde_json::Value;

use crate::Session;

const MAX_MODEL_BYTES: u64 = 48 * 1024 * 1024;
const MAX_JSON_BYTES: usize = 2 * 1024 * 1024;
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
    directory: Option<PathBuf>,
    has_glb: bool,
    pub(crate) art: Option<super::art::ArtConfig>,
}

impl ModelFiles {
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
        let has_glb = FILES
            .iter()
            .all(|name| validate_model(&directory.join(name)).is_ok());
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
        Self {
            directory: Some(directory),
            has_glb,
            art,
        }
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

    pub(crate) fn asset_directory(&self) -> Option<&str> {
        self.directory.as_deref().and_then(Path::to_str)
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

fn validate_model(path: &Path) -> Result<(), &'static str> {
    let metadata = fs::metadata(path).map_err(|_| "file not found")?;
    if !metadata.is_file() || metadata.len() > MAX_MODEL_BYTES {
        return Err("model not a bounded regular file");
    }
    let bytes = fs::read(path).map_err(|_| "could not read model")?;
    if bytes.len() as u64 > MAX_MODEL_BYTES {
        return Err("oversized model");
    }
    validate_glb(&bytes)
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
        .load(format!("{}#Scene0", FILES[index]));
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
