use rayon::prelude::{IntoParallelRefIterator, ParallelIterator};
use std::collections::{BTreeSet, HashMap};
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(20);
const REDISCOVER_COOLDOWN: Duration = Duration::from_secs(5);
const SSDP_ADDR: &str = "239.255.255.250:1900";
const SSDP_QUERY: &[u8] = b"M-SEARCH * HTTP/1.1\r\n\
HOST: 239.255.255.250:1900\r\n\
MAN: \"ssdp:discover\"\r\n\
MX: 1\r\n\
ST: urn:schemas-upnp-org:device:ZonePlayer:1\r\n\r\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coordinator {
    pub name: String,
    pub origin: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topology {
    pub coordinators: Vec<Coordinator>,
    pub players: Vec<Coordinator>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PlayerDsp {
    name: String,
    loudness: bool,
    trueplay: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    pub o0: u8,
    pub s0: u8,
}

// single-flight conflating mailbox: HTTP handlers return <0.2ms, worker always applies only latest target
#[derive(Default)]
struct Mailbox {
    anchor: Option<u8>,
    vol: Option<u8>,
    delta: i32,
    mute: Option<bool>,
}

struct WorkerState {
    agent: ureq::Agent,
    seed: Option<String>,
    coords: Vec<Coordinator>,
    coords_updated: Option<Instant>,
    last_rediscover: Option<Instant>,
    anchors: HashMap<String, Anchor>,
    last_sent: HashMap<String, u8>,
}

struct Bridge {
    mbox: Mutex<Mailbox>,
    wake: Condvar,
    status_cache: Mutex<Vec<Coordinator>>,
    seed: Option<String>,
    status_agent: ureq::Agent,
}

impl Bridge {
    fn new(seed: Option<String>) -> Arc<Self> {
        let status_agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(2)))
            .build()
            .new_agent();
        let bridge = Arc::new(Self {
            mbox: Mutex::new(Mailbox::default()),
            wake: Condvar::new(),
            status_cache: Mutex::new(Vec::new()),
            seed: seed.clone(),
            status_agent,
        });
        let worker_bridge = Arc::clone(&bridge);
        thread::spawn(move || run_worker(&worker_bridge, seed));
        bridge
    }

    fn enqueue_anchor(&self, od_vol: u8) {
        let mut m = self.mbox.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        m.anchor = Some(od_vol.min(100));
        m.vol = None;
        m.delta = 0;
        self.wake.notify_one();
    }

    fn enqueue_vol(&self, od_vol: u8) {
        let mut m = self.mbox.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        m.vol = Some(od_vol.min(100));
        m.delta = 0;
        self.wake.notify_one();
    }

    fn enqueue_delta(&self, delta: i32) {
        if delta == 0 {
            return;
        }
        let mut m = self.mbox.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        m.delta = (m.delta + delta).clamp(-100, 100);
        self.wake.notify_one();
    }

    fn enqueue_mute(&self, muted: bool) {
        let mut m = self.mbox.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        m.mute = Some(muted);
        self.wake.notify_one();
    }

    fn set_status_cache(&self, coords: &[Coordinator]) {
        let mut g = self
            .status_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        g.clear();
        g.extend_from_slice(coords);
    }

    fn cached_hints(&self) -> Vec<String> {
        self.status_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .map(|c| c.origin.clone())
            .collect()
    }

    fn refresh_status(&self) -> Result<Vec<Coordinator>, String> {
        let hints = self.cached_hints();
        let topo = discover_topology(&self.status_agent, self.seed.as_deref(), &hints)?;
        self.set_status_cache(&topo.coordinators);
        Ok(topo.coordinators)
    }

    fn read_dsp(&self) -> Result<Vec<PlayerDsp>, String> {
        let hints = self.cached_hints();
        let topo = discover_topology(&self.status_agent, self.seed.as_deref(), &hints)?;
        self.set_status_cache(&topo.coordinators);
        Ok(query_players_dsp(&self.status_agent, &topo.players))
    }

    fn set_loudness(&self, on: bool) -> Result<Vec<PlayerDsp>, String> {
        let hints = self.cached_hints();
        let topo = discover_topology(&self.status_agent, self.seed.as_deref(), &hints)?;
        self.set_status_cache(&topo.coordinators);
        topo.players.par_iter().for_each(|p| {
            let _ = set_loudness(&self.status_agent, &p.origin, on);
        });
        Ok(query_players_dsp(&self.status_agent, &topo.players))
    }

    fn set_trueplay(&self, on: bool) -> Result<Vec<PlayerDsp>, String> {
        let hints = self.cached_hints();
        let topo = discover_topology(&self.status_agent, self.seed.as_deref(), &hints)?;
        self.set_status_cache(&topo.coordinators);
        topo.players.par_iter().for_each(|p| {
            let _ = set_trueplay(&self.status_agent, &p.origin, on);
        });
        Ok(query_players_dsp(&self.status_agent, &topo.players))
    }

    fn cached_count(&self) -> usize {
        self.status_cache
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }
}

