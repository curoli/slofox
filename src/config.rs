use clap::{Parser, ValueEnum};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum MouthMode {
    Formants,
    Volume,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum CameraAngle {
    Front,
    Left,
    Right,
}
impl CameraAngle {
    pub fn index(self) -> usize {
        match self {
            Self::Front => 0,
            Self::Left => 1,
            Self::Right => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum, Default)]
pub enum StudioLayout {
    #[default]
    Talk,
    Demo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ShortsView {
    Wide,
    Jati,
    Oli,
}

#[derive(Parser, Debug, Clone)]
#[command(version, about = "Two audio-driven 3D talk show hosts for OBS")]
pub struct Options {
    #[arg(long, default_value = crate::signs::DEFAULT_SUBTITLE, help = "Subtitle on the studio wall sign")]
    pub subtitle: String,
    #[arg(long, value_parser = calendar_date, help = "Calendar date as YYYY-MM-DD (default: local date at startup)")]
    pub calendar_date: Option<chrono::NaiveDate>,
    #[arg(long, value_parser = calendar_time, help = "Studio time as HH:MM in local time (default: local time at startup)")]
    pub calendar_time: Option<chrono::NaiveTime>,
    #[arg(long, conflicts_with_all = ["demo_setup_preview", "cartoon_avatars", "classic_avatars", "cartoon_model_dir"], help = "Vertical 9:16 Shorts studio with standing hosts")]
    pub shorts: bool,
    #[arg(long, default_value_t = 720, value_parser = shorts_width, help = "Shorts window width (multiples of 9, height is 16:9 relative to width)")]
    pub shorts_width: u32,
    #[arg(long, default_value_t = 0.06, value_parser = shorts_gap, help = "Shorts gap between the standing host silhouettes")]
    pub shorts_gap: f32,
    #[arg(
        long,
        requires = "shorts",
        help = "Start Shorts with the lavender tonic arm effect enabled"
    )]
    pub shorts_drinks: bool,
    #[arg(long, requires_all = ["demo", "shorts"], value_enum, help = "Freeze a Shorts Talk view for synthetic visual QA")]
    pub shorts_view: Option<ShortsView>,
    #[arg(long, help = "Animate synthetic conversation without recording audio")]
    pub demo: bool,
    #[arg(
        long,
        requires = "demo",
        help = "Static concept preview of the demonstration set, without audio capture"
    )]
    pub demo_setup_preview: bool,
    #[arg(long, value_enum, default_value_t = StudioLayout::Talk, help = "Start in Talk or Demo studio arrangement (F4 switches; independent of synthetic --demo)")]
    pub studio_layout: StudioLayout,
    #[arg(
        long,
        value_name = "IMAGE",
        help = "Local PNG displayed on the demo monitor"
    )]
    pub demo_screen: Option<std::path::PathBuf>,
    #[arg(
        long,
        requires = "demo",
        help = "Synthetic demo with two overlapping voices (never opens audio devices)"
    )]
    pub demo_overlap: bool,
    #[arg(long, requires = "demo", value_parser = demo_gaze, help = "Freeze artwork gaze for visual QA: 0=left, 1=front, 2=right; fractions sample the live morph")]
    pub demo_gaze: Option<f32>,
    #[arg(
        long,
        help = "Decorate the studio for Christmas (also toggled through F2)"
    )]
    pub christmas: bool,
    #[arg(
        long,
        conflicts_with = "classic_avatars",
        help = "Use optional local Cartoon avatars (also toggled through F2)"
    )]
    pub cartoon_avatars: bool,
    #[arg(
        long,
        help = "Use the original procedural 3D avatars instead of the default cartoon artwork"
    )]
    pub classic_avatars: bool,
    #[arg(
        long,
        default_value_t = true,
        default_value_if("cartoon_avatars", "true", "false"),
        default_value_if("classic_avatars", "true", "false"),
        conflicts_with_all = ["cartoon_avatars", "classic_avatars"],
        help = "Use the illustrated 2.5D avatars (layered bundled artwork by default)"
    )]
    pub cartoon_art: bool,
    // Keep the former opt-in spelling as a compatibility alias. The shared
    // rig is now the default whenever we use the exact bundled drawings;
    // custom artwork has no compatible semantic masks.
    #[arg(long, default_value_t = true, default_value_if("cartoon_model_dir", clap::builder::ArgPredicate::IsPresent, "false"), conflicts_with_all = ["classic_avatars", "cartoon_avatars", "cartoon_model_dir"], help = "Use the bundled layered illustrated avatars (default)")]
    pub layered_avatars: bool,
    #[arg(long, requires = "demo", conflicts_with_all = ["classic_avatars", "cartoon_avatars", "cartoon_model_dir"], value_parser = demo_gaze, help = "Freeze gesture intensity (0=rest, 1=left arm, 2=right arm)")]
    pub demo_gesture: Option<f32>,
    #[arg(long, requires = "demo", conflicts_with_all = ["classic_avatars", "cartoon_avatars", "cartoon_model_dir"], value_parser = demo_jaw, help = "Freeze both mouths for visual QA (0=closed, 1=open)")]
    pub demo_jaw: Option<f32>,
    #[arg(
        long,
        value_name = "DIRECTORY",
        help = "Directory holding local GLB models and/or artwork manifest and PNGs"
    )]
    pub cartoon_model_dir: Option<std::path::PathBuf>,
    #[arg(
        long,
        help = "List PipeWire devices and application/media names for tab routing"
    )]
    pub list_devices: bool,
    #[arg(
        long,
        default_value = "slofox_browser",
        help = "PipeWire output sink name or object.serial for host 1"
    )]
    pub browser: String,
    #[arg(
        long,
        help = "Keep the browser tab with this exact PipeWire media.name routed to --browser"
    )]
    pub route_browser_tab: Option<String>,
    #[arg(
        long,
        default_value = "Firefox",
        help = "Exact PipeWire application.name used with --route-browser-tab"
    )]
    pub browser_application: String,
    #[arg(
        long,
        default_value = "auto",
        help = "PipeWire microphone source name or object.serial for host 2"
    )]
    pub microphone: String,
    #[arg(long, default_value = "8", value_parser = positive_float)]
    pub browser_gain: f32,
    #[arg(long, default_value = "8", value_parser = positive_float)]
    pub microphone_gain: f32,
    #[arg(
        long,
        value_enum,
        default_value = "formants",
        help = "Local vowel-like mouth shapes or the original volume-only animation"
    )]
    pub mouth_mode: MouthMode,
    #[arg(long, default_value = "1", value_parser = formant_scale, help = "Browser voice formant normalization (0.7–1.5; larger for higher resonances)")]
    pub browser_formant_scale: f32,
    #[arg(long, default_value = "1", value_parser = formant_scale, help = "Microphone voice formant normalization (0.7–1.5)")]
    pub microphone_formant_scale: f32,
    #[arg(long, default_value = "0.008", value_parser = threshold)]
    pub threshold: f32,
    #[arg(long, value_parser = threshold, help = "Optional independent Oli/microphone RMS threshold; omit for automatic artwork tuning")]
    pub microphone_threshold: Option<f32>,
    #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u64).range(0..=2000))]
    pub browser_delay_ms: u64,
    #[arg(long, default_value_t = 0, value_parser = clap::value_parser!(u64).range(0..=2000))]
    pub microphone_delay_ms: u64,
    #[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u64).range(15..=120))]
    pub fps: u64,
    #[arg(long, hide = true)]
    pub auto_camera: bool,
    #[arg(long, value_enum, default_value = "front", hide = true)]
    pub camera_angle: CameraAngle,
    #[arg(
        long,
        help = "Frame both faces closely for comparison with portrait references"
    )]
    pub portrait_preview: bool,
    #[arg(long, help = "Start with the diagnostic overlay hidden")]
    pub clean: bool,
    #[arg(
        long,
        help = "Print per-input resonance candidates once per second; no audio is saved"
    )]
    pub audio_diagnostics: bool,
    #[arg(long, value_parser = positive_float, help = "Exit after this many seconds (useful for a demo smoke test)")]
    pub seconds: Option<f32>,
    #[arg(long, help = "Save a PNG of the app window after five seconds")]
    pub screenshot: Option<String>,
    #[arg(long, default_value_t = 5.0, value_parser = positive_float, help = "Elapsed seconds before capturing the screenshot")]
    pub screenshot_after: f32,
}

