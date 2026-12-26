//! Optional, entirely procedural seasonal set dressing. Each seasonal root is
//! switched as one group, so repeated toggles never allocate or duplicate props.
use std::f32::consts::{PI, TAU};

use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology, prelude::*};

use super::{DESK_SURFACE_Y, Geometry, matte, object};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SeasonalVisibility {
    Normal,
    Christmas,
}
impl SeasonalVisibility {
    fn visible(self, christmas: bool) -> Visibility {
        if (self == Self::Christmas) == christmas {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    }
}

pub(crate) fn refresh_theme(
    session: Res<crate::Session>,
    mut roots: Query<(&SeasonalVisibility, &mut Visibility)>,
) {
    for (season, mut visibility) in &mut roots {
        let next = season.visible(session.options.christmas);
        if *visibility != next {
            *visibility = next;
        }
    }
}

fn root(c: &mut Commands, name: &'static str, origin: Vec3) -> Entity {
    c.spawn((
        Name::new(name),
        Transform::from_translation(origin),
        Visibility::Hidden,
        SeasonalVisibility::Christmas,
    ))
    .id()
}

fn shape(
    c: &mut Commands,
    parent: Entity,
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    position: Vec3,
    scale: Vec3,
) -> Entity {
    object(
        c,
        Some(parent),
        mesh,
        material,
        Transform::from_translation(position).with_scale(scale),
    )
}

fn glow(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
    emissive: LinearRgba,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        emissive,
        ..default()
    })
}