fn run_worker(bridge: &Bridge, seed: Option<String>) {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(2)))
        .build()
        .new_agent();
    let mut ws = WorkerState {
        agent,
        seed,
        coords: Vec::new(),
        coords_updated: None,
        last_rediscover: None,
        anchors: HashMap::new(),
        last_sent: HashMap::new(),
    };

    if let Ok(coords) = ws.ensure_coords(true) {
        bridge.set_status_cache(&coords);
    }

    loop {
        let work = {
            let mut m = bridge
                .mbox
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            while m.anchor.is_none()
                && m.vol.is_none()
                && m.delta == 0
                && m.mute.is_none()
            {
                m = bridge
                    .wake
                    .wait(m)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
            std::mem::take(&mut *m)
        };

        if let Some(o0) = work.anchor
            && let Ok(coords) = ws.ensure_coords(true)
        {
            bridge.set_status_cache(&coords);
            ws.capture_anchors(&coords, o0);
        }

        if let Some(muted) = work.mute {
            ws.apply_mute(muted, bridge);
        }

        if let Some(v) = work.vol {
            ws.apply_abs_vol(v, bridge);
        } else if work.delta != 0 {
            ws.apply_delta_vol(work.delta, bridge);
        }
    }
}

impl WorkerState {
    fn ensure_coords(&mut self, force: bool) -> Result<Vec<Coordinator>, String> {
        if !force
            && !self.coords.is_empty()
            && self.coords_updated.is_some_and(|t| t.elapsed() < CACHE_TTL)
        {
            return Ok(self.coords.clone());
        }
        if force
            && !self.coords.is_empty()
            && self
                .last_rediscover
                .is_some_and(|t| t.elapsed() < REDISCOVER_COOLDOWN)
        {
            return Ok(self.coords.clone());
        }
        self.last_rediscover = Some(Instant::now());
        let hints: Vec<String> = self.coords.iter().map(|c| c.origin.clone()).collect();
        let fresh = discover_coordinators(&self.agent, self.seed.as_deref(), &hints)?;
        self.coords.clone_from(&fresh);
        self.coords_updated = Some(Instant::now());
        Ok(fresh)
    }

    fn capture_anchors(&mut self, coords: &[Coordinator], o0: u8) {
        let fetched: Vec<(String, Option<u8>)> = coords
            .par_iter()
            .map(|c| {
                let s0 = get_group_volume(&self.agent, &c.origin).ok();
                // snapshot while non-zero so Sonos retains internal room ratios across 0 -> up
                if s0.is_some_and(|v| v > 0) {
                    let _ = snapshot_group_volume(&self.agent, &c.origin);
                }
                (c.origin.clone(), s0)
            })
            .collect();

        self.anchors.clear();
        self.last_sent.clear();
        for (origin, s0) in fetched {
            let s0 = s0.unwrap_or(o0);
            // if Sonos starts silent (0), lock 1:1 from 0 so turning up immediately raises Sonos
            let anchor = if s0 == 0 {
                Anchor { o0: 0, s0: 0 }
            } else {
                Anchor { o0, s0 }
            };
            self.anchors.insert(origin.clone(), anchor);
            self.last_sent.insert(origin, s0);
        }
    }

    fn apply_abs_vol(&mut self, v: u8, bridge: &Bridge) {
        let Ok(coords) = self.ensure_coords(false) else {
            return;
        };
        // self-heal anchors if bridge restarted while browser sync stayed enabled
        if coords.iter().any(|c| !self.anchors.contains_key(&c.origin)) {
            self.capture_anchors(&coords, v);
        }

        let plan: Vec<(String, u8)> = coords
            .iter()
            .filter_map(|c| {
                let anchor = self
                    .anchors
                    .get(&c.origin)
                    .copied()
                    .unwrap_or(Anchor { o0: 0, s0: 0 });
                let target = map_anchored_volume(anchor.o0, anchor.s0, v);
                let prev = self.last_sent.get(&c.origin).copied();
                (prev != Some(target)).then(|| (c.origin.clone(), target))
            })
            .collect();

        if plan.is_empty() {
            return;
        }

        let results: Vec<(String, u8, bool)> = plan
            .par_iter()
            .map(|(origin, target)| {
                let ok = set_group_volume(&self.agent, origin, *target).is_ok();
                (origin.clone(), *target, ok)
            })
            .collect();

        let mut any_err = false;
        for (origin, target, ok) in results {
            if ok {
                self.last_sent.insert(origin, target);
            } else {
                any_err = true;
            }
        }
        if any_err
            && let Ok(fresh) = self.ensure_coords(true)
        {
            bridge.set_status_cache(&fresh);
            if fresh.iter().any(|c| !self.anchors.contains_key(&c.origin)) {
                self.capture_anchors(&fresh, v);
            }
            for c in &fresh {
                let anchor = self
                    .anchors
                    .get(&c.origin)
                    .copied()
                    .unwrap_or(Anchor { o0: 0, s0: 0 });
                let target = map_anchored_volume(anchor.o0, anchor.s0, v);
                if set_group_volume(&self.agent, &c.origin, target).is_ok() {
                    self.last_sent.insert(c.origin.clone(), target);
                }
            }
        }
    }