impl Options {
    pub fn input_threshold(&self, host: usize) -> f32 {
        if host == 0 {
            self.threshold
        } else {
            self.microphone_threshold.unwrap_or({
                if self.cartoon_art {
                    self.threshold * 0.55
                } else {
                    self.threshold
                }
            })
        }
    }
}

fn shorts_width(value: &str) -> Result<u32, String> {
    let width: u32 = value.parse().map_err(|_| "expected an integer width")?;
    if !(360..=1080).contains(&width) || !width.is_multiple_of(9) {
        return Err("width must be a multiple of 9 between 360 and 1080".into());
    }
    Ok(width)
}

fn shorts_gap(value: &str) -> Result<f32, String> {
    let gap: f32 = value.parse().map_err(|_| "expected a number")?;
    if !gap.is_finite() || !(0.0..=0.30).contains(&gap) {
        return Err("gap must be between 0 and 0.30".into());
    }
    Ok(gap)
}

fn calendar_date(value: &str) -> Result<chrono::NaiveDate, String> {
    let date = chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| "expected a valid date as YYYY-MM-DD")?;
    if date.format("%Y-%m-%d").to_string() != value {
        return Err("expected a valid date as YYYY-MM-DD".into());
    }
    Ok(date)
}

fn calendar_time(value: &str) -> Result<chrono::NaiveTime, String> {
    let time = chrono::NaiveTime::parse_from_str(value, "%H:%M")
        .map_err(|_| "expected a valid time as HH:MM (24-hour clock)")?;
    if time.format("%H:%M").to_string() != value {
        return Err("expected a valid time as HH:MM (24-hour clock)".into());
    }
    Ok(time)
}

