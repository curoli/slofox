//! Explicit local persistence of non-private tuning parameters. Application
//! titles, selected devices, studio subtitle/date/time and command-only flags are
//! never written. Invalid profiles are rejected atomically.
use clap::{ArgMatches, Parser, parser::ValueSource};
use serde_json::{Value, json};
use slofox::config::{MouthMode, Options};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
fn path() -> Result<PathBuf, String> {
    select_path(
        std::env::var_os("SLOFOX_TUNING_DIR"),
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::var_os("HOME"),
    )
}
fn select_path(
    tuning_dir: Option<std::ffi::OsString>,
    config_dir: Option<std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> Result<PathBuf, String> {
    if let Some(dir) = tuning_dir.filter(|p| !p.is_empty()) {
        return Ok(PathBuf::from(dir).join("tuning.json"));
    }
    let base = config_dir
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .or_else(|| home.map(|h| PathBuf::from(h).join(".config")))
        .ok_or("No local configuration directory")?;
    Ok(base.join("slofox").join("tuning.json"))
}

fn profile(o: &Options, auto_camera: bool, overlay: bool) -> Value {
    json!({"version":1,"browser_gain":o.browser_gain,"microphone_gain":o.microphone_gain,"threshold":o.threshold,"microphone_threshold":o.microphone_threshold,"browser_delay_ms":o.browser_delay_ms,"microphone_delay_ms":o.microphone_delay_ms,"fps":o.fps,"mouth_mode":if o.mouth_mode==MouthMode::Formants{"formants"}else{"volume"},"browser_formant_scale":o.browser_formant_scale,"microphone_formant_scale":o.microphone_formant_scale,"audio_diagnostics":o.audio_diagnostics,"auto_camera":auto_camera,"portrait_preview":o.portrait_preview,"clean":!overlay})
}
const NUMERIC: &[(&str, &str)] = &[
    ("browser_gain", "browser-gain"),
    ("microphone_gain", "microphone-gain"),
    ("threshold", "threshold"),
    ("browser_delay_ms", "browser-delay-ms"),
    ("microphone_delay_ms", "microphone-delay-ms"),
    ("fps", "fps"),
    ("browser_formant_scale", "browser-formant-scale"),
    ("microphone_formant_scale", "microphone-formant-scale"),
];
const BOOLEAN: &[(&str, &str)] = &[
    ("audio_diagnostics", "audio-diagnostics"),
    ("auto_camera", "auto-camera"),
    ("portrait_preview", "portrait-preview"),
    ("clean", "clean"),
];
fn apply(m: &ArgMatches, o: &mut Options, p: &Value) -> Result<(), String> {
    if p["version"] != 1 {
        return Err("Unsupported tuning profile version".into());
    }
    let mut args = vec!["slofox".to_owned()];
    for (key, flag) in NUMERIC {
        let value = p
            .get(key)
            .filter(|v| v.is_number())
            .ok_or_else(|| format!("Invalid saved {key}"))?;
        args.push(format!("--{flag}={value}"));
    }
    if let Some(value) = p.get("microphone_threshold").filter(|v| !v.is_null()) {
        if !value.is_number() {
            return Err("Invalid saved microphone_threshold".into());
        }
        args.push(format!("--microphone-threshold={value}"));
    }
    let mouth = p["mouth_mode"].as_str().ok_or("Invalid saved mouth mode")?;
    args.push(format!("--mouth-mode={mouth}"));
    for (key, flag) in BOOLEAN {
        if p[key]
            .as_bool()
            .ok_or_else(|| format!("Invalid saved {key}"))?
        {
            args.push(format!("--{flag}"));
        }
    }
    let saved = Options::try_parse_from(args).map_err(|e| e.to_string())?;
    macro_rules! copy {($($field:ident),*)=>{$(if m.value_source(stringify!($field))!=Some(ValueSource::CommandLine){o.$field=saved.$field;})*};}
    copy!(
        browser_gain,
        microphone_gain,
        threshold,
        microphone_threshold,
        browser_delay_ms,
        microphone_delay_ms,
        fps,
        mouth_mode,
        browser_formant_scale,
        microphone_formant_scale,
        audio_diagnostics,
        auto_camera,
        portrait_preview,
        clean
    );
    Ok(())
}
pub(crate) fn load_defaults(matches: &ArgMatches, options: &mut Options) -> Result<(), String> {
    let path = path()?;
    let file = match fs::File::open(&path) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    if file.metadata().map_err(|e| e.to_string())?.len() > 16384 {
        return Err("Saved tuning profile is too large".into());
    }
    let profile = serde_json::from_reader(file).map_err(|e| e.to_string())?;
    apply(matches, options, &profile)
}
fn write_profile(path: &Path, p: &Value) -> Result<(), String> {
    let dir = path.parent().ok_or("No parent directory")?;
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let temp = dir.join(format!(".tuning-{}.tmp", std::process::id()));
    let mut flags = fs::OpenOptions::new();
    flags.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        flags.mode(0o600);
    }
    let mut file = flags.open(&temp).map_err(|e| e.to_string())?;
    let result = (|| -> Result<(), String> {
        serde_json::to_writer_pretty(&mut file, p).map_err(|e| e.to_string())?;
        file.write_all(b"\n").map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
        drop(file);
        fs::rename(&temp, path).map_err(|e| e.to_string())?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
pub(crate) fn save(options: &Options, auto_camera: bool, overlay: bool) -> Result<(), String> {
    write_profile(&path()?, &profile(options, auto_camera, overlay))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::{CommandFactory, FromArgMatches};
    #[test]
    fn persisted_profile_never_contains_private_source_details() {
        let o = Options::parse_from([
            "slofox",
            "--subtitle",
            "Private subtitle",
            "--browser",
            "private sink",
            "--route-browser-tab",
            "Private title",
            "--microphone",
            "private microphone",
            "--calendar-date",
            "2026-10-17",
            "--calendar-time",
            "11:23",
        ]);
        let p = profile(&o, false, true);
        let text = p.to_string();
        for value in [
            "Private",
            "private",
            "2026-10-17",
            "calendar_date",
            "calendar_time",
            "11:23",
            "route_browser_tab",
        ] {
            assert!(!text.contains(value));
        }
    }
    #[test]
    fn old_tuning_profiles_remain_valid_and_new_mic_setting_roundtrips() {
        let args = Options::command().get_matches_from(["slofox", "--cartoon-art"]);
        let mut o = Options::from_arg_matches(&args).unwrap();
        let saved = Options::parse_from(["slofox", "--microphone-threshold", "0.002"]);
        let mut p = profile(&saved, false, true);
        apply(&args, &mut o, &p).unwrap();
        assert_eq!(o.microphone_threshold, Some(0.002));
        p.as_object_mut().unwrap().remove("microphone_threshold");
        apply(&args, &mut o, &p).unwrap();
        assert_eq!(o.microphone_threshold, None);
        let explicit =
            Options::command().get_matches_from(["slofox", "--microphone-threshold", "0.003"]);
        let mut o = Options::from_arg_matches(&explicit).unwrap();
        apply(&explicit, &mut o, &profile(&saved, false, true)).unwrap();
        assert_eq!(o.microphone_threshold, Some(0.003));
    }
    #[test]
    fn explicit_cli_overrides_saved_values() {
        let args = Options::command().get_matches_from(["slofox", "--fps", "55"]);
        let mut o = Options::from_arg_matches(&args).unwrap();
        let saved = Options::parse_from(["slofox", "--fps", "20", "--browser-gain", "5"]);
        apply(&args, &mut o, &profile(&saved, true, false)).unwrap();
        assert_eq!(o.fps, 55);
        assert_eq!(o.browser_gain, 5.0);
        assert!(o.auto_camera);
        assert!(o.clean);
    }
    #[test]
    fn invalid_profile_does_not_apply_partial_changes() {
        let args = Options::command().get_matches_from(["slofox"]);
        let mut o = Options::from_arg_matches(&args).unwrap();
        let mut p = profile(&o, false, true);
        p["browser_gain"] = json!(7);
        p["fps"] = json!(999);
        assert!(apply(&args, &mut o, &p).is_err());
        assert_eq!(o.browser_gain, 8.0);
    }
    #[test]
    fn prototype_tuning_save_leaves_stable_profile_unchanged() {
        let root =
            std::env::temp_dir().join(format!("slofox-isolated-tuning-{}", std::process::id()));
        let stable = select_path(None, Some(root.join("stable").into_os_string()), None).unwrap();
        let proto = select_path(
            Some(root.join("prototype").into_os_string()),
            Some(root.join("stable").into_os_string()),
            None,
        )
        .unwrap();
        assert_ne!(stable, proto);
        let options = Options::parse_from(["slofox"]);
        write_profile(&stable, &profile(&options, false, true)).unwrap();
        let original = fs::read(&stable).unwrap();
        write_profile(&proto, &profile(&options, true, false)).unwrap();
        assert_eq!(fs::read(&stable).unwrap(), original);
        assert_ne!(fs::read(&proto).unwrap(), original);
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn save_roundtrip_updates_only_explicit_local_profile() {
        let dir = std::env::temp_dir().join(format!("slofox-tuning-test-{}", std::process::id()));
        let p = dir.join("tuning.json");
        let o = Options::parse_from([
            "slofox",
            "--browser-gain",
            "11",
            "--subtitle",
            "Never persist",
        ]);
        write_profile(&p, &profile(&o, false, true)).unwrap();
        let read: Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
        assert_eq!(read["browser_gain"], 11.0);
        assert!(read.get("subtitle").is_none());
        write_profile(&p, &profile(&o, true, false)).unwrap();
        let read: Value = serde_json::from_slice(&fs::read(&p).unwrap()).unwrap();
        assert_eq!(read["auto_camera"], true);
        assert_eq!(read["clean"], true);
        fs::remove_dir_all(dir).unwrap();
    }
}