fn star() -> Mesh {
    // Triangle fan with alternating outer/inner radii. Two faces make the
    // ornament and flat biscuit visible from either camera side.
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    for i in 0..10 {
        let point = |index: usize| {
            let a = PI * 0.5 + index as f32 * TAU / 10.0;
            let r = if index.is_multiple_of(2) { 1.0 } else { 0.43 };
            [r * a.cos(), r * a.sin(), 0.0]
        };
        let a = point(i);
        let b = point(i + 1);
        for (one, two, nz) in [(a, b, 1.0), (b, a, -1.0)] {
            positions.extend([[0.0, 0.0, 0.0], one, two]);
            normals.extend([[0.0, 0.0, nz]; 3]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
}

fn rod(
    c: &mut Commands,
    parent: Entity,
    g: &Geometry,
    material: &Handle<StandardMaterial>,
    a: Vec3,
    b: Vec3,
    radius: f32,
) {
    let d = b - a;
    object(
        c,
        Some(parent),
        &g.cylinder,
        material,
        Transform::from_translation((a + b) * 0.5)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, d.normalize()))
            .with_scale(Vec3::new(radius, d.length(), radius)),
    );
}

pub(super) fn setup(
    c: &mut Commands,
    g: &Geometry,
    meshes: &mut Assets<Mesh>,
    m: &mut Assets<StandardMaterial>,
) {
    let cone = meshes.add(Cone::new(1.0, 1.0).mesh().resolution(24));
    let star = meshes.add(star());
    let torus = meshes.add(Torus::new(0.65, 1.0).mesh());
    let pine = matte(m, Color::srgb_u8(23, 85, 67));
    let pine_light = matte(m, Color::srgb_u8(40, 113, 81));
    let wine = matte(m, Color::srgb_u8(159, 39, 48));
    let gold = matte(m, Color::srgb_u8(233, 178, 73));
    let cream = matte(m, Color::srgb_u8(244, 235, 220));
    let wood = matte(m, Color::srgb_u8(114, 75, 39));
    let teal = matte(m, Color::srgb_u8(45, 122, 115));
    let cable = matte(m, Color::srgb_u8(29, 46, 37));
    let warm = glow(
        m,
        Color::srgb_u8(255, 213, 139),
        LinearRgba::new(4.0, 2.2, 0.7, 1.0),
    );
    let red_light = glow(
        m,
        Color::srgb_u8(220, 64, 46),
        LinearRgba::new(1.4, 0.18, 0.05, 1.0),
    );

    // Replace the floor plant with a decorated, layered fir.
    let tree = root(c, "Christmas tree and gifts", Vec3::new(2.72, 0.0, -0.52));
    shape(
        c,
        tree,
        &g.cylinder,
        &wood,
        Vec3::new(0.0, 0.30, 0.0),
        Vec3::new(0.07, 0.60, 0.07),
    );
    shape(
        c,
        tree,
        &g.cylinder,
        &wine,
        Vec3::new(0.0, 0.09, 0.0),
        Vec3::new(0.35, 0.18, 0.35),
    );
    for (i, (height, radius)) in [(0.64, 0.52), (1.03, 0.43), (1.40, 0.33), (1.74, 0.23)]
        .into_iter()
        .enumerate()
    {
        shape(
            c,
            tree,
            &cone,
            if i % 2 == 0 { &pine } else { &pine_light },
            Vec3::new(0.0, height, 0.0),
            Vec3::new(radius, 0.85, radius),
        );
        for n in 0..12 {
            let angle = n as f32 * TAU / 12.0 + i as f32 * 0.55;
            let offset = radius * 0.73;
            let point = Vec3::new(offset * angle.cos(), height - 0.17, offset * angle.sin());
            shape(
                c,
                tree,
                &g.sphere,
                if n % 3 == 0 {
                    &wine
                } else if n % 3 == 1 {
                    &gold
                } else {
                    &warm
                },
                point,
                Vec3::splat(0.039),
            );
            let next_a = angle + TAU / 12.0;
            let next = Vec3::new(offset * next_a.cos(), height - 0.17, offset * next_a.sin());
            rod(c, tree, g, &cable, point, next, 0.006);
        }
    }
    shape(
        c,
        tree,
        &star,
        &warm,
        Vec3::new(0.0, 2.23, 0.0),
        Vec3::splat(0.17),
    );
    // A second perpendicular star face keeps it readable from a side camera.
    object(
        c,
        Some(tree),
        &star,
        &warm,
        Transform::from_xyz(0.0, 2.23, 0.0)
            .with_rotation(Quat::from_rotation_y(PI * 0.5))
            .with_scale(Vec3::splat(0.17)),
    );
    for (p, size, wrap, ribbon) in [
        (
            Vec3::new(-0.40, 0.12, 0.27),
            Vec3::new(0.32, 0.24, 0.31),
            &wine,
            &gold,
        ),
        (
            Vec3::new(0.28, 0.15, 0.36),
            Vec3::new(0.31, 0.30, 0.28),
            &teal,
            &cream,
        ),
        (
            Vec3::new(-0.03, 0.09, 0.56),
            Vec3::new(0.26, 0.18, 0.23),
            &gold,
            &wine,
        ),
    ] {
        shape(c, tree, &g.cube, wrap, p, size);
        shape(
            c,
            tree,
            &g.cube,
            ribbon,
            p,
            Vec3::new(size.x + 0.005, size.y + 0.009, 0.045),
        );
        shape(
            c,
            tree,
            &g.cube,
            ribbon,
            p,
            Vec3::new(0.045, size.y + 0.009, size.z + 0.005),
        );
        for sign in [-1.0, 1.0] {
            object(
                c,
                Some(tree),
                &g.sphere,
                ribbon,
                Transform::from_translation(p + Vec3::new(sign * 0.047, size.y * 0.5 + 0.023, 0.0))
                    .with_rotation(Quat::from_rotation_z(sign * 0.35))
                    .with_scale(Vec3::new(0.057, 0.023, 0.028)),
            );
        }
    }

    // Advent wreath on the bookshelf, not in the animated hosts' hand space.
    let wreath = root(
        c,
        "Advent wreath with four candles",
        Vec3::new(-2.55, 1.70, -1.23),
    );
    shape(
        c,
        wreath,
        &torus,
        &pine,
        Vec3::new(0.0, 0.035, 0.0),
        Vec3::new(0.32, 0.25, 0.16),
    );
    for i in 0..20 {
        let a = i as f32 * TAU / 20.0;
        object(
            c,
            Some(wreath),
            &g.sphere,
            if i % 2 == 0 { &pine_light } else { &pine },
            Transform::from_xyz(0.26 * a.cos(), 0.05, 0.135 * a.sin())
                .with_rotation(Quat::from_rotation_y(-a))
                .with_scale(Vec3::new(0.07, 0.043, 0.042)),
        );
        if i % 3 == 0 {
            shape(
                c,
                wreath,
                &g.sphere,
                &wine,
                Vec3::new(0.28 * a.cos(), 0.09, 0.14 * a.sin()),
                Vec3::splat(0.027),
            );
        }
    }
    for i in 0..4 {
        let a = (i as f32 + 0.5) * TAU / 4.0;
        let x = 0.20 * a.cos();
        let z = 0.085 * a.sin();
        let height = 0.17 - i as f32 * 0.017;
        shape(
            c,
            wreath,
            &g.cylinder,
            &wine,
            Vec3::new(x, 0.07 + height * 0.5, z),
            Vec3::new(0.035, height, 0.035),
        );
        shape(
            c,
            wreath,
            &g.sphere,
            &warm,
            Vec3::new(x, 0.095 + height, z),
            Vec3::new(0.016, 0.037, 0.016),
        );
    }

    // Subtle warm strings over both framed pictures, away from broadcast signs.
    let strings = root(c, "Christmas wall lights", Vec3::ZERO);
    for side in [-1.0_f32, 1.0] {
        let point = |i: usize| {
            let t = i as f32 / 14.0;
            Vec3::new(
                side * (1.65 + 1.35 * t),
                2.95 - 0.23 * (PI * t).sin(),
                -1.48,
            )
        };
        for i in 0..14 {
            rod(c, strings, g, &cable, point(i), point(i + 1), 0.007);
            shape(
                c,
                strings,
                &g.sphere,
                if i % 5 == 1 { &red_light } else { &warm },
                point(i) + Vec3::new(0.0, -0.020, 0.025),
                Vec3::new(0.026, 0.035, 0.026),
            );
        }
    }
    // A plate of cookies occupies the former notes/book area, safely near the
    // front centre; the low shapes leave the animated arm envelope clear.
    let cookies = root(
        c,
        "Christmas cookie plate",
        Vec3::new(0.0, DESK_SURFACE_Y, 0.88),
    );
    let biscuit = matte(m, Color::srgb_u8(190, 123, 53));
    let chocolate = matte(m, Color::srgb_u8(102, 58, 39));
    let icing = matte(m, Color::srgb_u8(250, 237, 221));
    shape(
        c,
        cookies,
        &g.cylinder,
        &cream,
        Vec3::new(0.0, 0.016, 0.0),
        Vec3::new(0.235, 0.032, 0.205),
    );
    shape(
        c,
        cookies,
        &torus,
        &gold,
        Vec3::new(0.0, 0.032, 0.0),
        Vec3::new(0.225, 0.025, 0.195),
    );
    for (x, z, kind) in [
        (-0.10, -0.055, 0),
        (0.035, -0.10, 1),
        (0.13, -0.03, 2),
        (-0.11, 0.075, 2),
        (0.025, 0.05, 0),
        (0.13, 0.075, 1),
    ] {
        let p = Vec3::new(x, 0.047, z);
        if kind == 0 {
            shape(
                c,
                cookies,
                &g.cylinder,
                &biscuit,
                p,
                Vec3::new(0.055, 0.025, 0.055),
            );
            object(
                c,
                Some(cookies),
                &star,
                &icing,
                Transform::from_translation(p + Vec3::Y * 0.014)
                    .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                    .with_scale(Vec3::splat(0.047)),
            );
        } else if kind == 1 {
            shape(
                c,
                cookies,
                &g.cylinder,
                &chocolate,
                p,
                Vec3::new(0.049, 0.027, 0.049),
            );
            for i in 0..4 {
                let a = i as f32 * TAU / 4.0;
                shape(
                    c,
                    cookies,
                    &g.sphere,
                    &icing,
                    p + Vec3::new(a.cos() * 0.022, 0.016, a.sin() * 0.022),
                    Vec3::new(0.008, 0.006, 0.008),
                );
            }
        } else {
            shape(
                c,
                cookies,
                &torus,
                &biscuit,
                p,
                Vec3::new(0.052, 0.035, 0.052),
            );
            shape(
                c,
                cookies,
                &g.sphere,
                &wine,
                p,
                Vec3::new(0.025, 0.014, 0.025),
            );
        }
    }

    // Winter relief pictures share the original frames' positions and size.
    let sky = matte(m, Color::srgb_u8(97, 151, 179));
    let dusk = matte(m, Color::srgb_u8(69, 99, 145));
    let snow = matte(m, Color::srgb_u8(229, 240, 246));
    let ice = matte(m, Color::srgb_u8(168, 202, 220));
    for (side, background) in [(-1.0, &sky), (1.0, &dusk)] {
        let picture = root(
            c,
            "Winter wall picture",
            Vec3::new(side * 1.55, 2.24, -1.58),
        );
        shape(
            c,
            picture,
            &g.cube,
            &wood,
            Vec3::ZERO,
            Vec3::new(0.83, 0.64, 0.08),
        );
        shape(
            c,
            picture,
            &g.cube,
            background,
            Vec3::new(0.0, 0.0, 0.05),
            Vec3::new(0.73, 0.54, 0.015),
        );
        shape(
            c,
            picture,
            &g.sphere,
            &cream,
            Vec3::new(-0.19 * side, 0.15, 0.065),
            Vec3::new(0.058, 0.058, 0.006),
        );
        for i in 0..3 {
            let x = -0.22 + i as f32 * 0.22;
            shape(
                c,
                picture,
                &cone,
                &ice,
                Vec3::new(x, 0.015, 0.067 + i as f32 * 0.004),
                Vec3::new(0.15, 0.36 + (i % 2) as f32 * 0.08, 0.006),
            );
            shape(
                c,
                picture,
                &cone,
                &snow,
                Vec3::new(x, 0.119 + (i % 2) as f32 * 0.05, 0.086 + i as f32 * 0.003),
                Vec3::new(0.073, 0.15, 0.007),
            );
        }
        shape(
            c,
            picture,
            &g.cube,
            &snow,
            Vec3::new(0.0, -0.19, 0.11),
            Vec3::new(0.73, 0.16, 0.013),
        );
        for i in 0..3 {
            let x = if side < 0.0 {
                -0.20 + i as f32 * 0.19
            } else {
                -0.26 + i as f32 * 0.09
            };
            for level in 0..3 {
                shape(
                    c,
                    picture,
                    &cone,
                    if level == 1 { &pine_light } else { &pine },
                    Vec3::new(x, -0.09 + level as f32 * 0.055, 0.13),
                    Vec3::new(0.071 - level as f32 * 0.016, 0.14, 0.008),
                );
            }
        }
        if side > 0.0 {
            shape(
                c,
                picture,
                &g.cube,
                &wood,
                Vec3::new(0.16, -0.10, 0.135),
                Vec3::new(0.22, 0.16, 0.02),
            );
            shape(
                c,
                picture,
                &cone,
                &snow,
                Vec3::new(0.16, 0.015, 0.15),
                Vec3::new(0.145, 0.14, 0.009),
            );
            for x in [0.105, 0.215] {
                shape(
                    c,
                    picture,
                    &g.cube,
                    &gold,
                    Vec3::new(x, -0.09, 0.15),
                    Vec3::new(0.045, 0.048, 0.008),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seasonal_roots_swap_reversibly() {
        for christmas in [false, true, false] {
            assert_eq!(
                SeasonalVisibility::Normal.visible(christmas),
                if christmas {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                }
            );
            assert_eq!(
                SeasonalVisibility::Christmas.visible(christmas),
                if christmas {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                }
            );
        }
    }
}