fn demo_gaze(value: &str) -> Result<f32, String> {
    let number: f32 = value.parse().map_err(|_| "expected a number")?;
    if number.is_finite() && (0.0..=2.0).contains(&number) {
        Ok(number)
    } else {
        Err("expected a gaze between 0 and 2".into())
    }
}

fn demo_jaw(value: &str) -> Result<f32, String> {
    let number: f32 = value.parse().map_err(|_| "expected a number")?;
    if number.is_finite() && (0.0..=1.0).contains(&number) {
        Ok(number)
    } else {
        Err("expected a jaw opening between 0 and 1".into())
    }
}

fn positive_float(value: &str) -> Result<f32, String> {
    let number: f32 = value.parse().map_err(|_| "expected a number")?;
    if number.is_finite() && number > 0.0 {
        Ok(number)
    } else {
        Err("expected a finite positive number".into())
    }
}

fn threshold(value: &str) -> Result<f32, String> {
    let number: f32 = value.parse().map_err(|_| "expected a number")?;
    if number.is_finite() && (0.0..1.0).contains(&number) {
        Ok(number)
    } else {
        Err("threshold must be between 0 (inclusive) and 1 (exclusive)".into())
    }
}

fn formant_scale(value: &str) -> Result<f32, String> {
    let number = positive_float(value)?;
    if (0.7..=1.5).contains(&number) {
        Ok(number)
    } else {
        Err("formant scale must be between 0.7 and 1.5".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_gaze_is_bounded_and_demo_only() {
        assert_eq!(
            Options::try_parse_from(["slofox", "--demo", "--demo-gaze", "0.5"])
                .unwrap()
                .demo_gaze,
            Some(0.5)
        );
        for invalid in ["-0.1", "2.1", "NaN", "inf"] {
            assert!(Options::try_parse_from(["slofox", "--demo", "--demo-gaze", invalid]).is_err());
        }
        assert!(Options::try_parse_from(["slofox", "--demo-gaze", "0.5"]).is_err());
    }
    #[test]
    fn fixed_jaw_requires_layered_demo_and_valid_range() {
        for value in ["0", "0.85", "1"] {
            let args = ["slofox", "--demo", "--layered-avatars", "--demo-jaw", value];
            assert!(Options::try_parse_from(args).is_ok());
        }
        for args in [
            vec!["slofox", "--layered-avatars", "--demo-jaw", "1"],
            vec!["slofox", "--demo", "--classic-avatars", "--demo-jaw", "1"],
            vec![
                "slofox",
                "--demo",
                "--cartoon-model-dir",
                "custom",
                "--demo-jaw",
                "1",
            ],
            vec!["slofox", "--demo", "--layered-avatars", "--demo-jaw", "1.1"],
            vec!["slofox", "--demo", "--layered-avatars", "--demo-jaw", "NaN"],
        ] {
            assert!(Options::try_parse_from(args).is_err());
        }
    }

    #[test]
    fn layers_are_default_and_demo_pose_is_guarded() {
        assert!(Options::parse_from(["slofox"]).layered_avatars);
        assert!(!Options::parse_from(["slofox", "--cartoon-model-dir", "custom"]).layered_avatars);
        let default_demo = Options::try_parse_from([
            "slofox",
            "--demo",
            "--demo-gesture",
            "1",
            "--demo-jaw",
            "0.85",
        ])
        .unwrap();
        assert!(default_demo.layered_avatars && default_demo.cartoon_art);
        assert_eq!(default_demo.demo_gesture, Some(1.0));
        assert_eq!(default_demo.demo_jaw, Some(0.85));
        let options = Options::try_parse_from([
            "slofox",
            "--demo",
            "--layered-avatars",
            "--demo-gesture",
            "1",
        ])
        .unwrap();
        assert!(options.layered_avatars && options.cartoon_art);
        assert_eq!(options.demo_gesture, Some(1.0));
        for args in [
            vec!["slofox", "--layered-avatars", "--classic-avatars"],
            vec![
                "slofox",
                "--layered-avatars",
                "--cartoon-model-dir",
                "custom",
            ],
            vec!["slofox", "--layered-avatars", "--demo-gesture", "1"],
            vec![
                "slofox",
                "--demo",
                "--cartoon-avatars",
                "--demo-gesture",
                "1",
            ],
            vec![
                "slofox",
                "--demo",
                "--layered-avatars",
                "--demo-gesture",
                "3",
            ],
        ] {
            assert!(Options::try_parse_from(args).is_err());
        }
    }
    #[test]
    fn cartoon_art_is_default_with_exclusive_classic_and_external_modes() {
        let defaults = Options::parse_from(["slofox"]);
        assert!(
            defaults.cartoon_art
                && defaults.layered_avatars
                && !defaults.cartoon_avatars
                && !defaults.classic_avatars
        );
        let classic = Options::parse_from(["slofox", "--classic-avatars"]);
        assert!(!classic.cartoon_art && !classic.cartoon_avatars && classic.classic_avatars);
        let rig = Options::parse_from(["slofox", "--cartoon-avatars"]);
        assert!(!rig.cartoon_art && rig.cartoon_avatars && !rig.classic_avatars);
        assert!(Options::try_parse_from(["slofox", "--classic-avatars", "--cartoon-art"]).is_err());
        assert!(
            Options::try_parse_from(["slofox", "--classic-avatars", "--cartoon-avatars"]).is_err()
        );
    }
    #[test]
    fn overlapping_demo_requires_demo_and_art_styles_are_exclusive() {
        assert!(Options::try_parse_from(["slofox", "--demo-overlap"]).is_err());
        assert!(
            Options::try_parse_from(["slofox", "--demo", "--demo-overlap"])
                .unwrap()
                .demo_overlap
        );
        assert!(Options::try_parse_from(["slofox", "--cartoon-art", "--cartoon-avatars"]).is_err());
    }

    #[test]
    fn studio_subtitle_and_calendar_date_have_defaults_and_overrides() {
        let defaults = Options::try_parse_from(["slofox"]).unwrap();
        assert_eq!(defaults.subtitle, crate::signs::DEFAULT_SUBTITLE);
        assert_eq!(defaults.calendar_date, None);
        let custom = Options::try_parse_from([
            "slofox",
            "--subtitle",
            "Sonderausgabe: Iris hat Geburtstag",
            "--calendar-date",
            "2026-10-17",
        ])
        .unwrap();
        assert_eq!(custom.subtitle, "Sonderausgabe: Iris hat Geburtstag");
        assert_eq!(custom.calendar_date.unwrap().to_string(), "2026-10-17");
        assert!(Options::try_parse_from(["slofox", "--calendar-date", "2028-02-29"]).is_ok());
        for invalid in [
            "2026-02-29",
            "2026-13-01",
            "2026-10-32",
            "2026-1-2",
            "17.10.2026",
        ] {
            assert!(Options::try_parse_from(["slofox", "--calendar-date", invalid]).is_err());
        }
    }

    #[test]
    fn studio_time_is_optional_and_validated_as_local_24_hour_time() {
        assert!(Options::parse_from(["slofox"]).calendar_time.is_none());
        for valid in ["00:00", "12:30", "23:59"] {
            let options = Options::try_parse_from(["slofox", "--calendar-time", valid]).unwrap();
            assert_eq!(
                options.calendar_time.unwrap().format("%H:%M").to_string(),
                valid
            );
        }
        for invalid in ["24:00", "00:60", "1:30", "12:00:00", "12.30", "noon"] {
            assert!(Options::try_parse_from(["slofox", "--calendar-time", invalid]).is_err());
        }
    }

    #[test]
    fn rejects_invalid_audio_and_timing_options() {
        for arguments in [
            vec!["slofox", "--threshold", "NaN"],
            vec!["slofox", "--threshold", "1"],
            vec!["slofox", "--browser-gain", "inf"],
            vec!["slofox", "--microphone-gain", "0"],
            vec!["slofox", "--browser-delay-ms", "2001"],
            vec!["slofox", "--fps", "0"],
            vec!["slofox", "--mouth-mode", "phonemes"],
            vec!["slofox", "--browser-formant-scale", "NaN"],
            vec!["slofox", "--microphone-formant-scale", "0.6"],
            vec!["slofox", "--browser-formant-scale", "1.6"],
        ] {
            assert!(Options::try_parse_from(arguments).is_err());
        }
    }

    #[test]
    fn independent_oli_threshold_preserves_jati_and_classic_defaults() {
        let classic = Options::parse_from(["slofox", "--classic-avatars"]);
        assert_eq!(classic.input_threshold(0), classic.input_threshold(1));
        let art = Options::parse_from(["slofox", "--cartoon-art"]);
        assert_eq!(art.input_threshold(0), classic.input_threshold(0));
        assert!(art.input_threshold(1) < art.input_threshold(0));
        let explicit =
            Options::parse_from(["slofox", "--cartoon-art", "--microphone-threshold", "0.002"]);
        assert_eq!(explicit.input_threshold(0), classic.threshold);
        assert_eq!(explicit.input_threshold(1), 0.002);
        let mut jati = crate::audio::Envelope::default();
        let mut oli = crate::audio::Envelope::default();
        assert_eq!(
            jati.update(0.006, art.browser_gain, art.input_threshold(0), 0.2)
                .jaw_open,
            0.0
        );
        assert!(
            oli.update(0.006, art.microphone_gain, art.input_threshold(1), 0.2)
                .jaw_open
                > 0.05
        );
        assert!(Options::try_parse_from(["slofox", "--microphone-threshold", "-1"]).is_err());
    }
    #[test]
    fn christmas_is_opt_in() {
        assert!(
            !Options::try_parse_from(["slofox", "--demo"])
                .unwrap()
                .christmas
        );
        assert!(
            Options::try_parse_from(["slofox", "--demo", "--christmas"])
                .unwrap()
                .christmas
        );
    }

    #[test]
    fn demo_setup_preview_requires_no_audio_demo_mode() {
        assert!(Options::try_parse_from(["slofox", "--demo-setup-preview"]).is_err());
        let opts = Options::try_parse_from(["slofox", "--demo", "--demo-setup-preview"]).unwrap();
        assert!(opts.demo && opts.demo_setup_preview);
    }
    #[test]
    fn portrait_preview_is_opt_in() {
        assert!(
            !Options::try_parse_from(["slofox", "--demo"])
                .unwrap()
                .portrait_preview
        );
        assert!(
            Options::try_parse_from(["slofox", "--demo", "--portrait-preview"])
                .unwrap()
                .portrait_preview
        );
    }

    #[test]
    fn formants_are_default_and_volume_remains_available() {
        let defaults = Options::try_parse_from(["slofox"]).unwrap();
        assert_eq!(defaults.mouth_mode, MouthMode::Formants);
        assert_eq!(defaults.browser_formant_scale, 1.0);
        assert!(!defaults.audio_diagnostics);
        assert!(
            Options::try_parse_from(["slofox", "--audio-diagnostics"])
                .unwrap()
                .audio_diagnostics
        );
        let volume = Options::try_parse_from([
            "slofox",
            "--mouth-mode",
            "volume",
            "--microphone-formant-scale",
            "1.2",
        ])
        .unwrap();
        assert_eq!(volume.mouth_mode, MouthMode::Volume);
        assert_eq!(volume.microphone_formant_scale, 1.2);
    }
}