    fn apply_delta_vol(&mut self, delta: i32, bridge: &Bridge) {
        let Ok(coords) = self.ensure_coords(false) else {
            return;
        };
        let results: Vec<(String, u8, bool)> = coords
            .par_iter()
            .map(|c| {
                let cur = self
                    .last_sent
                    .get(&c.origin)
                    .copied()
                    .or_else(|| get_group_volume(&self.agent, &c.origin).ok())
                    .unwrap_or(0);
                let target = (i32::from(cur) + delta).clamp(0, 100) as u8;
                let ok = set_group_volume(&self.agent, &c.origin, target).is_ok();
                (c.origin.clone(), target, ok)
            })
            .collect();

        let mut any_err = false;
        for (origin, target, ok) in results {
            if ok {
                self.last_sent.insert(origin, target);
            } else {
                any_err = true;
            }
        }
        if any_err
            && let Ok(fresh) = self.ensure_coords(true)
        {
            bridge.set_status_cache(&fresh);
            for c in &fresh {
                let cur = self
                    .last_sent
                    .get(&c.origin)
                    .copied()
                    .or_else(|| get_group_volume(&self.agent, &c.origin).ok())
                    .unwrap_or(0);
                let target = (i32::from(cur) + delta).clamp(0, 100) as u8;
                if set_group_volume(&self.agent, &c.origin, target).is_ok() {
                    self.last_sent.insert(c.origin.clone(), target);
                }
            }
        }
    }

    fn apply_mute(&mut self, muted: bool, bridge: &Bridge) {
        let Ok(coords) = self.ensure_coords(false) else {
            return;
        };
        let ok = coords
            .par_iter()
            .try_for_each(|c| set_group_mute(&self.agent, &c.origin, muted))
            .is_ok();
        if !ok
            && let Ok(fresh) = self.ensure_coords(true)
        {
            bridge.set_status_cache(&fresh);
            let _ = fresh
                .par_iter()
                .try_for_each(|c| set_group_mute(&self.agent, &c.origin, muted));
        }
    }
}

/// piecewise-linear anchored volume mapping:
/// - v=0 -> 0, v=100 -> 100, v=o0 -> s0 (zero jump on sync toggle)
/// - monotonic, reversible across 0 -> up, never drifts
pub fn map_anchored_volume(o0: u8, s0: u8, v: u8) -> u8 {
    let (o0, s0, v) = (
        u32::from(o0.min(100)),
        u32::from(s0.min(100)),
        u32::from(v.min(100)),
    );
    if v == 0 {
        return 0;
    }
    if v >= 100 {
        return 100;
    }
    if v == o0 {
        return s0 as u8;
    }
    if v < o0 {
        ((s0 * v + o0 / 2) / o0).min(100) as u8
    } else {
        let span_o = 100 - o0;
        let span_s = 100 - s0;
        (s0 + (span_s * (v - o0) + span_o / 2) / span_o).min(100) as u8
    }
}

pub fn serve_bridge(bind: &str, seed: Option<String>) -> io::Result<()> {
    let bridge = Bridge::new(seed);
    match bridge.refresh_status() {
        Ok(coords) => {
            let names: Vec<&str> = coords.iter().map(|c| c.name.as_str()).collect();
            eprintln!(
                "[orthoplay] sonos bridge at http://{bind} ({} group(s): {})",
                coords.len(),
                names.join(", ")
            );
        }
        Err(e) => eprintln!("[orthoplay] sonos bridge at http://{bind} (initial scan: {e})"),
    }

    let listener = TcpListener::bind(bind)?;
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        let bridge = Arc::clone(&bridge);
        thread::spawn(move || {
            let _ = handle(stream, &bridge);
        });
    }
    Ok(())
}

