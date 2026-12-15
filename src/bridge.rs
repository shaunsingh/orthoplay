use rayon::prelude::{IntoParallelRefIterator, ParallelIterator};
use std::collections::{BTreeSet, HashMap};
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, mpsc};
use std::thread;
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(20);
const REDISCOVER_COOLDOWN: Duration = Duration::from_secs(5);
const EXT_SPLIT_IDLE: Duration = Duration::from_millis(1500);
const CMD_TIMEOUT: Duration = Duration::from_secs(4);
const SSDP_ADDR: &str = "239.255.255.250:1900";
const SSDP_QUERY: &[u8] = b"M-SEARCH * HTTP/1.1\r\n\
HOST: 239.255.255.250:1900\r\n\
MAN: \"ssdp:discover\"\r\n\
MX: 1\r\n\
ST: urn:schemas-upnp-org:device:ZonePlayer:1\r\n\r\n";

const SVC_ZGT: &str = "urn:schemas-upnp-org:service:ZoneGroupTopology:1";
const SVC_GRC: &str = "urn:schemas-upnp-org:service:GroupRenderingControl:1";
const SVC_RC: &str = "urn:schemas-upnp-org:service:RenderingControl:1";
const PATH_ZGT: &str = "/ZoneGroupTopology/Control";
const PATH_GRC: &str = "/MediaRenderer/GroupRenderingControl/Control";
const PATH_RC: &str = "/MediaRenderer/RenderingControl/Control";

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Anchor {
    pub o0: u8,
    pub s0: u8,
}

struct PlayerDsp {
    name: String,
    loudness: bool,
    trueplay: bool,
}

enum DspOp {
    Loudness(bool),
    Trueplay(bool),
}

#[derive(Clone, Copy)]
enum SyncCmd {
    Anchor(u8),
    Lock(u8),
    Unlock(u8),
}

struct CmdResult {
    locked: bool,
    groups: usize,
    players: Vec<(String, u8)>,
}

struct CmdReq {
    cmd: SyncCmd,
    reply: mpsc::SyncSender<Result<CmdResult, String>>,
}

// single-flight conflating mailbox: /volume returns <1ms, button cmds wait ~20ms for verified completion
#[derive(Default)]
struct Mailbox {
    cmd: Option<CmdReq>,
    vol: Option<(u8, Option<u8>)>,
    mute: Option<bool>,
}

struct WorkerState {
    agent: ureq::Agent,
    seed: Option<String>,
    topo: Topology,
    topo_updated: Option<Instant>,
    last_rediscover: Option<Instant>,
    last_vol_at: Option<Instant>,
    last_od_vol: Option<u8>,
    locked: bool,
    anchors: HashMap<String, Anchor>,
    saved_split: HashMap<String, Anchor>,
    last_sent: HashMap<String, u8>,
}

struct Bridge {
    mbox: Mutex<Mailbox>,
    wake: Condvar,
    status_cache: Mutex<Vec<Coordinator>>,
    seed: Option<String>,
    agent: ureq::Agent,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Bridge {
    fn new(seed: Option<String>) -> Arc<Self> {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(2)))
            .build()
            .new_agent();
        let bridge = Arc::new(Self {
            mbox: Mutex::new(Mailbox::default()),
            wake: Condvar::new(),
            status_cache: Mutex::new(Vec::new()),
            seed: seed.clone(),
            agent: agent.clone(),
        });
        let wb = Arc::clone(&bridge);
        thread::spawn(move || run_worker(&wb, agent, seed));
        bridge
    }

    fn run_cmd(&self, cmd: SyncCmd) -> Result<CmdResult, String> {
        let (tx, rx) = mpsc::sync_channel(1);
        {
            let mut m = lock(&self.mbox);
            m.cmd = Some(CmdReq { cmd, reply: tx });
            m.vol = None;
        }
        self.wake.notify_one();
        rx.recv_timeout(CMD_TIMEOUT)
            .map_err(|_| "sonos command superseded or timed out".to_owned())?
    }

    fn enqueue_vol(&self, od_vol: u8, prev_od: Option<u8>) {
        let mut m = lock(&self.mbox);
        // keep earliest drag-start anchor across conflated volume ticks
        let keep_prev = m.vol.and_then(|(_, p)| p).or(prev_od);
        m.vol = Some((od_vol.min(100), keep_prev));
        drop(m);
        self.wake.notify_one();
    }

    fn enqueue_mute(&self, muted: bool) {
        lock(&self.mbox).mute = Some(muted);
        self.wake.notify_one();
    }

    fn set_status_cache(&self, coords: &[Coordinator]) {
        let mut g = lock(&self.status_cache);
        g.clear();
        g.extend_from_slice(coords);
    }

    fn cached_count(&self) -> usize {
        lock(&self.status_cache).len()
    }

    fn discover(&self) -> Result<Topology, String> {
        let hints: Vec<String> = lock(&self.status_cache)
            .iter()
            .map(|c| c.origin.clone())
            .collect();
        let topo = discover_topology(&self.agent, self.seed.as_deref(), &hints)?;
        self.set_status_cache(&topo.coordinators);
        Ok(topo)
    }

    fn dsp(&self, op: Option<DspOp>) -> Result<Vec<PlayerDsp>, String> {
        let topo = self.discover()?;
        if let Some(op) = op {
            topo.players.par_iter().for_each(|p| match op {
                DspOp::Loudness(on) => {
                    let _ = set_loudness(&self.agent, &p.origin, on);
                }
                DspOp::Trueplay(on) => {
                    let _ = set_trueplay(&self.agent, &p.origin, on);
                }
            });
        }
        Ok(topo
            .players
            .par_iter()
            .map(|p| PlayerDsp {
                name: p.name.clone(),
                loudness: get_loudness(&self.agent, &p.origin).unwrap_or(false),
                trueplay: get_trueplay(&self.agent, &p.origin).unwrap_or(false),
            })
            .collect())
    }
}

