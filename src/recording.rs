//! Opt-in PipeWire setup. This module never changes the default sound device or
//! starts capture. The caller manages its capture processes separately.
use serde_json::Value;
use std::{
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex, mpsc},
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

pub const BROWSER_SINK: &str = "slofox_browser";
pub const BROWSER_DESCRIPTION: &str = "Slofox Browser";
const READY_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StreamSelector {
    pub application: String,
    pub title: String,
    pub process_binary: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaybackChoice {
    pub selector: StreamSelector,
    /// Multiple streams with identical attributes cannot be safely distinguished.
    pub count: usize,
}
fn props(node: &Value) -> &Value {
    &node["info"]["props"]
}
fn class(node: &Value, value: &str) -> bool {
    node["type"] == "PipeWire:Interface:Node" && props(node)["media.class"] == value
}
fn serial(node: &Value) -> Option<String> {
    scalar(&props(node)["object.serial"])
}
fn scalar(val: &Value) -> Option<String> {
    match val {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}
fn selector(graph: &[Value], node: &Value) -> Option<StreamSelector> {
    if !class(node, "Stream/Output/Audio") {
        return None;
    }
    let p = props(node);
    // Exclude the loopback forwarding stream itself. Only application-identified
    // playback streams with nonempty media titles are selectable.
    if p["node.name"]
        .as_str()
        .is_some_and(|s| s.starts_with("slofox_browser"))
    {
        return None;
    }
    let client = graph.iter().find(|n| {
        n["type"] == "PipeWire:Interface:Client"
            && n["id"].as_u64().is_some()
            && n["id"].as_u64() == p["client.id"].as_u64()
    });
    let client_property = |key: &str| client.and_then(|n| props(n)[key].as_str());
    let application = p["application.name"]
        .as_str()
        .or_else(|| client_property("application.name"))?
        .to_owned();
    let title = p["media.name"].as_str()?.to_owned();
    if application.trim().is_empty() || title.trim().is_empty() {
        return None;
    }
    Some(StreamSelector {
        application,
        title,
        process_binary: p["application.process.binary"]
            .as_str()
            .or_else(|| client_property("application.process.binary"))
            .map(str::to_owned),
    })
}
fn choices(graph: &[Value]) -> Vec<PlaybackChoice> {
    let mut counts = std::collections::BTreeMap::new();
    for key in graph.iter().filter_map(|n| selector(graph, n)) {
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .map(|(selector, count)| PlaybackChoice { selector, count })
        .collect()
}
fn bounded(tool: &str, args: &[&str]) -> Result<String, String> {
    let result = Command::new("timeout")
        .args(["--kill-after=1s", "3s", tool])
        .args(args)
        .output()
        .map_err(|e| format!("Cannot run {tool}: {e}"))?;
    if !result.status.success() {
        return Err(format!("{tool} failed ({})", result.status));
    }
    String::from_utf8(result.stdout).map_err(|e| format!("{tool}: {e}"))
}
fn graph() -> Result<Vec<Value>, String> {
    serde_json::from_str(&bounded("pw-dump", &[])?)
        .map_err(|e| format!("Invalid PipeWire graph: {e}"))
}
pub fn playback_streams() -> Result<Vec<PlaybackChoice>, String> {
    Ok(choices(&graph()?))
}
/// Single bounded graph snapshot for the recording picker. No devices are opened.
pub fn recording_sources() -> Result<(Vec<PlaybackChoice>, Vec<crate::audio::Device>), String> {
    let raw = bounded("pw-dump", &[])?;
    let graph: Vec<Value> =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid PipeWire graph: {e}"))?;
    let microphones = crate::audio::parse_devices(&raw)?
        .into_iter()
        .filter(|d| !d.is_sink)
        .collect();
    Ok((choices(&graph), microphones))
}

fn sink<'a>(g: &'a [Value], name: &str) -> Option<&'a Value> {
    g.iter()
        .find(|n| class(n, "Audio/Sink") && props(n)["node.name"] == name)
}
fn metadata<'a>(g: &'a [Value], id: u64, key: &str) -> Option<&'a Value> {
    g.iter().find(|n| {
        n["type"] == "PipeWire:Interface:Metadata" && n["props"]["metadata.name"] == "default"
    })?["metadata"]
        .as_array()?
        .iter()
        .find(|m| m["subject"].as_u64() == Some(id) && m["key"] == key)
}
fn default_sink(g: &[Value]) -> Option<String> {
    let v = &metadata(g, 0, "default.audio.sink")?["value"];
    v["name"].as_str().map(str::to_owned).or_else(|| {
        serde_json::from_str::<Value>(v.as_str()?).ok()?["name"]
            .as_str()
            .map(str::to_owned)
    })
}

