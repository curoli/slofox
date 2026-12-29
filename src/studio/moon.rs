//! Offline approximate lunar illumination for the fixed ballroom plate.
//! Phase is evaluated at the selected studio timestamp, converted to UTC.
//! The fixed Moon has a stylized, continuous bright-side tilt.
use chrono::{NaiveDate, NaiveDateTime};

const CENTER_X: f32 = 512.3;
const CENTER_Y: f32 = 277.0;
const RADIUS: f32 = 29.5;
const PATCH_RADIUS: f32 = 76.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct Phase {
    // Cosine of the Moon-centered Sun/Earth angle, from -1 (new) to +1 (full).
    toward_viewer: f32,
    // +1 = waxing (bright right), -1 = waning (bright left).
    side: f32,
}

impl Phase {
    pub(super) fn fraction(self) -> f32 {
        (1.0 + self.toward_viewer) * 0.5
    }

    /// The chosen artistic sky orientation: towards the appropriate side
    /// at full Moon, 45 degrees down at half Moon, and straight down at
    /// new Moon. The tilt is half the Sun/Earth phase angle; the square-root
    /// form is exactly the half-angle identity and stays continuous at new.
    fn direction(self) -> (f32, f32) {
        let f = self.fraction().clamp(0.0, 1.0);
        (self.side * f.sqrt(), (1.0 - f).sqrt())
    }

    fn light(self, x: f32, y: f32) -> f32 {
        // Rotate the spherical terminator, not the lunar texture. In the
        // basis aligned with the bright side, u points toward the Sun and
        // v is perpendicular to it. Pixel coordinates grow downwards.
        let (dx, dy) = self.direction();
        let u = dx * x + dy * y;
        let v = -dy * x + dx * y;
        let row_radius = (RADIUS * RADIUS - v * v).max(0.0).sqrt();
        let distance = u + self.toward_viewer * row_radius;
        // At the limiting phases the illuminated area is exactly zero or
        // one. Fade subpixel edge coverage so no visible line jumps sides
        // when waxing changes to waning at full Moon.
        let fraction = self.fraction();
        let edge = smoothstep(0.0, 0.002, fraction.min(1.0 - fraction));
        let base = if self.toward_viewer >= 0.0 { 1.0 } else { 0.0 };
        base + edge * (smoothstep(-0.8, 0.8, distance) - base)
    }
}