fn handle(mut stream: TcpStream, bridge: &Bridge) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    let Some((method, path, body)) = read_http(&mut stream)? else {
        return Ok(());
    };

    if method == "OPTIONS" {
        return write_resp(&mut stream, "204 No Content", "text/plain", b"");
    }

    let clean = path.split('?').next().unwrap_or("/");
    match (method.as_str(), clean) {
        ("GET", "/sonos/status") => match bridge.refresh_status() {
            Ok(coords) => {
                let items: Vec<String> = coords
                    .iter()
                    .map(|c| {
                        format!(
                            r#"{{"name":"{}","origin":"{}"}}"#,
                            json_escape(&c.name),
                            json_escape(&c.origin)
                        )
                    })
                    .collect();
                let out = format!(r#"{{"ok":true,"coordinators":[{}]}}"#, items.join(","));
                write_resp(&mut stream, "200 OK", "application/json", out.as_bytes())
            }
            Err(e) => {
                let out = format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&e));
                write_resp(
                    &mut stream,
                    "502 Bad Gateway",
                    "application/json",
                    out.as_bytes(),
                )
            }
        },
        ("POST", "/sonos/sync") => match parse_vol(&body) {
            Some(v) => {
                bridge.enqueue_anchor(v);
                let out = format!(r#"{{"ok":true,"anchor":{v},"groups":{}}}"#, bridge.cached_count());
                write_resp(&mut stream, "200 OK", "application/json", out.as_bytes())
            }
            None => write_resp(
                &mut stream,
                "400 Bad Request",
                "application/json",
                br#"{"ok":false,"error":"bad anchor"}"#,
            ),
        },
        ("POST", "/sonos/volume") => match parse_vol_cmd(&body) {
            Some(VolCmd::Absolute(v)) => {
                bridge.enqueue_vol(v);
                let out = format!(r#"{{"ok":true,"volume":{v},"groups":{}}}"#, bridge.cached_count());
                write_resp(&mut stream, "200 OK", "application/json", out.as_bytes())
            }
            Some(VolCmd::Delta(d)) => {
                bridge.enqueue_delta(d);
                let out = format!(r#"{{"ok":true,"delta":{d},"groups":{}}}"#, bridge.cached_count());
                write_resp(&mut stream, "200 OK", "application/json", out.as_bytes())
            }
            None => write_resp(
                &mut stream,
                "400 Bad Request",
                "application/json",
                br#"{"ok":false,"error":"bad volume"}"#,
            ),
        },
        ("POST", "/sonos/mute") => match parse_mute(&body) {
            Some(muted) => {
                bridge.enqueue_mute(muted);
                let out = format!(r#"{{"ok":true,"muted":{muted},"groups":{}}}"#, bridge.cached_count());
                write_resp(&mut stream, "200 OK", "application/json", out.as_bytes())
            }
            None => write_resp(
                &mut stream,
                "400 Bad Request",
                "application/json",
                br#"{"ok":false,"error":"bad mute"}"#,
            ),
        },
        ("GET", "/sonos/dsp") => write_dsp_resp(&mut stream, bridge.read_dsp()),
        ("POST", "/sonos/loudness") => match parse_bool(&body) {
            Some(on) => write_dsp_resp(&mut stream, bridge.set_loudness(on)),
            None => write_resp(
                &mut stream,
                "400 Bad Request",
                "application/json",
                br#"{"ok":false,"error":"bad loudness"}"#,
            ),
        },
        ("POST", "/sonos/trueplay") => match parse_bool(&body) {
            Some(on) => write_dsp_resp(&mut stream, bridge.set_trueplay(on)),
            None => write_resp(
                &mut stream,
                "400 Bad Request",
                "application/json",
                br#"{"ok":false,"error":"bad trueplay"}"#,
            ),
        },
        _ => write_resp(
            &mut stream,
            "404 Not Found",
            "application/json",
            br#"{"ok":false,"error":"not found"}"#,
        ),
    }
}

fn read_http(stream: &mut TcpStream) -> io::Result<Option<(String, String, String)>> {
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0_u8; 2048];
    let header_end = loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(pos) = find_crlf2(&buf) {
            break pos;
        }
        if buf.len() > 16384 {
            return Ok(None);
        }
    };

    let head = String::from_utf8_lossy(&buf[..header_end]).into_owned();
    let mut lines = head.lines();
    let mut first = lines.next().unwrap_or_default().split_whitespace();
    let method = first.next().unwrap_or("GET").to_owned();
    let path = first.next().unwrap_or("/").to_owned();

    let content_len = lines
        .find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.eq_ignore_ascii_case("content-length")
                .then(|| v.trim().parse::<usize>().ok())
                .flatten()
        })
        .unwrap_or(0)
        .min(4096);

    let body_start = header_end + 4;
    while buf.len() < body_start + content_len {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
    }
    let body_end = (body_start + content_len).min(buf.len());
    let body = String::from_utf8_lossy(&buf[body_start..body_end]).into_owned();
    Ok(Some((method, path, body)))
}