fn run_worker(bridge: &Bridge, agent: ureq::Agent, seed: Option<String>) {
    let mut ws = WorkerState {
        agent,
        seed,
        topo: Topology {
            coordinators: Vec::new(),
            players: Vec::new(),
        },
        topo_updated: None,
        last_rediscover: None,
        last_vol_at: None,
        last_od_vol: None,
        locked: false,
        anchors: HashMap::new(),
        saved_split: HashMap::new(),
        last_sent: HashMap::new(),
    };

    if let Ok(topo) = ws.ensure_topo(true) {
        bridge.set_status_cache(&topo.coordinators);
    }

    loop {
        let work = {
            let mut m = lock(&bridge.mbox);
            while m.cmd.is_none() && m.vol.is_none() && m.mute.is_none() {
                m = bridge
                    .wake
                    .wait(m)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
            std::mem::take(&mut *m)
        };

        if let Some(req) = work.cmd {
            let res = ws.exec_cmd(req.cmd, bridge);
            let _ = req.reply.send(res);
        }
        if let Some(muted) = work.mute {
            ws.apply_mute(muted, bridge);
        }
        if let Some((v, prev_od)) = work.vol {
            ws.apply_abs_vol(v, prev_od, bridge);
        }
    }
}

impl WorkerState {
    fn ensure_topo(&mut self, force: bool) -> Result<Topology, String> {
        let fresh_enough = if force {
            self.last_rediscover
                .is_some_and(|t| t.elapsed() < REDISCOVER_COOLDOWN)
        } else {
            self.topo_updated.is_some_and(|t| t.elapsed() < CACHE_TTL)
        };
        if !self.topo.players.is_empty() && fresh_enough {
            return Ok(self.topo.clone());
        }
        self.refresh_topo()
    }

    fn refresh_topo(&mut self) -> Result<Topology, String> {
        self.last_rediscover = Some(Instant::now());
        let hints: Vec<String> = self.topo.players.iter().map(|c| c.origin.clone()).collect();
        let topo = discover_topology(&self.agent, self.seed.as_deref(), &hints)?;
        self.topo.clone_from(&topo);
        self.topo_updated = Some(Instant::now());
        Ok(topo)
    }

    fn read_live_volumes(&self, players: &[Coordinator], fallback: u8) -> Vec<(String, u8)> {
        players
            .par_iter()
            .map(|p| {
                let v = get_player_volume(&self.agent, &p.origin).unwrap_or(fallback);
                (p.origin.clone(), v)
            })
            .collect()
    }

    fn store_split(&mut self, o0: u8, live: &[(String, u8)], save_split: bool) {
        self.anchors.clear();
        self.last_sent.clear();
        for (origin, s0) in live {
            // if a player starts at 0, lock 1:1 from 0 so turning up wakes it immediately
            let anchor = if *s0 == 0 {
                Anchor { o0: 0, s0: 0 }
            } else {
                Anchor { o0, s0: *s0 }
            };
            self.anchors.insert(origin.clone(), anchor);
            self.last_sent.insert(origin.clone(), *s0);
        }
        if save_split {
            self.saved_split.clone_from(&self.anchors);
        }
    }

    fn exec_cmd(&mut self, cmd: SyncCmd, bridge: &Bridge) -> Result<CmdResult, String> {
        let topo = self.refresh_topo()?;
        bridge.set_status_cache(&topo.coordinators);
        let players_out = match cmd {
            SyncCmd::Anchor(o0) => {
                let live = self.read_live_volumes(&topo.players, o0);
                let ext = externally_changed(&live, &self.last_sent);
                let split = has_split(&live, o0);
                if self.locked && !ext && !self.saved_split.is_empty() {
                    // client reconnected while bridge still locked: preserve lock & remembered split
                    eprintln!("[orthoplay] sync o0={o0} (kept locked, live={})", fmt_vols(&topo.players, &live));
                } else {
                    self.locked = false;
                    let save = self.saved_split.is_empty() || split;
                    self.store_split(o0, &live, save);
                    eprintln!("[orthoplay] sync o0={o0} save={save} ({})", fmt_vols(&topo.players, &live));
                }
                self.last_od_vol = Some(o0);
                self.last_vol_at = Some(Instant::now());
                live_named(&topo.players, &live)
            }
            SyncCmd::Lock(v) => {
                let live = self.read_live_volumes(&topo.players, v);
                if !self.locked && should_capture_split(self.saved_split.is_empty(), v, &live, &self.last_sent) {
                    self.store_split(v, &live, true);
                }
                self.locked = true;
                let applied = self.send_with_retry(&topo, v, bridge);
                self.last_od_vol = Some(v);
                self.last_vol_at = Some(Instant::now());
                eprintln!(
                    "[orthoplay] lock v={v} ({} -> {})",
                    fmt_vols(&topo.players, &live),
                    fmt_named(&applied)
                );
                applied
            }
            SyncCmd::Unlock(v) => {
                let live = self.read_live_volumes(&topo.players, v);
                self.locked = false;
                if !self.saved_split.is_empty() {
                    self.anchors.clone_from(&self.saved_split);
                }
                let applied = self.send_with_retry(&topo, v, bridge);
                self.last_od_vol = Some(v);
                self.last_vol_at = Some(Instant::now());
                eprintln!(
                    "[orthoplay] unlock v={v} ({} -> {})",
                    fmt_vols(&topo.players, &live),
                    fmt_named(&applied)
                );
                applied
            }
        };
        Ok(CmdResult {
            locked: self.locked,
            groups: topo.coordinators.len(),
            players: players_out,
        })
    }

    fn send_with_retry(&mut self, topo: &Topology, v: u8, bridge: &Bridge) -> Vec<(String, u8)> {
        let ok = self.send_players(&topo.players, v, true);
        let active_topo = if ok {
            topo.clone()
        } else if let Ok(fresh) = self.refresh_topo() {
            bridge.set_status_cache(&fresh.coordinators);
            let _ = self.send_players(&fresh.players, v, true);
            fresh
        } else {
            topo.clone()
        };
        // refresh Sonos group volume snapshots so grouped AirPlay sliders reflect per-player changes immediately
        if active_topo.players.len() > active_topo.coordinators.len() {
            active_topo.coordinators.par_iter().for_each(|c| {
                let _ = snapshot_group_volume(&self.agent, &c.origin);
            });
        }
        active_topo
            .players
            .iter()
            .map(|p| {
                let t = self
                    .last_sent
                    .get(&p.origin)
                    .copied()
                    .unwrap_or_else(|| player_target(self.anchors.get(&p.origin).copied(), self.locked, v));
                (p.name.clone(), t)
            })
            .collect()
    }

    fn send_players(&mut self, players: &[Coordinator], v: u8, force: bool) -> bool {
        if !self.locked && players.iter().any(|p| !self.anchors.contains_key(&p.origin)) {
            let live = self.read_live_volumes(players, v);
            self.store_split(v, &live, self.saved_split.is_empty() || has_split(&live, v));
        }
        let plan: Vec<(String, u8)> = players
            .iter()
            .filter_map(|p| {
                let target = player_target(self.anchors.get(&p.origin).copied(), self.locked, v);
                (force || self.last_sent.get(&p.origin).copied() != Some(target))
                    .then(|| (p.origin.clone(), target))
            })
            .collect();
        if plan.is_empty() {
            return true;
        }
        let results: Vec<(String, u8, bool)> = plan
            .par_iter()
            .map(|(orig, t)| (orig.clone(), *t, set_player_volume(&self.agent, orig, *t).is_ok()))
            .collect();
        let mut all_ok = true;
        for (orig, target, ok) in results {
            if ok {
                self.last_sent.insert(orig, target);
            } else {
                all_ok = false;
            }
        }
        all_ok
    }

    fn apply_abs_vol(&mut self, v: u8, prev_od: Option<u8>, bridge: &Bridge) {
        let Ok(topo) = self.ensure_topo(false) else {
            return;
        };
        // if idle while unlocked and user tweaked rooms externally (AirPlay/Sonos app), capture new split before scaling
        if !self.locked && self.last_vol_at.is_none_or(|t| t.elapsed() >= EXT_SPLIT_IDLE) {
            let anchor_od = prev_od.or(self.last_od_vol).unwrap_or(v);
            let live = self.read_live_volumes(&topo.players, anchor_od);
            if externally_changed(&live, &self.last_sent) && anchor_od > 0 && anchor_od < 100 {
                let save = self.saved_split.is_empty() || has_split(&live, anchor_od);
                self.store_split(anchor_od, &live, save);
                eprintln!("[orthoplay] external split detected o0={anchor_od} ({})", fmt_vols(&topo.players, &live));
            }
        }
        if !self.send_players(&topo.players, v, false)
            && let Ok(fresh) = self.ensure_topo(true)
        {
            bridge.set_status_cache(&fresh.coordinators);
            self.send_players(&fresh.players, v, true);
        }
        self.last_od_vol = Some(v);
        self.last_vol_at = Some(Instant::now());
    }

    fn apply_mute(&mut self, muted: bool, bridge: &Bridge) {
        let Ok(topo) = self.ensure_topo(false) else {
            return;
        };
        let send = |agent: &ureq::Agent, cs: &[Coordinator]| {
            cs.par_iter()
                .try_for_each(|c| set_group_mute(agent, &c.origin, muted))
                .is_ok()
        };
        if !send(&self.agent, &topo.coordinators)
            && let Ok(fresh) = self.ensure_topo(true)
        {
            bridge.set_status_cache(&fresh.coordinators);
            send(&self.agent, &fresh.coordinators);
        }
    }
}

fn externally_changed(live: &[(String, u8)], last_sent: &HashMap<String, u8>) -> bool {
    !live.is_empty() && live.iter().any(|(orig, v)| last_sent.get(orig).copied() != Some(*v))
}

fn has_split(live: &[(String, u8)], od_vol: u8) -> bool {
    live.iter().any(|(_, v)| *v != od_vol)
}

fn should_capture_split(
    saved_empty: bool,
    od_vol: u8,
    live: &[(String, u8)],
    last_sent: &HashMap<String, u8>,
) -> bool {
    od_vol > 0 && od_vol < 100 && (saved_empty || (externally_changed(live, last_sent) && has_split(live, od_vol)))
}

fn live_named(players: &[Coordinator], live: &[(String, u8)]) -> Vec<(String, u8)> {
    players
        .iter()
        .zip(live.iter())
        .map(|(p, (_, v))| (p.name.clone(), *v))
        .collect()
}

fn fmt_named(items: &[(String, u8)]) -> String {
    items.iter().map(|(n, v)| format!("{n}={v}")).collect::<Vec<_>>().join(" ")
}

fn fmt_vols(players: &[Coordinator], live: &[(String, u8)]) -> String {
    fmt_named(&live_named(players, live))
}

pub fn player_target(anchor: Option<Anchor>, locked: bool, v: u8) -> u8 {
    let v = v.min(100);
    if locked {
        return v;
    }
    let a = anchor.unwrap_or(Anchor { o0: 0, s0: 0 });
    map_anchored_volume(a.o0, a.s0, v)
}

/// piecewise-linear anchored volume mapping: v=0 -> 0, v=100 -> 100, v=o0 -> s0, monotonic & reversible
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
        let (so, ss) = (100 - o0, 100 - s0);
        (s0 + (ss * (v - o0) + so / 2) / so).min(100) as u8
    }
}