/// The child is only present when this instance created the loopback. A legacy
/// loopback is borrowed and never killed. Drop the router before dropping this.
pub struct ManagedSink {
    name: String,
    identity: String,
    child: Option<Child>,
}
impl ManagedSink {
    pub fn ensure() -> Result<Self, String> {
        Self::ensure_named(BROWSER_SINK, BROWSER_DESCRIPTION)
    }
    fn ensure_named(name: &str, description: &str) -> Result<Self, String> {
        let g = graph()?;
        if let Some(s) = sink(&g, name) {
            if default_sink(&g).as_deref() == Some(name) {
                return Err("The dedicated Slofox output is the system default; select a regular listening output yourself before preparing".into());
            }
            if props(s)["node.description"] != description
                || props(s)["node.virtual"] != true
                || !g.iter().any(|n| {
                    class(n, "Stream/Output/Audio")
                        && props(n)["node.name"] == format!("{name}_monitor")
                        && !props(s)["node.group"].is_null()
                        && props(n)["node.group"] == props(s)["node.group"]
                })
            {
                return Err("Reserved Slofox sink name is already in use".into());
            }
            // Legacy script and managed sinks have the same stable name and description.
            return Ok(Self {
                name: name.into(),
                identity: serial(s).ok_or("Sink has no stable identity")?,
                child: None,
            });
        }
        let output = default_sink(&g)
            .filter(|n| n != name && sink(&g, n).is_some())
            .ok_or("No safe default listening output available")?;
        let token = format!(
            "{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        );
        let capture = format!(
            "{{ node.name = \"{name}\" node.description = \"{description}\" media.class = \"Audio/Sink\" audio.position = [ FL FR ] priority.session = 1 slofox.owner = \"{token}\" }}"
        );
        let playback = format!(
            "{{ node.name = \"{name}_monitor\" node.description = \"Slofox Browser Listening\" node.passive = true audio.position = [ FL FR ] }}"
        );
        let child = Command::new("pw-loopback")
            .args([
                "--capture-props",
                &capture,
                "--playback-props",
                &playback,
                "--playback",
                &output,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Cannot start pw-loopback: {e}"))?;
        // Wrap immediately so every error path kills only our own subprocess.
        let mut this = Self {
            name: name.into(),
            identity: String::new(),
            child: Some(child),
        };
        let start = Instant::now();
        loop {
            if let Some(exit) = this
                .child
                .as_mut()
                .unwrap()
                .try_wait()
                .map_err(|e| e.to_string())?
            {
                return Err(format!("pw-loopback exited: {exit}"));
            }
            let g = graph()?;
            if let Some(s) = sink(&g, name) {
                if props(s)["slofox.owner"] != token {
                    return Err("Another process created the reserved sink".into());
                }
                if default_sink(&g).as_deref() == Some(name) {
                    return Err(
                        "PipeWire selected the virtual sink as default; aborting preparation"
                            .into(),
                    );
                }
                this.identity = serial(s).ok_or("Sink has no stable identity")?;
                return Ok(this);
            }
            if start.elapsed() >= READY_TIMEOUT {
                return Err("Timed out waiting for the Slofox audio sink".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn serial(&self) -> &str {
        &self.identity
    }
    pub fn owned(&self) -> bool {
        self.child.is_some()
    }
    pub fn available(&self) -> Result<bool, String> {
        Ok(sink(&graph()?, &self.name).and_then(serial).as_deref() == Some(&self.identity))
    }
}
impl Drop for ManagedSink {
    fn drop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RoutingStatus {
    Waiting,
    Routed,
    Ambiguous,
    ManuallyChanged,
    Error(String),
}
#[derive(Clone, Debug)]
struct Move {
    id: u64,
    serial: String,
    original: String,
    original_serial: String,
    old_metadata: Option<(String, String)>,
    confirmed: bool,
    since: Instant,
}
fn destinations(g: &[Value], id: u64) -> Vec<u64> {
    let mut d: Vec<_> = g
        .iter()
        .filter(|n| {
            n["type"] == "PipeWire:Interface:Link"
                && n["info"]["output-node-id"].as_u64() == Some(id)
        })
        .filter_map(|n| n["info"]["input-node-id"].as_u64())
        .collect();
    d.sort_unstable();
    d.dedup();
    d
}
fn old_move(g: &[Value], stream: &Value, sink_id: u64) -> Result<Option<Move>, String> {
    let id = stream["id"].as_u64().ok_or("Stream has no node ID")?;
    let d = destinations(g, id);
    if d == [sink_id] {
        return Ok(None);
    }
    if d.len() != 1 {
        return Err("Selected stream does not have one unambiguous original output yet".into());
    }
    let original = g
        .iter()
        .find(|n| n["id"].as_u64() == Some(d[0]) && class(n, "Audio/Sink"))
        .ok_or("Original output is not an audio sink")?;
    let old_metadata = metadata(g, id, "target.object")
        .map(|m| {
            let value = scalar(&m["value"]).ok_or("Unsupported previous target metadata")?;
            let ty = m["type"]
                .as_str()
                .ok_or("Previous target metadata has no type")?
                .to_owned();
            Ok::<_, &str>((value, ty))
        })
        .transpose()?;
    Ok(Some(Move {
        id,
        serial: serial(stream).ok_or("Stream has no stable identity")?,
        original: props(original)["node.name"]
            .as_str()
            .ok_or("Original sink has no name")?
            .into(),
        original_serial: serial(original).ok_or("Original sink has no serial")?,
        old_metadata,
        confirmed: false,
        since: Instant::now(),
    }))
}
fn metadata_is_ours(g: &[Value], m: &Move, name: &str) -> bool {
    metadata(g, m.id, "target.object")
        .is_some_and(|x| x["value"] == name && x["type"] == "Spa:String")
}
fn same_stream(g: &[Value], m: &Move) -> bool {
    g.iter().any(|n| {
        class(n, "Stream/Output/Audio")
            && n["id"].as_u64() == Some(m.id)
            && serial(n).as_deref() == Some(&m.serial)
    })
}
fn set_target(id: u64, value: &str, ty: &str) -> Result<(), String> {
    bounded(
        "pw-metadata",
        &[&id.to_string(), "target.object", value, ty],
    )
    .map(|_| ())
}
fn restore(g: &[Value], m: &Move, name: &str, sink_identity: &str) -> Result<(), String> {
    // Never touch recycled IDs or a destination the user has since changed.
    if !same_stream(g, m) || !metadata_is_ours(g, m, name) {
        return Ok(());
    }
    let target = sink(g, name)
        .filter(|s| serial(s).as_deref() == Some(sink_identity))
        .and_then(|s| s["id"].as_u64());
    let original =
        sink(g, &m.original).filter(|s| serial(s).as_deref() == Some(&m.original_serial));
    let d = destinations(g, m.id);
    let Some(original) = original else {
        return Err("Previous output disappeared; cannot restore it safely".into());
    };
    let Some(oid) = original["id"].as_u64() else {
        return Ok(());
    };
    if !target.is_some_and(|t| d == [t]) && !(!m.confirmed && d == [oid]) {
        return Ok(());
    }
    if let Some((value, ty)) = &m.old_metadata {
        if value == &m.original || value == &m.original_serial {
            set_target(m.id, value, ty)
        } else {
            // Old metadata was stale or did not describe the verified original
            // route. Restore that actual output, not the stale arbitrary target.
            set_target(m.id, &m.original, "Spa:String")
        }
    } else if default_sink(g).as_deref() == Some(&m.original) {
        bounded("pw-metadata", &["-d", &m.id.to_string(), "target.object"]).map(|_| ())
    } else {
        set_target(m.id, &m.original, "Spa:String")
    }
}

pub struct ManagedRouter {
    stop: mpsc::Sender<()>,
    worker: Option<JoinHandle<Result<(), String>>>,
    status: Arc<Mutex<RoutingStatus>>,
}
impl ManagedRouter {
    pub fn start(selection: StreamSelector, sink: &ManagedSink) -> Result<Self, String> {
        let (stop, rx) = mpsc::channel();
        let status = Arc::new(Mutex::new(RoutingStatus::Waiting));
        let shared = status.clone();
        let name = sink.name.clone();
        let identity = sink.identity.clone();
        let worker = thread::Builder::new()
            .name("managed-browser-routing".into())
            .spawn(move || {
                let mut active: Option<Move> = None;
                let mut blocked = std::collections::BTreeSet::new();
                loop {
                    let result = (|| -> Result<RoutingStatus, String> {
                        let g = graph()?;
                        let target = sink_node_id(&g, &name, &identity)?;
                        let matches: Vec<_> = g
                            .iter()
                            .filter(|n| selector(&g,n).as_ref() == Some(&selection))
                            .collect();
                        // A dedicated sink must not contain unrelated playback.
                        // Never move another application's stream to fix this;
                        // restore our own route and ask the operator to resolve it.
                        let selected_id = if matches.len() == 1 { matches[0]["id"].as_u64() } else { None };
                        let foreign_input = g.iter().any(|n| n["type"] == "PipeWire:Interface:Link" && n["info"]["input-node-id"].as_u64() == Some(target) && n["info"]["output-node-id"].as_u64() != selected_id);
                        if foreign_input {
                            if let Some(m) = active.as_ref() {
                                restore(&g, m, &name, &identity)?;
                                active = None;
                            }
                            return Ok(if matches.len()>1 { RoutingStatus::Ambiguous } else { RoutingStatus::Error("Another stream is using the dedicated Slofox output; stop OBS recording and resolve the conflict".into()) });
                        }
                        if let Some(m) = active.as_mut() {
                            if !same_stream(&g, m) {
                                active = None;
                            } else if !metadata_is_ours(&g, m, &name)
                                || (m.confirmed && destinations(&g, m.id) != [target])
                            {
                                blocked.insert(m.serial.clone());
                                active = None;
                            } else if matches.len() != 1 || matches[0]["id"].as_u64() != Some(m.id)
                            {
                                restore(&g, m, &name, &identity)?;
                                active = None;
                                return Ok(if matches.len() > 1 {
                                    RoutingStatus::Ambiguous
                                } else {
                                    RoutingStatus::Waiting
                                });
                            } else if destinations(&g, m.id) == [target] {
                                m.confirmed = true;
                                return Ok(RoutingStatus::Routed);
                            } else if m.since.elapsed() > READY_TIMEOUT {
                                return Err(
                                    "PipeWire did not confirm the requested audio route".into()
                                );
                            } else {
                                return Ok(RoutingStatus::Waiting);
                            }
                        }
                        if matches.len() > 1 {
                            return Ok(RoutingStatus::Ambiguous);
                        }
                        let Some(stream) = matches.first() else {
                            return Ok(RoutingStatus::Waiting);
                        };
                        if let Some(s) = serial(stream)
                            && blocked.contains(&s)
                        {
                            return Ok(RoutingStatus::ManuallyChanged);
                        }
                        if let Some(m) = old_move(&g, stream, target)? {
                            // Remember before changing anything, including a failed command.
                            active = Some(m);
                            set_target(active.as_ref().unwrap().id, &name, "Spa:String")?;
                            Ok(RoutingStatus::Waiting)
                        } else {
                            Ok(RoutingStatus::Routed)
                        }
                    })();
                    *shared.lock().unwrap() = result.unwrap_or_else(RoutingStatus::Error);
                    if rx.recv_timeout(Duration::from_secs(1))
                        != Err(mpsc::RecvTimeoutError::Timeout)
                    {
                        break;
                    }
                }
                if let Some(m) = active {
                    restore(&graph()?, &m, &name, &identity)?;
                }
                Ok(())
            })
            .map_err(|e| format!("Cannot start routing worker: {e}"))?;
        Ok(Self {
            stop,
            worker: Some(worker),
            status,
        })
    }
    pub fn status(&self) -> RoutingStatus {
        self.status.lock().unwrap().clone()
    }
    pub fn stop(mut self) -> Result<(), String> {
        self.shutdown()
    }
    fn shutdown(&mut self) -> Result<(), String> {
        let _ = self.stop.send(());
        if let Some(w) = self.worker.take() {
            w.join()
                .map_err(|_| "Routing worker panicked".to_string())?
        } else {
            Ok(())
        }
    }
}
fn sink_node_id(g: &[Value], name: &str, identity: &str) -> Result<u64, String> {
    sink(g, name)
        .filter(|s| serial(s).as_deref() == Some(identity))
        .and_then(|s| s["id"].as_u64())
        .ok_or("Dedicated Slofox sink disappeared".into())
}
impl Drop for ManagedRouter {
    fn drop(&mut self) {
        let _ = self.shutdown();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn graph_fixture() -> Vec<Value> {
        vec![
            json!({"type":"PipeWire:Interface:Node","id":1,"info":{"props":{"media.class":"Audio/Sink","node.name":"speakers","object.serial":100}}}),
            json!({"type":"PipeWire:Interface:Node","id":2,"info":{"props":{"media.class":"Audio/Sink","node.name":"slofox_browser","object.serial":200}}}),
            json!({"type":"PipeWire:Interface:Node","id":3,"info":{"props":{"media.class":"Stream/Output/Audio","application.name":"Firefox","media.name":"Talk","application.process.binary":"firefox","object.serial":300}}}),
            json!({"type":"PipeWire:Interface:Node","id":4,"info":{"props":{"media.class":"Stream/Output/Audio","application.name":"Firefox","media.name":"Other","application.process.binary":"firefox","object.serial":400}}}),
            json!({"type":"PipeWire:Interface:Link","info":{"output-node-id":3,"input-node-id":1}}),
            json!({"type":"PipeWire:Interface:Link","info":{"output-node-id":3,"input-node-id":1}}),
            json!({"type":"PipeWire:Interface:Metadata","props":{"metadata.name":"default"},"metadata":[{"subject":0,"key":"default.audio.sink","type":"Spa:String:JSON","value":{"name":"speakers"}},{"subject":3,"key":"target.object","type":"Spa:String","value":"speakers"}]}),
        ]
    }
    #[test]
    fn exact_choices_and_ambiguity() {
        let mut g = graph_fixture();
        assert_eq!(choices(&g).len(), 2);
        let mut alias = g[2].clone();
        alias["id"] = json!(99);
        alias["info"]["props"]["object.serial"] = json!(999);
        g.push(alias);
        assert_eq!(
            choices(&g)
                .iter()
                .find(|c| c.selector.title == "Talk")
                .unwrap()
                .count,
            2
        );
        g.last_mut().unwrap()["info"]["props"]["application.process.binary"] =
            json!("other-browser");
        assert_eq!(choices(&g).len(), 3);
    }
    #[test]
    fn uses_exact_pipewire_client_identity_when_node_omits_binary() {
        let mut g = graph_fixture();
        g[2]["info"]["props"]
            .as_object_mut()
            .unwrap()
            .remove("application.process.binary");
        g[2]["info"]["props"]["client.id"] = json!(77);
        g.push(json!({"type":"PipeWire:Interface:Client","id":77,"info":{"props":{"application.process.binary":"firefox"}}}));
        assert_eq!(
            selector(&g, &g[2]).unwrap().process_binary.as_deref(),
            Some("firefox")
        );
    }
    #[test]
    fn snapshots_original_identity_and_metadata() {
        let mut g = graph_fixture();
        let m = old_move(&g, &g[2], 2).unwrap().unwrap();
        assert_eq!(m.original, "speakers");
        assert_eq!(m.original_serial, "100");
        assert_eq!(
            m.old_metadata,
            Some(("speakers".into(), "Spa:String".into()))
        );
        assert!(same_stream(&g, &m));
        g[2]["info"]["props"]["object.serial"] = json!(999);
        assert!(!same_stream(&g, &m));
        assert_eq!(default_sink(&g), Some("speakers".into()));
    }
    #[test]
    fn refuses_ambiguous_destinations_or_recycled_sink() {
        let mut g = graph_fixture();
        g.push(
            json!({"type":"PipeWire:Interface:Link","info":{"output-node-id":3,"input-node-id":2}}),
        );
        assert!(old_move(&g, &g[2], 2).is_err());
        assert!(sink_node_id(&g, "slofox_browser", "wrong-serial").is_err());
        assert_eq!(sink_node_id(&g, "slofox_browser", "200").unwrap(), 2);
    }
    /// Explicit local integration smoke: creates only a uniquely named dummy
    /// loopback, proves ownership/borrowing and cleans it up. Does not route any
    /// existing stream or open a microphone or recording service.
    #[test]
    #[ignore = "requires local PipeWire; opt-in creates temporary unique sink"]
    fn local_loopback_lifecycle() {
        let name = format!("slofox_browser_test_{}", std::process::id());
        let before = default_sink(&graph().unwrap());
        let owned = ManagedSink::ensure_named(&name, "Slofox Test Sink").unwrap();
        assert!(owned.owned());
        assert!(owned.available().unwrap());
        if let Ok(output) = Command::new("ffmpeg")
            .args(["-hide_banner", "-sources", "pulse"])
            .output()
        {
            let listing = String::from_utf8_lossy(&output.stderr).to_string()
                + &String::from_utf8_lossy(&output.stdout);
            assert!(
                listing.contains(&format!("{name}.monitor")),
                "Pulse monitor did not appear: {name}.monitor"
            );
        }
        let borrowed = ManagedSink::ensure_named(&name, "Slofox Test Sink").unwrap();
        assert!(!borrowed.owned());
        drop(borrowed);
        assert!(owned.available().unwrap());
        assert_eq!(default_sink(&graph().unwrap()), before);
        drop(owned);
        for _ in 0..30 {
            if sink(&graph().unwrap(), &name).is_none() {
                assert_eq!(default_sink(&graph().unwrap()), before);
                return;
            }
            thread::sleep(Duration::from_millis(100));
        }
        panic!("Owned loopback did not disappear");
    }
    #[test]
    #[ignore = "requires local PipeWire; opt-in routes only a uniquely named silent test stream"]
    fn local_exact_route_and_restore() {
        let nonce = std::process::id();
        let original = ManagedSink::ensure_named(
            &format!("slofox_browser_original_{nonce}"),
            "Slofox Original Test",
        )
        .unwrap();
        let destination = ManagedSink::ensure_named(
            &format!("slofox_browser_destination_{nonce}"),
            "Slofox Destination Test",
        )
        .unwrap();
        let title = format!("Slofox silent route test {nonce}");
        let application = format!("Slofox test {nonce}");
        let properties =
            format!("{{ application.name = \"{application}\" media.name = \"{title}\" }}");
        struct TestChild(Child);
        impl Drop for TestChild {
            fn drop(&mut self) {
                let _ = self.0.kill();
                let _ = self.0.wait();
            }
        }
        let launch = || {
            TestChild(
                Command::new("pw-cat")
                    .args([
                        "--playback",
                        "--raw",
                        "--target",
                        original.name(),
                        "--properties",
                        &properties,
                        "--media-role",
                        "Test",
                        "--rate",
                        "48000",
                        "--channels",
                        "2",
                        "--format",
                        "s16",
                        "-",
                    ])
                    .stdin(std::fs::File::open("/dev/zero").unwrap())
                    .stdout(Stdio::null())
                    .stderr(Stdio::inherit())
                    .spawn()
                    .unwrap(),
            )
        };
        let stream = launch();
        let wait = |predicate: &dyn Fn(&[Value]) -> bool| {
            for _ in 0..50 {
                let g = graph().unwrap();
                if predicate(&g) {
                    return g;
                }
                thread::sleep(Duration::from_millis(100));
            }
            panic!("Timed out verifying silent test stream");
        };
        let locate = |g: &[Value]| {
            g.iter()
                .find(|n| {
                    class(n, "Stream/Output/Audio")
                        && props(n)["application.name"] == application
                        && props(n)["media.name"] == title
                })
                .and_then(|n| n["id"].as_u64())
        };
        let g = wait(&|g| {
            locate(g).is_some_and(|id| {
                destinations(g, id)
                    == [sink_node_id(g, original.name(), &original.identity).unwrap()]
            })
        });
        let id = locate(&g).unwrap();
        eprintln!("Original test link found");
        let selected =
            selector(&g, g.iter().find(|n| n["id"].as_u64() == Some(id)).unwrap()).unwrap();
        let router = ManagedRouter::start(selected.clone(), &destination).unwrap();
        wait(&|g| {
            destinations(g, id)
                == [sink_node_id(g, destination.name(), &destination.identity).unwrap()]
        });
        // Allow the worker to observe and confirm the moved route.
        for _ in 0..20 {
            if router.status() == RoutingStatus::Routed {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(router.status(), RoutingStatus::Routed);
        eprintln!("Managed test link confirmed");
        // Voice-session reconnect: the old node vanishes, and a new exact
        // selector is routed, even if PipeWire recycles a numeric node ID.
        let initial_serial =
            serial(g.iter().find(|n| n["id"].as_u64() == Some(id)).unwrap()).unwrap();
        drop(stream);
        wait(&|g| locate(g).is_none());
        let stream = launch();
        let g = wait(&|g| {
            locate(g).is_some_and(|id| {
                destinations(g, id)
                    == [sink_node_id(g, destination.name(), &destination.identity).unwrap()]
            })
        });
        let id = locate(&g).unwrap();
        assert_ne!(
            serial(g.iter().find(|n| n["id"].as_u64() == Some(id)).unwrap()).unwrap(),
            initial_serial
        );
        for _ in 0..30 {
            if router.status() == RoutingStatus::Routed {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(router.status(), RoutingStatus::Routed);
        router.stop().unwrap();
        wait(&|g| {
            destinations(g, id) == [sink_node_id(g, original.name(), &original.identity).unwrap()]
        });
        // Two matching streams: refuse any route until explicit choice is unique.
        let duplicate = launch();
        wait(&|g| {
            choices(g)
                .iter()
                .any(|c| c.selector == selected && c.count == 2)
        });
        let router = ManagedRouter::start(selected.clone(), &destination).unwrap();
        for _ in 0..30 {
            if router.status() == RoutingStatus::Ambiguous {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(router.status(), RoutingStatus::Ambiguous);
        let g = graph().unwrap();
        assert!(
            g.iter()
                .filter(|n| selector(&g, n).as_ref() == Some(&selected))
                .all(|n| destinations(&g, n["id"].as_u64().unwrap())
                    == [sink_node_id(&g, original.name(), &original.identity).unwrap()])
        );
        drop(duplicate);
        wait(&|g| {
            destinations(g, id)
                == [sink_node_id(g, destination.name(), &destination.identity).unwrap()]
        });
        for _ in 0..30 {
            if router.status() == RoutingStatus::Routed {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(router.status(), RoutingStatus::Routed);
        // Manual move of our synthetic stream wins and is never undone.
        set_target(id, original.name(), "Spa:String").unwrap();
        wait(&|g| {
            destinations(g, id) == [sink_node_id(g, original.name(), &original.identity).unwrap()]
        });
        for _ in 0..30 {
            if router.status() == RoutingStatus::ManuallyChanged {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(router.status(), RoutingStatus::ManuallyChanged);
        router.stop().unwrap();
        wait(&|g| {
            destinations(g, id) == [sink_node_id(g, original.name(), &original.identity).unwrap()]
        });
        // An unrelated synthetic stream enters the target by its own explicit
        // routing. Do not mix it into the managed recording or move it away.
        let router = ManagedRouter::start(selected.clone(), &destination).unwrap();
        wait(&|g| {
            destinations(g, id)
                == [sink_node_id(g, destination.name(), destination.serial()).unwrap()]
        });
        for _ in 0..30 {
            if router.status() == RoutingStatus::Routed {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert_eq!(router.status(), RoutingStatus::Routed);
        let foreign_title = format!("Slofox foreign silent test {nonce}");
        let foreign_properties = format!(
            "{{ application.name = \"Slofox foreign test {nonce}\" media.name = \"{foreign_title}\" }}"
        );
        let foreign = TestChild(
            Command::new("pw-cat")
                .args([
                    "--playback",
                    "--raw",
                    "--target",
                    destination.name(),
                    "--properties",
                    &foreign_properties,
                    "--media-role",
                    "Test",
                    "--rate",
                    "48000",
                    "--channels",
                    "2",
                    "--format",
                    "s16",
                    "-",
                ])
                .stdin(std::fs::File::open("/dev/zero").unwrap())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let foreign_id = |g: &[Value]| {
            g.iter()
                .find(|n| {
                    class(n, "Stream/Output/Audio") && props(n)["media.name"] == foreign_title
                })
                .and_then(|n| n["id"].as_u64())
        };
        wait(&|g| {
            foreign_id(g).is_some_and(|id| {
                destinations(g, id)
                    == [sink_node_id(g, destination.name(), destination.serial()).unwrap()]
            })
        });
        wait(&|g| {
            destinations(g, id) == [sink_node_id(g, original.name(), original.serial()).unwrap()]
        });
        assert!(matches!(router.status(), RoutingStatus::Error(_)));
        router.stop().unwrap();
        let g = graph().unwrap();
        assert_eq!(
            destinations(&g, foreign_id(&g).unwrap()),
            [sink_node_id(&g, destination.name(), destination.serial()).unwrap()]
        );
        drop(foreign);
        drop(stream);
    }
    #[test]
    #[ignore = "requires local PipeWire; captures only an owned silent test sink monitor"]
    fn local_strict_capture_does_not_fall_back() {
        let nonce = std::process::id();
        let sink = ManagedSink::ensure_named(
            &format!("slofox_browser_capture_{nonce}"),
            "Slofox Capture Test",
        )
        .unwrap();
        let label = format!("strict dummy {nonce}");
        let capture =
            crate::audio::Capture::start_managed(sink.serial(), true, &label, false, 1.0).unwrap();
        let application = format!("Slofox {label}");
        let input_nodes = |g: &[Value]| -> Vec<u64> {
            g.iter()
                .filter(|n| {
                    class(n, "Stream/Input/Audio") && props(n)["application.name"] == application
                })
                .filter_map(|n| n["id"].as_u64())
                .collect()
        };
        let incoming = |g: &[Value], id: u64| -> Vec<u64> {
            g.iter()
                .filter(|n| {
                    n["type"] == "PipeWire:Interface:Link"
                        && n["info"]["input-node-id"].as_u64() == Some(id)
                })
                .filter_map(|n| n["info"]["output-node-id"].as_u64())
                .collect()
        };
        let mut linked = false;
        for _ in 0..50 {
            let g = graph().unwrap();
            let target = sink_node_id(&g, sink.name(), sink.serial()).unwrap();
            let nodes = input_nodes(&g);
            if let Some(id) = nodes.first() {
                let sources = incoming(&g, *id);
                if !sources.is_empty() {
                    assert!(sources.iter().all(|s| *s == target));
                    linked = true;
                    break;
                }
            }
            thread::sleep(Duration::from_millis(100));
        }
        assert!(
            linked,
            "Strict capture did not connect to test sink monitor"
        );
        drop(sink);
        thread::sleep(Duration::from_secs(2));
        let g = graph().unwrap();
        assert!(
            input_nodes(&g)
                .iter()
                .all(|id| incoming(&g, *id).is_empty()),
            "Capture reconnected to unrelated source after selected sink vanished"
        );
        drop(capture);
    }
}