fn find_crlf2(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn write_resp(
    stream: &mut TcpStream,
    status: &str,
    content_type: &str,
    body: &[u8],
) -> io::Result<()> {
    let hdr = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: {content_type}\r\n\
         Content-Length: {}\r\n\
         Access-Control-Allow-Origin: *\r\n\
         Access-Control-Allow-Methods: GET, POST, OPTIONS\r\n\
         Access-Control-Allow-Headers: Content-Type\r\n\
         Access-Control-Allow-Private-Network: true\r\n\
         Access-Control-Max-Age: 86400\r\n\
         Cache-Control: no-store\r\n\
         Connection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(hdr.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()
}

fn write_dsp_resp(stream: &mut TcpStream, res: Result<Vec<PlayerDsp>, String>) -> io::Result<()> {
    match res {
        Ok(players) => {
            let total = players.len();
            let loud_on = players.iter().filter(|p| p.loudness).count();
            let tp_on = players.iter().filter(|p| p.trueplay).count();
            let items: Vec<String> = players
                .iter()
                .map(|p| {
                    format!(
                        r#"{{"name":"{}","loudness":{},"trueplay":{}}}"#,
                        json_escape(&p.name),
                        p.loudness,
                        p.trueplay
                    )
                })
                .collect();
            let out = format!(
                r#"{{"ok":true,"loudness":{{"on":{loud_on},"total":{total}}},"trueplay":{{"on":{tp_on},"total":{total}}},"players":[{}]}}"#,
                items.join(",")
            );
            write_resp(stream, "200 OK", "application/json", out.as_bytes())
        }
        Err(e) => {
            let out = format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(&e));
            write_resp(stream, "502 Bad Gateway", "application/json", out.as_bytes())
        }
    }
}

fn discover_coordinators(
    agent: &ureq::Agent,
    seed: Option<&str>,
    hints: &[String],
) -> Result<Vec<Coordinator>, String> {
    discover_topology(agent, seed, hints).map(|t| t.coordinators)
}

fn discover_topology(
    agent: &ureq::Agent,
    seed: Option<&str>,
    hints: &[String],
) -> Result<Topology, String> {
    if let Some(s) = seed {
        return query_topology_origins(agent, &[normalize_origin(s)]);
    }
    // every Sonos player serves the full household topology (~8ms), avoiding 1.2s SSDP when known
    if !hints.is_empty()
        && let Ok(topo) = query_topology_origins(agent, hints)
    {
        return Ok(topo);
    }
    let origins = ssdp_discover_origins()?;
    query_topology_origins(agent, &origins)
}

fn query_topology_origins(agent: &ureq::Agent, origins: &[String]) -> Result<Topology, String> {
    for origin in origins {
        if let Ok(xml) = soap_post(
            agent,
            &format!("{origin}/ZoneGroupTopology/Control"),
            "urn:schemas-upnp-org:service:ZoneGroupTopology:1#GetZoneGroupState",
            r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:GetZoneGroupState xmlns:u="urn:schemas-upnp-org:service:ZoneGroupTopology:1"></u:GetZoneGroupState></s:Body></s:Envelope>"#,
        ) {
            let topo = parse_topology(&xml);
            if !topo.coordinators.is_empty() {
                return Ok(topo);
            }
        }
    }
    Err("no sonos coordinators found on LAN".to_owned())
}

fn query_players_dsp(agent: &ureq::Agent, players: &[Coordinator]) -> Vec<PlayerDsp> {
    players
        .par_iter()
        .map(|p| {
            let loudness = get_loudness(agent, &p.origin).unwrap_or(false);
            let trueplay = get_trueplay(agent, &p.origin).unwrap_or(false);
            PlayerDsp {
                name: p.name.clone(),
                loudness,
                trueplay,
            }
        })
        .collect()
}

fn get_loudness(agent: &ureq::Agent, origin: &str) -> Result<bool, String> {
    let resp = soap_post(
        agent,
        &format!("{origin}/MediaRenderer/RenderingControl/Control"),
        "urn:schemas-upnp-org:service:RenderingControl:1#GetLoudness",
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:GetLoudness xmlns:u="urn:schemas-upnp-org:service:RenderingControl:1"><InstanceID>0</InstanceID><Channel>Master</Channel></u:GetLoudness></s:Body></s:Envelope>"#,
    )?;
    parse_xml_tag_u8(&resp, "CurrentLoudness")
        .map(|v| v != 0)
        .ok_or_else(|| format!("missing CurrentLoudness from {origin}"))
}

fn set_loudness(agent: &ureq::Agent, origin: &str, on: bool) -> Result<(), String> {
    let flag = i32::from(on);
    let body = format!(
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:SetLoudness xmlns:u="urn:schemas-upnp-org:service:RenderingControl:1"><InstanceID>0</InstanceID><Channel>Master</Channel><DesiredLoudness>{flag}</DesiredLoudness></u:SetLoudness></s:Body></s:Envelope>"#
    );
    soap_post(
        agent,
        &format!("{origin}/MediaRenderer/RenderingControl/Control"),
        "urn:schemas-upnp-org:service:RenderingControl:1#SetLoudness",
        &body,
    )
    .map(|_| ())
}

fn get_trueplay(agent: &ureq::Agent, origin: &str) -> Result<bool, String> {
    let resp = soap_post(
        agent,
        &format!("{origin}/MediaRenderer/RenderingControl/Control"),
        "urn:schemas-upnp-org:service:RenderingControl:1#GetRoomCalibrationStatus",
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:GetRoomCalibrationStatus xmlns:u="urn:schemas-upnp-org:service:RenderingControl:1"><InstanceID>0</InstanceID></u:GetRoomCalibrationStatus></s:Body></s:Envelope>"#,
    )?;
    parse_xml_tag_u8(&resp, "RoomCalibrationEnabled")
        .map(|v| v != 0)
        .ok_or_else(|| format!("missing RoomCalibrationEnabled from {origin}"))
}

fn set_trueplay(agent: &ureq::Agent, origin: &str, on: bool) -> Result<(), String> {
    let flag = i32::from(on);
    let body = format!(
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:SetRoomCalibrationStatus xmlns:u="urn:schemas-upnp-org:service:RenderingControl:1"><InstanceID>0</InstanceID><RoomCalibrationEnabled>{flag}</RoomCalibrationEnabled></u:SetRoomCalibrationStatus></s:Body></s:Envelope>"#
    );
    soap_post(
        agent,
        &format!("{origin}/MediaRenderer/RenderingControl/Control"),
        "urn:schemas-upnp-org:service:RenderingControl:1#SetRoomCalibrationStatus",
        &body,
    )
    .map(|_| ())
}

fn ssdp_discover_origins() -> Result<Vec<String>, String> {
    let sock = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("udp bind: {e}"))?;
    sock.set_read_timeout(Some(Duration::from_millis(1200)))
        .map_err(|e| format!("udp timeout: {e}"))?;
    sock.send_to(SSDP_QUERY, SSDP_ADDR)
        .map_err(|e| format!("ssdp send: {e}"))?;

    let mut origins = BTreeSet::new();
    let mut buf = [0_u8; 4096];
    let mut deadline = Instant::now() + Duration::from_millis(1200);
    while let Some(rem) = deadline.checked_duration_since(Instant::now()) {
        let _ = sock.set_read_timeout(Some(rem.max(Duration::from_millis(1))));
        match sock.recv_from(&mut buf) {
            Ok((n, _)) => {
                let text = String::from_utf8_lossy(&buf[..n]);
                let before = origins.len();
                for line in text.lines() {
                    if let Some((k, v)) = line.split_once(':')
                        && k.eq_ignore_ascii_case("location")
                        && let Some(orig) = origin_from_location(v.trim())
                    {
                        origins.insert(orig);
                    }
                }
                // one Sonos player knows the whole household topology; cap tail wait after first hit
                if before == 0 && !origins.is_empty() {
                    deadline = deadline.min(Instant::now() + Duration::from_millis(150));
                }
            }
            Err(_) => break,
        }
    }
    if origins.is_empty() {
        return Err("no sonos speakers answered SSDP".to_owned());
    }
    Ok(origins.into_iter().collect())
}