pub fn serve_bridge(bind: &str, seed: Option<String>) -> io::Result<()> {
    let bridge = Bridge::new(seed);
    match bridge.discover() {
        Ok(topo) => {
            let names: Vec<&str> = topo.coordinators.iter().map(|c| c.name.as_str()).collect();
            eprintln!(
                "[orthoplay] sonos bridge at http://{bind} ({} group(s): {})",
                topo.coordinators.len(),
                names.join(", ")
            );
        }
        Err(e) => eprintln!("[orthoplay] sonos bridge at http://{bind} (initial scan: {e})"),
    }

    let listener = TcpListener::bind(bind)?;
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let b = Arc::clone(&bridge);
        thread::spawn(move || {
            let _ = handle(stream, &b);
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
        ("GET", "/sonos/status") => match bridge.discover() {
            Ok(topo) => {
                let items: Vec<String> = topo
                    .coordinators
                    .iter()
                    .map(|c| {
                        format!(
                            r#"{{"name":"{}","origin":"{}"}}"#,
                            json_escape(&c.name),
                            json_escape(&c.origin)
                        )
                    })
                    .collect();
                write_json(&mut stream, "200 OK", &format!(r#"{{"ok":true,"coordinators":[{}]}}"#, items.join(",")))
            }
            Err(e) => write_err(&mut stream, "502 Bad Gateway", &e),
        },
        ("POST", "/sonos/sync") => match parse_vol(&body) {
            Some(v) => write_cmd(&mut stream, v, bridge.run_cmd(SyncCmd::Anchor(v))),
            None => write_err(&mut stream, "400 Bad Request", "bad anchor"),
        },
        ("POST", "/sonos/lock") => match parse_vol(&body) {
            Some(v) => write_cmd(&mut stream, v, bridge.run_cmd(SyncCmd::Lock(v))),
            None => write_err(&mut stream, "400 Bad Request", "bad volume"),
        },
        ("POST", "/sonos/unlock") => match parse_vol(&body) {
            Some(v) => write_cmd(&mut stream, v, bridge.run_cmd(SyncCmd::Unlock(v))),
            None => write_err(&mut stream, "400 Bad Request", "bad volume"),
        },
        ("POST", "/sonos/volume") => match parse_vol_pair(&body) {
            Some((v, prev)) => {
                bridge.enqueue_vol(v, prev);
                write_json(&mut stream, "200 OK", &format!(r#"{{"ok":true,"volume":{v},"groups":{}}}"#, bridge.cached_count()))
            }
            None => write_err(&mut stream, "400 Bad Request", "bad volume"),
        },
        ("POST", "/sonos/mute") => match parse_bool(&body) {
            Some(muted) => {
                bridge.enqueue_mute(muted);
                write_json(&mut stream, "200 OK", &format!(r#"{{"ok":true,"muted":{muted},"groups":{}}}"#, bridge.cached_count()))
            }
            None => write_err(&mut stream, "400 Bad Request", "bad mute"),
        },
        ("GET", "/sonos/dsp") => write_dsp(&mut stream, bridge.dsp(None)),
        ("POST", "/sonos/loudness") => match parse_bool(&body) {
            Some(on) => write_dsp(&mut stream, bridge.dsp(Some(DspOp::Loudness(on)))),
            None => write_err(&mut stream, "400 Bad Request", "bad loudness"),
        },
        ("POST", "/sonos/trueplay") => match parse_bool(&body) {
            Some(on) => write_dsp(&mut stream, bridge.dsp(Some(DspOp::Trueplay(on)))),
            None => write_err(&mut stream, "400 Bad Request", "bad trueplay"),
        },
        _ => write_err(&mut stream, "404 Not Found", "not found"),
    }
}

fn write_json(stream: &mut TcpStream, status: &str, body: &str) -> io::Result<()> {
    write_resp(stream, status, "application/json", body.as_bytes())
}

fn write_err(stream: &mut TcpStream, status: &str, msg: &str) -> io::Result<()> {
    write_json(stream, status, &format!(r#"{{"ok":false,"error":"{}"}}"#, json_escape(msg)))
}

fn write_cmd(stream: &mut TcpStream, v: u8, res: Result<CmdResult, String>) -> io::Result<()> {
    match res {
        Ok(r) => {
            let items: Vec<String> = r
                .players
                .iter()
                .map(|(n, vol)| format!(r#"{{"name":"{}","volume":{vol}}}"#, json_escape(n)))
                .collect();
            let out = format!(
                r#"{{"ok":true,"locked":{},"volume":{v},"groups":{},"players":[{}]}}"#,
                r.locked,
                r.groups,
                items.join(",")
            );
            write_json(stream, "200 OK", &out)
        }
        Err(e) => write_err(stream, "502 Bad Gateway", &e),
    }
}

fn write_dsp(stream: &mut TcpStream, res: Result<Vec<PlayerDsp>, String>) -> io::Result<()> {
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
            write_json(stream, "200 OK", &out)
        }
        Err(e) => write_err(stream, "502 Bad Gateway", &e),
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
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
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
    Ok(Some((
        method,
        path,
        String::from_utf8_lossy(&buf[body_start..body_end]).into_owned(),
    )))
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
    query_topology_origins(agent, &ssdp_discover_origins()?)
}

fn query_topology_origins(agent: &ureq::Agent, origins: &[String]) -> Result<Topology, String> {
    for origin in origins {
        if let Ok(xml) = soap(agent, origin, PATH_ZGT, SVC_ZGT, "GetZoneGroupState", "") {
            let topo = parse_topology(&xml);
            if !topo.coordinators.is_empty() {
                return Ok(topo);
            }
        }
    }
    Err("no sonos coordinators found on LAN".to_owned())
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
        let Ok((n, _)) = sock.recv_from(&mut buf) else {
            break;
        };
        let before = origins.len();
        for line in String::from_utf8_lossy(&buf[..n]).lines() {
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
    if origins.is_empty() {
        return Err("no sonos speakers answered SSDP".to_owned());
    }
    Ok(origins.into_iter().collect())
}

fn soap(
    agent: &ureq::Agent,
    origin: &str,
    path: &str,
    svc: &str,
    action: &str,
    inner: &str,
) -> Result<String, String> {
    let url = format!("{origin}{path}");
    let soap_hdr = format!(r#""{svc}#{action}""#);
    let xml = format!(
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:{action} xmlns:u="{svc}">{inner}</u:{action}></s:Body></s:Envelope>"#
    );
    agent
        .post(&url)
        .header("Content-Type", r#"text/xml; charset="utf-8""#)
        .header("SOAPACTION", &soap_hdr)
        // Sonos UPnP closes idle sockets aggressively; fresh TCP (~0.3ms on LAN) avoids stale-EOF on POST
        .header("Connection", "close")
        .send(&xml)
        .map_err(|e| format!("POST {url}: {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("read {url}: {e}"))
}

fn get_player_volume(agent: &ureq::Agent, origin: &str) -> Result<u8, String> {
    let resp = soap(agent, origin, PATH_RC, SVC_RC, "GetVolume", "<InstanceID>0</InstanceID><Channel>Master</Channel>")?;
    parse_xml_tag_u8(&resp, "CurrentVolume").ok_or_else(|| format!("missing CurrentVolume from {origin}"))
}

fn set_player_volume(agent: &ureq::Agent, origin: &str, vol: u8) -> Result<(), String> {
    let inner = format!(
        "<InstanceID>0</InstanceID><Channel>Master</Channel><DesiredVolume>{}</DesiredVolume>",
        vol.min(100)
    );
    soap(agent, origin, PATH_RC, SVC_RC, "SetVolume", &inner).map(|_| ())
}

fn set_group_mute(agent: &ureq::Agent, origin: &str, muted: bool) -> Result<(), String> {
    let inner = format!("<InstanceID>0</InstanceID><DesiredMute>{}</DesiredMute>", i32::from(muted));
    soap(agent, origin, PATH_GRC, SVC_GRC, "SetGroupMute", &inner).map(|_| ())
}

fn snapshot_group_volume(agent: &ureq::Agent, origin: &str) -> Result<(), String> {
    soap(agent, origin, PATH_GRC, SVC_GRC, "SnapshotGroupVolume", "<InstanceID>0</InstanceID>").map(|_| ())
}

fn get_loudness(agent: &ureq::Agent, origin: &str) -> Result<bool, String> {
    let resp = soap(agent, origin, PATH_RC, SVC_RC, "GetLoudness", "<InstanceID>0</InstanceID><Channel>Master</Channel>")?;
    parse_xml_tag_u8(&resp, "CurrentLoudness")
        .map(|v| v != 0)
        .ok_or_else(|| format!("missing CurrentLoudness from {origin}"))
}

fn set_loudness(agent: &ureq::Agent, origin: &str, on: bool) -> Result<(), String> {
    let inner = format!("<InstanceID>0</InstanceID><Channel>Master</Channel><DesiredLoudness>{}</DesiredLoudness>", i32::from(on));
    soap(agent, origin, PATH_RC, SVC_RC, "SetLoudness", &inner).map(|_| ())
}

fn get_trueplay(agent: &ureq::Agent, origin: &str) -> Result<bool, String> {
    let resp = soap(agent, origin, PATH_RC, SVC_RC, "GetRoomCalibrationStatus", "<InstanceID>0</InstanceID>")?;
    parse_xml_tag_u8(&resp, "RoomCalibrationEnabled")
        .map(|v| v != 0)
        .ok_or_else(|| format!("missing RoomCalibrationEnabled from {origin}"))
}

fn set_trueplay(agent: &ureq::Agent, origin: &str, on: bool) -> Result<(), String> {
    let inner = format!("<InstanceID>0</InstanceID><RoomCalibrationEnabled>{}</RoomCalibrationEnabled>", i32::from(on));
    soap(agent, origin, PATH_RC, SVC_RC, "SetRoomCalibrationStatus", &inner).map(|_| ())
}

fn parse_xml_tag_u8(xml: &str, tag: &str) -> Option<u8> {
    let open = format!("<{tag}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&format!("</{tag}>"))?;
    xml[s..s + e].trim().parse::<u8>().ok().map(|v| v.min(100))
}

pub fn parse_topology(raw_xml: &str) -> Topology {
    let xml = raw_xml
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    let mut coord_uuids = Vec::new();
    let mut scan = xml.as_str();
    while let Some(i) = scan.find("<ZoneGroup ") {
        let rest = &scan[i..];
        let Some(end) = rest.find('>') else { break };
        if let Some(uuid) = xml_attr(&rest[..end], "Coordinator")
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
        let Some(end) = rest.find('>') else { break };
        let tag = &rest[..end];
        if xml_attr(tag, "Invisible") != Some("1")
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
    let coordinators = coord_uuids.into_iter().filter_map(|u| members.remove(&u)).collect();
    Topology { coordinators, players }
}

fn xml_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let pat = format!(r#"{name}=""#);
    let val = &tag[tag.find(&pat)? + pat.len()..];
    Some(&val[..val.find('"')?])
}

fn origin_from_location(loc: &str) -> Option<String> {
    let host_port = loc.strip_prefix("http://")?.split('/').next()?;
    (!host_port.is_empty()).then(|| format!("http://{host_port}"))
}

fn normalize_origin(seed: &str) -> String {
    let t = seed.trim().trim_end_matches('/');
    let host = t
        .strip_prefix("http://")
        .or_else(|| t.strip_prefix("https://"))
        .unwrap_or(t);
    if host.contains(':') {
        format!("http://{host}")
    } else {
        format!("http://{host}:1400")
    }
}

pub fn parse_vol_pair(body: &str) -> Option<(u8, Option<u8>)> {
    let s = body.trim();
    if let Some(raw) = s.strip_prefix("v:") {
        let raw = raw.trim();
        if let Some((a, b)) = raw.split_once(':') {
            return Some((a.trim().parse::<u8>().ok()?.min(100), b.trim().parse::<u8>().ok().map(|v| v.min(100))));
        }
        return raw.parse::<u8>().ok().map(|v| (v.min(100), None));
    }
    parse_vol(s).map(|v| (v, None))
}

pub fn parse_vol(body: &str) -> Option<u8> {
    let s = body.trim();
    let raw = s.strip_prefix("v:").map_or(s, str::trim);
    if let Ok(v) = raw.parse::<u8>() {
        return Some(v.min(100));
    }
    let idx = s.find("volume").or_else(|| s.find("anchor"))?;
    let tail = s[idx..].split_once(':')?.1.trim();
    let end = tail.find(|c: char| !c.is_ascii_digit()).unwrap_or(tail.len());
    tail[..end].parse::<u8>().ok().map(|v| v.min(100))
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
                    assert!(cur >= prev && cur <= 100);
                    prev = cur;
                }
            }
        }
        assert_eq!(map_anchored_volume(20, 40, 10), 20);
        assert_eq!(map_anchored_volume(0, 0, 24), 24);

        // exact lock vs remembered per-player split restoration
        let (a, b, c) = (
            Some(Anchor { o0: 35, s0: 30 }),
            Some(Anchor { o0: 35, s0: 45 }),
            Some(Anchor { o0: 35, s0: 25 }),
        );
        // locked -> every player matches OD-11 exact volume
        assert_eq!(player_target(a, true, 35), 35);
        assert_eq!(player_target(b, true, 50), 50);
        assert_eq!(player_target(c, true, 0), 0);
        // unlocked -> scales saved split proportionally and returns to exact split at o0
        assert_eq!(player_target(a, false, 50), 46);
        assert_eq!(player_target(b, false, 50), 58);
        assert_eq!(player_target(c, false, 50), 42);
        assert_eq!(player_target(a, false, 35), 30);
        assert_eq!(player_target(b, false, 35), 45);
        assert_eq!(player_target(c, false, 35), 25);
        assert_eq!(player_target(b, false, 0), 0);
    }

    #[test]
    fn parses_grouped_ungrouped_and_skips_invisible_satellites() {
        let grouped = r#"&lt;ZoneGroups&gt;&lt;ZoneGroup Coordinator="RINCON_A" ID="RINCON_A:1"&gt;
            &lt;ZoneGroupMember UUID="RINCON_A" Location="http://192.0.2.1:1400/xml/device_description.xml" ZoneName="Entryway"/&gt;
            &lt;ZoneGroupMember UUID="RINCON_B" Location="http://192.0.2.2:1400/xml/device_description.xml" ZoneName="Surround"/&gt;
            &lt;ZoneGroupMember UUID="RINCON_C" Location="http://192.0.2.3:1400/xml/device_description.xml" ZoneName="Play"/&gt;
            &lt;/ZoneGroup&gt;&lt;/ZoneGroups&gt;"#;
        let t = parse_topology(grouped);
        assert_eq!(t.coordinators.len(), 1);
        assert_eq!(t.coordinators[0].name, "Entryway");
        assert_eq!(
            t.players.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            vec!["Entryway", "Play", "Surround"]
        );

        let multi = r#"&lt;ZoneGroups&gt;
            &lt;ZoneGroup Coordinator="RINCON_A" ID="1"&gt;&lt;ZoneGroupMember UUID="RINCON_A" Location="http://192.0.2.1:1400/xml/device_description.xml" ZoneName="Entryway"/&gt;&lt;/ZoneGroup&gt;
            &lt;ZoneGroup Coordinator="RINCON_SUB" ID="2"&gt;&lt;ZoneGroupMember UUID="RINCON_SUB" Invisible="1" Location="http://192.0.2.9:1400/xml/device_description.xml" ZoneName="Sub"/&gt;&lt;/ZoneGroup&gt;
            &lt;ZoneGroup Coordinator="RINCON_C" ID="3"&gt;&lt;ZoneGroupMember UUID="RINCON_C" Location="http://192.0.2.3:1400/xml/device_description.xml" ZoneName="Play"/&gt;&lt;/ZoneGroup&gt;
            &lt;/ZoneGroups&gt;"#;
        let m = parse_topology(multi);
        assert_eq!(
            m.coordinators.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            vec!["Entryway", "Play"]
        );
    }

    #[test]
    fn parses_vol_and_bool_payloads() {
        assert_eq!(parse_vol("35"), Some(35));
        assert_eq!(parse_vol("v:0"), Some(0));
        assert_eq!(parse_vol("v:120"), Some(100));
        assert_eq!(parse_vol_pair("v:24:20"), Some((24, Some(20))));
        assert_eq!(parse_vol_pair("v:24"), Some((24, None)));
        assert_eq!(parse_vol(r#"{"volume": 42}"#), Some(42));
        assert_eq!(parse_vol("nope"), None);

        // split preservation invariants: never wipe saved split at v=0 or when unchanged
        let last = HashMap::from([("a".into(), 16_u8), ("b".into(), 28_u8)]);
        let same = vec![("a".into(), 16_u8), ("b".into(), 28_u8)];
        let at_zero = vec![("a".into(), 0_u8), ("b".into(), 0_u8)];
        let flat_at_od = vec![("a".into(), 22_u8), ("b".into(), 22_u8)];
        let ext_split = vec![("a".into(), 12_u8), ("b".into(), 34_u8)];
        let sonos_uniform_split = vec![("a".into(), 30_u8), ("b".into(), 30_u8)];
        assert!(should_capture_split(true, 22, &same, &last));
        assert!(!should_capture_split(false, 22, &same, &last));
        assert!(!should_capture_split(false, 0, &at_zero, &last));
        assert!(!should_capture_split(false, 22, &flat_at_od, &last));
        assert!(should_capture_split(false, 22, &ext_split, &last));
        assert!(should_capture_split(false, 22, &sonos_uniform_split, &last));
        assert_eq!(parse_bool("1"), Some(true));
        assert_eq!(parse_bool("0"), Some(false));
        assert_eq!(parse_bool("on"), Some(true));
        assert_eq!(parse_bool("off"), Some(false));
        assert_eq!(parse_bool(r#"{"muted":true}"#), Some(true));
        assert_eq!(parse_bool("wat"), None);
    }
}