/// Low-precision solar and lunar ephemerides, suitable for a 60-pixel disc.
/// Solar coordinates: USNO, Computing Approximate Solar Coordinates:
/// https://aa.usno.navy.mil/faq/sun_approx
/// Lunar longitude and latitude: Astronomical Almanac (1984), D46, as
/// documented in NASA NTRS 19890007522, Appendix H:
/// https://ntrs.nasa.gov/api/citations/19890007522/downloads/19890007522.pdf
/// Includes the principal lunar orbital perturbations, rather than a
/// constant-length synodic-month approximation.
pub(super) fn for_moment(utc: NaiveDateTime) -> Phase {
    let epoch = NaiveDate::from_ymd_opt(2000, 1, 1)
        .unwrap()
        .and_hms_opt(12, 0, 0)
        .unwrap();
    // Fractional days from J2000.0 preserve the selected time of day.
    let d = utc.signed_duration_since(epoch).num_seconds() as f64 / 86_400.0;
    let t = d / 36_525.0;
    let sin = |deg: f64| deg.rem_euclid(360.0).to_radians().sin();
    let cos = |deg: f64| deg.rem_euclid(360.0).to_radians().cos();
    let g = 357.529 + 0.98560028 * d;
    let sun = 280.459 + 0.98564736 * d + 1.915 * sin(g) + 0.020 * sin(2.0 * g);
    let moon = 218.32 + 481267.833 * t + 6.29 * sin(134.9 + 477198.85 * t)
        - 1.27 * sin(259.2 - 413335.38 * t)
        + 0.66 * sin(235.7 + 890534.23 * t)
        + 0.21 * sin(269.9 + 954397.70 * t)
        - 0.19 * sin(357.5 + 35999.05 * t)
        - 0.11 * sin(186.6 + 966404.05 * t);
    let beta = 5.13 * sin(93.3 + 483202.03 * t) + 0.28 * sin(228.2 + 960400.87 * t)
        - 0.28 * sin(318.3 + 6003.18 * t)
        - 0.17 * sin(217.6 - 407332.20 * t);
    let difference = (moon - sun).rem_euclid(360.0);
    let cos_elongation = (cos(beta) * cos(difference)).clamp(-1.0, 1.0);
    // Correct the geocentric elongation for the finite distance to the
    // Sun, using the mean lunar distance (AU) and approximate solar distance.
    let sun_distance = 1.00014 - 0.01671 * cos(g) - 0.00014 * cos(2.0 * g);
    let ratio = 0.00257 / sun_distance;
    let toward_viewer = ((ratio - cos_elongation)
        / (1.0 + ratio * ratio - 2.0 * ratio * cos_elongation).sqrt())
    .clamp(-1.0, 1.0) as f32;
    Phase {
        toward_viewer,
        side: if difference < 180.0 { 1.0 } else { -1.0 },
    }
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// The original illustration has a warm baked-in halo. These sampled
// annular median excesses above the neighboring night sky allow us to
// dim the halo without scaling away the stars or changing the room.
fn halo(radius: f32) -> [f32; 3] {
    const SAMPLES: [(f32, [f32; 3]); 11] = [
        (30.0, [66.0, 42.0, 20.0]),
        (31.0, [72.0, 52.0, 35.0]),
        (35.0, [49.0, 35.0, 23.0]),
        (40.0, [30.0, 21.0, 14.0]),
        (45.0, [18.0, 13.0, 9.0]),
        (50.0, [11.0, 8.0, 5.0]),
        (55.0, [7.0, 5.0, 3.0]),
        (60.0, [4.0, 3.0, 2.0]),
        (65.0, [2.0, 1.0, 1.0]),
        (70.0, [1.0, 0.0, 0.0]),
        (PATCH_RADIUS, [0.0; 3]),
    ];
    for pair in SAMPLES.windows(2) {
        let [(a, lo), (b, hi)] = pair else {
            unreachable!()
        };
        if radius <= *b {
            let t = ((radius - a) / (b - a)).clamp(0.0, 1.0);
            return std::array::from_fn(|i| lo[i] + t * (hi[i] - lo[i]));
        }
    }
    [0.0; 3]
}

/// Shade only the Moon and its local halo in the original 1024x1536 RGBA
/// fixture. Always start from the immutable full-Moon plate, preventing
/// cumulative darkening during date edits. Alpha and all other pixels
/// remain bit-identical.
pub(super) fn shade_rgba(data: &mut [u8], phase: Phase) {
    const WIDTH: usize = 1024;
    const HEIGHT: usize = 1536;
    assert_eq!(data.len(), WIDTH * HEIGHT * 4);
    let fraction = phase.fraction();
    for y in (CENTER_Y - PATCH_RADIUS).floor() as usize..=(CENTER_Y + PATCH_RADIUS).ceil() as usize
    {
        for x in
            (CENTER_X - PATCH_RADIUS).floor() as usize..=(CENTER_X + PATCH_RADIUS).ceil() as usize
        {
            let nx = x as f32 - CENTER_X;
            let ny = y as f32 - CENTER_Y;
            let r = nx.hypot(ny);
            if r >= PATCH_RADIUS {
                continue;
            }
            let disc = 1.0 - smoothstep(RADIUS - 0.5, RADIUS + 1.0, r);
            let light = phase.light(nx, ny);
            let glow = halo(r);
            let start = (y * WIDTH + x) * 4;
            for k in 0..3 {
                let original = data[start + k] as f32;
                // Faint cool earthshine retains some lunar texture.
                let earthshine = [7.0, 10.0, 17.0][k] + 0.115 * original;
                let lunar = earthshine + light * (original - earthshine);
                // Subtract only the sampled excess glow, not stars.
                let sky = (original - (1.0 - fraction) * glow[k]).max(0.0);
                data[start + k] = (disc * lunar + (1.0 - disc) * sky)
                    .round()
                    .clamp(0.0, 255.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn for_date(date: NaiveDate) -> Phase {
        for_moment(date.and_hms_opt(12, 0, 0).unwrap())
    }

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn ephemeris_matches_usno_primary_phase_dates() {
        // USNO: 2026-12-09 new 00:52, 17 first quarter 05:42,
        // 24 full 01:28, 30 last quarter 18:59 (UTC).
        // Evaluate at noon, not at the instant of the phase itself.
        // https://aa.usno.navy.mil/calculated/moon/phases?date=2026-12-01&format=p&nump=8
        let new = for_date(date(2026, 12, 9));
        let first = for_date(date(2026, 12, 17));
        let full = for_date(date(2026, 12, 24));
        let last = for_date(date(2026, 12, 30));
        assert!(new.fraction() < 0.01);
        assert!(full.fraction() > 0.99);
        assert!((first.fraction() - 0.5).abs() < 0.05 && first.side > 0.0);
        assert!((last.fraction() - 0.5).abs() < 0.05 && last.side < 0.0);
        let today = for_date(date(2026, 12, 29));
        let new_year = for_date(date(2027, 1, 1));
        assert!((today.fraction() - 0.64).abs() < 0.02 && today.side < 0.0);
        assert!((new_year.fraction() - 0.33).abs() < 0.02 && new_year.side < 0.0);
    }

    #[test]
    fn time_changes_phase_within_the_same_date() {
        let d = date(2027, 1, 1);
        let midnight = for_moment(d.and_hms_opt(0, 0, 0).unwrap());
        let evening = for_moment(d.and_hms_opt(18, 0, 0).unwrap());
        assert!(midnight.fraction() > evening.fraction());
        assert!(midnight.fraction() - evening.fraction() > 0.05);
        assert!(midnight.side < 0.0 && evening.side < 0.0);
    }

    #[test]
    fn projected_terminator_has_right_area_and_side() {
        for toward in [-0.95f32, -0.5, 0.0, 0.5, 0.95] {
            for side in [-1.0, 1.0] {
                let p = Phase {
                    toward_viewer: toward,
                    side,
                };
                let mut disk = 0;
                let mut lit = 0.0;
                for y in -29..=29 {
                    for x in -29..=29 {
                        let (x, y) = (x as f32, y as f32);
                        if x.hypot(y) < RADIUS {
                            disk += 1;
                            lit += p.light(x, y);
                        }
                    }
                }
                assert!((lit / disk as f32 - p.fraction()).abs() < 0.015);
                let (dx, dy) = p.direction();
                assert!(p.light(dx * 28.5, dy * 28.5) > p.light(-dx * 28.5, -dy * 28.5));
            }
        }
    }

    #[test]
    fn bright_side_tilts_continuously_down_toward_new_moon() {
        for side in [-1.0f32, 1.0] {
            let at = |toward_viewer| Phase {
                toward_viewer,
                side,
            };
            assert_eq!(at(1.0).direction(), (side, 0.0));
            let (x, y) = at(0.0).direction();
            assert!((x - side * std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
            assert!((y - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
            assert_eq!(at(-1.0).direction(), (0.0, 1.0));
            let mut last_y = -1.0;
            for step in (0..=100).rev() {
                let (dx, dy) = at(step as f32 * 0.02 - 1.0).direction();
                assert!(dy >= last_y);
                assert!((dx.hypot(dy) - 1.0).abs() < 1e-5);
                last_y = dy;
            }
            // The limiting disc is independent of which side is selected.
            assert_eq!(at(1.0).light(-20.0, 5.0), 1.0);
            assert_eq!(at(-1.0).light(20.0, 5.0), 0.0);
        }
    }

    #[test]
    fn shade_never_changes_alpha_or_pixels_outside_moon_patch() {
        let mut pixels = vec![240; 1024 * 1536 * 4];
        shade_rgba(
            &mut pixels,
            Phase {
                toward_viewer: 0.0,
                side: 1.0,
            },
        );
        for (i, p) in pixels.as_chunks::<4>().0.iter().enumerate() {
            assert_eq!(p[3], 240);
            let x = (i % 1024) as f32 - CENTER_X;
            let y = (i / 1024) as f32 - CENTER_Y;
            if x.hypot(y) >= PATCH_RADIUS {
                assert_eq!(*p, [240; 4]);
            }
        }
        let pixel = |x: usize, y: usize| pixels[(y * 1024 + x) * 4];
        assert!(pixel(493, 277) < 70);
        assert_eq!(pixel(532, 277), 240);
    }
}