fn get_group_volume(agent: &ureq::Agent, origin: &str) -> Result<u8, String> {
    let resp = soap_post(
        agent,
        &format!("{origin}/MediaRenderer/GroupRenderingControl/Control"),
        "urn:schemas-upnp-org:service:GroupRenderingControl:1#GetGroupVolume",
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:GetGroupVolume xmlns:u="urn:schemas-upnp-org:service:GroupRenderingControl:1"><InstanceID>0</InstanceID></u:GetGroupVolume></s:Body></s:Envelope>"#,
    )?;
    parse_xml_tag_u8(&resp, "CurrentVolume").ok_or_else(|| format!("missing CurrentVolume from {origin}"))
}

fn snapshot_group_volume(agent: &ureq::Agent, origin: &str) -> Result<(), String> {
    soap_post(
        agent,
        &format!("{origin}/MediaRenderer/GroupRenderingControl/Control"),
        "urn:schemas-upnp-org:service:GroupRenderingControl:1#SnapshotGroupVolume",
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:SnapshotGroupVolume xmlns:u="urn:schemas-upnp-org:service:GroupRenderingControl:1"><InstanceID>0</InstanceID></u:SnapshotGroupVolume></s:Body></s:Envelope>"#,
    )
    .map(|_| ())
}

fn set_group_volume(agent: &ureq::Agent, origin: &str, vol: u8) -> Result<(), String> {
    let v = vol.min(100);
    let body = format!(
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:SetGroupVolume xmlns:u="urn:schemas-upnp-org:service:GroupRenderingControl:1"><InstanceID>0</InstanceID><DesiredVolume>{v}</DesiredVolume></u:SetGroupVolume></s:Body></s:Envelope>"#
    );
    soap_post(
        agent,
        &format!("{origin}/MediaRenderer/GroupRenderingControl/Control"),
        "urn:schemas-upnp-org:service:GroupRenderingControl:1#SetGroupVolume",
        &body,
    )
    .map(|_| ())
}

fn set_group_mute(agent: &ureq::Agent, origin: &str, muted: bool) -> Result<(), String> {
    let flag = i32::from(muted);
    let body = format!(
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:SetGroupMute xmlns:u="urn:schemas-upnp-org:service:GroupRenderingControl:1"><InstanceID>0</InstanceID><DesiredMute>{flag}</DesiredMute></u:SetGroupMute></s:Body></s:Envelope>"#
    );
    soap_post(
        agent,
        &format!("{origin}/MediaRenderer/GroupRenderingControl/Control"),
        "urn:schemas-upnp-org:service:GroupRenderingControl:1#SetGroupMute",
        &body,
    )
    .map(|_| ())
}

