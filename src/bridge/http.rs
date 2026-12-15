//! Browser-facing LAN protocol. Commands wait for the mixer; slider ticks and mute only enqueue.
use super::{Bridge, DspOp, PlayerDsp, SyncCmd};
use serde_json::{Value, json};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub(super) fn handle(mut stream: TcpStream, bridge: &Bridge) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    let mut input = BufReader::new(&stream);
    let mut request = String::new();
    let mut headers = input.by_ref().take(16 * 1024);
    headers.read_line(&mut request)?;
    let mut parts = request.split_whitespace();
    let (Some(method), Some(target)) = (parts.next(), parts.next()) else {
        return Ok(());
    };
    let path = target.split_once('?').map_or(target, |(path, _)| path);
    let mut len = 0;
    let mut line = String::new();
    loop {
        line.clear();
        if headers.read_line(&mut line)? == 0 {
            return Ok(());
        }
        if line == "\r\n" || line == "\n" {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            len = value.trim().parse().unwrap_or(usize::MAX);
        }
    }
    if method == "OPTIONS" {
        return respond(&mut stream, "204 No Content", b"");
    }
    if len > 4096 {
        return respond(&mut stream, "413 Content Too Large", b"");
    }
    let mut body = vec![0; len];
    input.read_exact(&mut body)?;
    let (status, data) = match route(bridge, method, path, &String::from_utf8_lossy(&body)) {
        Ok(data) => ("200 OK", data),
        Err((status, error)) => (status, json!({"ok": false, "error": error})),
    };
    respond(&mut stream, status, &serde_json::to_vec(&data)?)
}

fn route(
    bridge: &Bridge,
    method: &str,
    path: &str,
    body: &str,
) -> Result<Value, (&'static str, String)> {
    let bad = || ("400 Bad Request", format!("invalid payload for {path}"));
    let unavailable = |error| ("502 Bad Gateway", error);
    let command = |make: fn(u8) -> SyncCmd| {
        let volume = parse_vol(body).ok_or_else(bad)?;
        let state = bridge.run_cmd(make(volume)).map_err(unavailable)?;
        let players: Vec<_> = state
            .players
            .into_iter()
            .map(|(name, level)| json!({"name": name, "volume": level}))
            .collect();
        Ok(json!({
            "ok": true, "locked": state.locked, "volume": volume,
            "groups": state.groups, "players": players,
        }))
    };
    let dsp = |op| {
        bridge
            .dsp(op)
            .map(|players| dsp_state(&players))
            .map_err(unavailable)
    };
    let boolean = || parse_bool(body).ok_or_else(bad);
    match (method, path) {
        ("GET", "/sonos/status") => {
            let topo = bridge.discover().map_err(unavailable)?;
            Ok(json!({"ok": true, "coordinators": topo.coordinators}))
        }
        ("POST", "/sonos/sync") => command(SyncCmd::Anchor),
        ("POST", "/sonos/lock") => command(SyncCmd::Lock),
        ("POST", "/sonos/unlock") => command(SyncCmd::Unlock),
        ("POST", "/sonos/volume") => {
            let (volume, prev) = parse_vol_pair(body).ok_or_else(bad)?;
            bridge.enqueue_vol(volume, prev);
            Ok(json!({"ok": true, "volume": volume, "groups": bridge.cached_count()}))
        }
        ("POST", "/sonos/mute") => {
            let muted = boolean()?;
            bridge.enqueue_mute(muted);
            Ok(json!({"ok": true, "muted": muted, "groups": bridge.cached_count()}))
        }
        ("GET", "/sonos/dsp") => dsp(None),
        ("POST", "/sonos/loudness") => dsp(Some(DspOp::Loudness(boolean()?))),
        ("POST", "/sonos/trueplay") => dsp(Some(DspOp::Trueplay(boolean()?))),
        _ => Err(("404 Not Found", "not found".to_owned())),
    }
}

fn dsp_state(players: &[PlayerDsp]) -> Value {
    let counts = |setting: fn(&PlayerDsp) -> Option<bool>| {
        let mut total = 0;
        let mut on = 0;
        for enabled in players.iter().filter_map(setting) {
            total += 1;
            on += usize::from(enabled);
        }
        json!({"on": on, "total": total})
    };
    json!({
        "ok": true,
        "loudness": counts(|p| p.loudness),
        "trueplay": counts(|p| p.trueplay),
        "players": players,
    })
}

fn respond(stream: &mut TcpStream, status: &str, body: &[u8]) -> io::Result<()> {
    let hdr = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: application/json\r\n\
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
    stream.write_all(body)
}

pub fn parse_vol_pair(body: &str) -> Option<(u8, Option<u8>)> {
    if let Some((value, from)) = body
        .trim()
        .strip_prefix("v:")
        .and_then(|s| s.split_once(':'))
    {
        return Some((parse_vol(value)?, Some(parse_vol(from)?)));
    }
    parse_vol(body).map(|v| (v, None))
}

pub fn parse_vol(body: &str) -> Option<u8> {
    let s = body.trim();
    let level = if s.starts_with('{') {
        let data: Value = serde_json::from_str(s).ok()?;
        let value = data.get("volume").or_else(|| data.get("anchor"))?;
        u8::try_from(value.as_u64()?).ok()?
    } else {
        s.strip_prefix("v:").unwrap_or(s).trim().parse().ok()?
    };
    Some(level.min(100))
}

pub fn parse_bool(body: &str) -> Option<bool> {
    let s = body.trim();
    if s.starts_with('{') {
        let data: Value = serde_json::from_str(s).ok()?;
        return ["muted", "mute", "loudness", "trueplay", "on", "enabled"]
            .iter()
            .find_map(|key| data.get(*key)?.as_bool());
    }
    match s.to_ascii_lowercase().as_str() {
        "1" | "true" | "on" => Some(true),
        "0" | "false" | "off" => Some(false),
        _ => None,
    }
}