fn soap_post(agent: &ureq::Agent, url: &str, action: &str, xml: &str) -> Result<String, String> {
    let soap_hdr = format!(r#""{action}""#);
    agent
        .post(url)
        .header("Content-Type", "text/xml; charset=\"utf-8\"")
        .header("SOAPACTION", &soap_hdr)
        // Sonos UPnP closes idle sockets aggressively; fresh TCP (~0.3ms on LAN) avoids stale-EOF on POST
        .header("Connection", "close")
        .send(xml)
        .map_err(|e| format!("POST {url}: {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("read {url}: {e}"))
}

fn parse_xml_tag_u8(xml: &str, tag: &str) -> Option<u8> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&close)?;
    xml[s..s + e].trim().parse::<u8>().ok().map(|v| v.min(100))
}

pub fn parse_coordinators(raw_xml: &str) -> Vec<Coordinator> {
    parse_topology(raw_xml).coordinators
}

pub fn parse_topology(raw_xml: &str) -> Topology {
    let xml = unescape_xml(raw_xml);
    let mut coord_uuids = Vec::new();
    let mut scan = xml.as_str();
    while let Some(i) = scan.find("<ZoneGroup ") {
        let rest = &scan[i..];
        let Some(end) = rest.find('>') else {
            break;
        };
        let tag = &rest[..end];
        if let Some(uuid) = xml_attr(tag, "Coordinator")
            && !coord_uuids.iter().any(|u| u == uuid)
        {
            coord_uuids.push(uuid.to_owned());
        }
        scan = &rest[end + 1..];
    }

    let mut members: HashMap<String, Coordinator> = HashMap::new();
    let mut mscan = xml.as_str();
    while let Some(i) = mscan.find("<ZoneGroupMember ") {
        let rest = &mscan[i..];
        let Some(end) = rest.find('>') else {
            break;
        };
        let tag = &rest[..end];
        let invisible = xml_attr(tag, "Invisible") == Some("1");
        if !invisible
            && let Some(uuid) = xml_attr(tag, "UUID")
            && let Some(loc) = xml_attr(tag, "Location")
            && let Some(origin) = origin_from_location(loc)
        {
            let name = xml_attr(tag, "ZoneName").unwrap_or("Sonos").to_owned();
            members.insert(uuid.to_owned(), Coordinator { name, origin });
        }
        mscan = &rest[end + 1..];
    }

    let mut players: Vec<Coordinator> = members.values().cloned().collect();
    players.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.origin.cmp(&b.origin)));

    let coordinators = coord_uuids
        .into_iter()
        .filter_map(|u| members.remove(&u))
        .collect();

    Topology {
        coordinators,
        players,
    }
}

fn unescape_xml(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn xml_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let pat = format!(r#"{name}=""#);
    let idx = tag.find(&pat)?;
    let val = &tag[idx + pat.len()..];
    let end = val.find('"')?;
    Some(&val[..end])
}

fn origin_from_location(loc: &str) -> Option<String> {
    let rest = loc.strip_prefix("http://")?;
    let host_port = rest.split('/').next()?;
    (!host_port.is_empty()).then(|| format!("http://{host_port}"))
}

fn normalize_origin(seed: &str) -> String {
    let trimmed = seed.trim().trim_end_matches('/');
    let host = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("https://"))
        .unwrap_or(trimmed);
    if host.contains(':') {
        format!("http://{host}")
    } else {
        format!("http://{host}:1400")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VolCmd {
    Absolute(u8),
    Delta(i32),
}

pub fn parse_vol(body: &str) -> Option<u8> {
    let s = body.trim();
    if let Ok(v) = s.parse::<i32>() {
        return (0..=100).contains(&v).then_some(v as u8);
    }
    let idx = s.find("volume").or_else(|| s.find("anchor"))?;
    let tail = s[idx..].split_once(':')?.1.trim();
    let end = tail
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(tail.len());
    tail[..end].parse::<u8>().ok().map(|v| v.min(100))
}

/// bare unsigned integer "0".."100" or "v:35" -> Absolute; signed "+2"/"-3" or {"delta":N} -> Delta
pub fn parse_vol_cmd(body: &str) -> Option<VolCmd> {
    let s = body.trim();
    if let Some(rest) = s.strip_prefix("v:") {
        return rest.trim().parse::<u8>().ok().map(|v| VolCmd::Absolute(v.min(100)));
    }
    if s.starts_with('+') || s.starts_with('-') {
        return s.parse::<i32>().ok().map(VolCmd::Delta);
    }
    if let Ok(v) = s.parse::<u8>() {
        return Some(VolCmd::Absolute(v.min(100)));
    }
    if let Some(idx) = s.find("delta") {
        let tail = s[idx + 5..].trim_start_matches(['"', ':', ' ']);
        let end = tail
            .find(|c: char| !c.is_ascii_digit() && c != '-' && c != '+')
            .unwrap_or(tail.len());
        return tail[..end].parse::<i32>().ok().map(VolCmd::Delta);
    }
    parse_vol(s).map(VolCmd::Absolute)
}

pub fn parse_mute(body: &str) -> Option<bool> {
    parse_bool(body)
}

pub fn parse_bool(body: &str) -> Option<bool> {
    let s = body.trim().to_ascii_lowercase();
    match s.as_str() {
        "1" | "true" | "on" => Some(true),
        "0" | "false" | "off" => Some(false),
        _ if s.contains("true") => Some(true),
        _ if s.contains("false") => Some(false),
        _ => None,
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str(r#"\""#),
            '\\' => out.push_str(r"\\"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            _ => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchored_volume_mapping_invariants_exhaustive() {
        for o0 in 0..=100_u8 {
            for s0 in 0..=100_u8 {
                assert_eq!(map_anchored_volume(o0, s0, 0), 0);
                assert_eq!(map_anchored_volume(o0, s0, 100), 100);
                if o0 > 0 && o0 < 100 {
                    assert_eq!(map_anchored_volume(o0, s0, o0), s0);
                }
                let mut prev = 0;
                for v in 0..=100_u8 {
                    let cur = map_anchored_volume(o0, s0, v);
                    assert!(cur >= prev, "non-monotonic at o0={o0}, s0={s0}, v={v}: {cur} < {prev}");
                    assert!(cur <= 100);
                    prev = cur;
                }
            }
        }
        // exact zero convergence + reversible return to balanced room levels
        assert_eq!(map_anchored_volume(20, 40, 20), 40);
        assert_eq!(map_anchored_volume(20, 40, 10), 20);
        assert_eq!(map_anchored_volume(20, 40, 0), 0);
        assert_eq!(map_anchored_volume(20, 40, 20), 40);
        // starting from 0 -> 1:1
        assert_eq!(map_anchored_volume(0, 0, 24), 24);
    }

    #[test]
    fn parses_grouped_ungrouped_and_skips_invisible_satellites() {
        let grouped = r#"&lt;ZoneGroups&gt;&lt;ZoneGroup Coordinator="RINCON_A" ID="RINCON_A:1"&gt;
            &lt;ZoneGroupMember UUID="RINCON_A" Location="http://192.0.2.1:1400/xml/device_description.xml" ZoneName="Entryway"/&gt;
            &lt;ZoneGroupMember UUID="RINCON_B" Location="http://192.0.2.2:1400/xml/device_description.xml" ZoneName="Surround"/&gt;
            &lt;ZoneGroupMember UUID="RINCON_C" Location="http://192.0.2.3:1400/xml/device_description.xml" ZoneName="Play"/&gt;
            &lt;/ZoneGroup&gt;&lt;/ZoneGroups&gt;"#;
        let grouped_topo = parse_topology(grouped);
        assert_eq!(
            grouped_topo.coordinators,
            vec![Coordinator {
                name: "Entryway".to_owned(),
                origin: "http://192.0.2.1:1400".to_owned()
            }]
        );
        // per-player DSP targets all 3 visible rooms even when grouped under 1 coordinator
        assert_eq!(grouped_topo.players.len(), 3);
        assert_eq!(grouped_topo.players[0].name, "Entryway");
        assert_eq!(grouped_topo.players[1].name, "Play");
        assert_eq!(grouped_topo.players[2].name, "Surround");

        let multi = r#"&lt;ZoneGroups&gt;
            &lt;ZoneGroup Coordinator="RINCON_A" ID="1"&gt;
              &lt;ZoneGroupMember UUID="RINCON_A" Location="http://192.0.2.1:1400/xml/device_description.xml" ZoneName="Entryway"/&gt;
            &lt;/ZoneGroup&gt;
            &lt;ZoneGroup Coordinator="RINCON_SUB" ID="2"&gt;
              &lt;ZoneGroupMember UUID="RINCON_SUB" Invisible="1" Location="http://192.0.2.9:1400/xml/device_description.xml" ZoneName="Sub"/&gt;
            &lt;/ZoneGroup&gt;
            &lt;ZoneGroup Coordinator="RINCON_C" ID="3"&gt;
              &lt;ZoneGroupMember UUID="RINCON_C" Location="http://192.0.2.3:1400/xml/device_description.xml" ZoneName="Play"/&gt;
            &lt;/ZoneGroup&gt;
            &lt;/ZoneGroups&gt;"#;
        assert_eq!(
            parse_coordinators(multi),
            vec![
                Coordinator {
                    name: "Entryway".to_owned(),
                    origin: "http://192.0.2.1:1400".to_owned()
                },
                Coordinator {
                    name: "Play".to_owned(),
                    origin: "http://192.0.2.3:1400".to_owned()
                },
            ]
        );
    }

    #[test]
    fn parses_absolute_delta_and_mute_payloads() {
        assert_eq!(parse_vol_cmd("35"), Some(VolCmd::Absolute(35)));
        assert_eq!(parse_vol_cmd("v:0"), Some(VolCmd::Absolute(0)));
        assert_eq!(parse_vol_cmd("v:120"), Some(VolCmd::Absolute(100)));
        assert_eq!(parse_vol_cmd("+2"), Some(VolCmd::Delta(2)));
        assert_eq!(parse_vol_cmd("-3\n"), Some(VolCmd::Delta(-3)));
        assert_eq!(parse_vol_cmd(r#"{"delta": -4}"#), Some(VolCmd::Delta(-4)));
        assert_eq!(parse_vol_cmd("nope"), None);
        assert_eq!(parse_vol("24"), Some(24));
        assert_eq!(parse_mute("1"), Some(true));
        assert_eq!(parse_mute("0"), Some(false));
        assert_eq!(parse_bool("on"), Some(true));
        assert_eq!(parse_bool("off"), Some(false));
        assert_eq!(parse_mute(r#"{"muted":true}"#), Some(true));
        assert_eq!(parse_mute("wat"), None);
    }
}
