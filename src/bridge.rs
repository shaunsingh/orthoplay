use rayon::prelude::{IntoParallelRefIterator, ParallelIterator};
use std::collections::{BTreeSet, HashMap};
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const CACHE_TTL: Duration = Duration::from_secs(15);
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

struct Cache {
    coords: Vec<Coordinator>,
    updated: Option<Instant>,
}

struct BridgeState {
    agent: ureq::Agent,
    seed: Option<String>,
    cache: Mutex<Cache>,
}

impl BridgeState {
    fn new(seed: Option<String>) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(2)))
            .build()
            .new_agent();
        Self {
            agent,
            seed,
            cache: Mutex::new(Cache {
                coords: Vec::new(),
                updated: None,
            }),
        }
    }

    fn coordinators(&self, force: bool) -> Result<Vec<Coordinator>, String> {
        {
            let guard = self.cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if !force
                && !guard.coords.is_empty()
                && guard.updated.is_some_and(|t| t.elapsed() < CACHE_TTL)
            {
                return Ok(guard.coords.clone());
            }
        }
        let fresh = discover_coordinators(&self.agent, self.seed.as_deref())?;
        let mut guard = self.cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        guard.coords.clone_from(&fresh);
        guard.updated = Some(Instant::now());
        Ok(fresh)
    }

    fn adjust_volume(&self, delta: i32) -> Result<usize, String> {
        let clamped = delta.clamp(-25, 25);
        let coords = self.coordinators(false)?;
        let res = send_all_volume(&self.agent, &coords, clamped);
        if res.is_ok() {
            return Ok(coords.len());
        }
        // topology changes when user groups/ungroups rooms; retry once w/ fresh coordinators
        let fresh = self.coordinators(true)?;
        send_all_volume(&self.agent, &fresh, clamped)?;
        Ok(fresh.len())
    }

    fn set_mute(&self, muted: bool) -> Result<usize, String> {
        let coords = self.coordinators(false)?;
        let res = send_all_mute(&self.agent, &coords, muted);
        if res.is_ok() {
            return Ok(coords.len());
        }
        let fresh = self.coordinators(true)?;
        send_all_mute(&self.agent, &fresh, muted)?;
        Ok(fresh.len())
    }
}

pub fn serve_bridge(bind: &str, seed: Option<String>) -> io::Result<()> {
    let state = Arc::new(BridgeState::new(seed));
    match state.coordinators(true) {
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
        let state = Arc::clone(&state);
        thread::spawn(move || {
            let _ = handle(stream, &state);
        });
    }
    Ok(())
}

fn handle(mut stream: TcpStream, state: &BridgeState) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
    let Some((method, path, body)) = read_http(&mut stream)? else {
        return Ok(());
    };

    if method == "OPTIONS" {
        return write_resp(&mut stream, "204 No Content", "text/plain", b"");
    }

    let clean = path.split('?').next().unwrap_or("/");
    match (method.as_str(), clean) {
        ("GET", "/sonos/status") => match state.coordinators(true) {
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
        ("POST", "/sonos/volume") => match parse_delta(&body) {
            Some(delta) => match state.adjust_volume(delta) {
                Ok(n) => {
                    let out = format!(r#"{{"ok":true,"delta":{delta},"groups":{n}}}"#);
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
            None => write_resp(
                &mut stream,
                "400 Bad Request",
                "application/json",
                br#"{"ok":false,"error":"bad delta"}"#,
            ),
        },
        ("POST", "/sonos/mute") => match parse_mute(&body) {
            Some(muted) => match state.set_mute(muted) {
                Ok(n) => {
                    let out = format!(r#"{{"ok":true,"muted":{muted},"groups":{n}}}"#);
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
            None => write_resp(
                &mut stream,
                "400 Bad Request",
                "application/json",
                br#"{"ok":false,"error":"bad mute"}"#,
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

fn discover_coordinators(agent: &ureq::Agent, seed: Option<&str>) -> Result<Vec<Coordinator>, String> {
    let origins = if let Some(s) = seed {
        vec![normalize_origin(s)]
    } else {
        ssdp_discover_origins()?
    };

    for origin in &origins {
        if let Ok(xml) = soap_post(
            agent,
            &format!("{origin}/ZoneGroupTopology/Control"),
            "urn:schemas-upnp-org:service:ZoneGroupTopology:1#GetZoneGroupState",
            r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:GetZoneGroupState xmlns:u="urn:schemas-upnp-org:service:ZoneGroupTopology:1"></u:GetZoneGroupState></s:Body></s:Envelope>"#,
        ) {
            let coords = parse_coordinators(&xml);
            if !coords.is_empty() {
                return Ok(coords);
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
    let deadline = Instant::now() + Duration::from_millis(1200);
    while Instant::now() < deadline {
        match sock.recv_from(&mut buf) {
            Ok((n, _)) => {
                let text = String::from_utf8_lossy(&buf[..n]);
                for line in text.lines() {
                    if let Some((k, v)) = line.split_once(':')
                        && k.eq_ignore_ascii_case("location")
                        && let Some(orig) = origin_from_location(v.trim())
                    {
                        origins.insert(orig);
                    }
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

fn send_all_volume(agent: &ureq::Agent, coords: &[Coordinator], delta: i32) -> Result<(), String> {
    let body = format!(
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:SetRelativeGroupVolume xmlns:u="urn:schemas-upnp-org:service:GroupRenderingControl:1"><InstanceID>0</InstanceID><Adjustment>{delta}</Adjustment><AutoSnapshot>1</AutoSnapshot></u:SetRelativeGroupVolume></s:Body></s:Envelope>"#
    );
    coords.par_iter().try_for_each(|c| {
        soap_post(
            agent,
            &format!("{}/MediaRenderer/GroupRenderingControl/Control", c.origin),
            "urn:schemas-upnp-org:service:GroupRenderingControl:1#SetRelativeGroupVolume",
            &body,
        )
        .map(|_| ())
    })
}

fn send_all_mute(agent: &ureq::Agent, coords: &[Coordinator], muted: bool) -> Result<(), String> {
    let flag = i32::from(muted);
    let body = format!(
        r#"<?xml version="1.0"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:SetGroupMute xmlns:u="urn:schemas-upnp-org:service:GroupRenderingControl:1"><InstanceID>0</InstanceID><DesiredMute>{flag}</DesiredMute></u:SetGroupMute></s:Body></s:Envelope>"#
    );
    coords.par_iter().try_for_each(|c| {
        soap_post(
            agent,
            &format!("{}/MediaRenderer/GroupRenderingControl/Control", c.origin),
            "urn:schemas-upnp-org:service:GroupRenderingControl:1#SetGroupMute",
            &body,
        )
        .map(|_| ())
    })
}

fn soap_post(agent: &ureq::Agent, url: &str, action: &str, xml: &str) -> Result<String, String> {
    let soap_hdr = format!(r#""{action}""#);
    agent
        .post(url)
        .header("Content-Type", "text/xml; charset=\"utf-8\"")
        .header("SOAPACTION", &soap_hdr)
        .send(xml)
        .map_err(|e| format!("POST {url}: {e}"))?
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("read {url}: {e}"))
}

pub fn parse_coordinators(raw_xml: &str) -> Vec<Coordinator> {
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

    coord_uuids
        .into_iter()
        .filter_map(|u| members.remove(&u))
        .collect()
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

pub fn parse_delta(body: &str) -> Option<i32> {
    let s = body.trim();
    if let Ok(v) = s.parse::<i32>() {
        return Some(v);
    }
    let idx = s.find("delta")?;
    let tail = s[idx + 5..].trim_start_matches(['"', ':', ' ']);
    let end = tail
        .find(|c: char| !c.is_ascii_digit() && c != '-' && c != '+')
        .unwrap_or(tail.len());
    tail[..end].parse::<i32>().ok()
}

pub fn parse_mute(body: &str) -> Option<bool> {
    let s = body.trim().to_ascii_lowercase();
    match s.as_str() {
        "1" | "true" => Some(true),
        "0" | "false" => Some(false),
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
    fn parses_grouped_ungrouped_and_skips_invisible_satellites() {
        let grouped = r#"&lt;ZoneGroups&gt;&lt;ZoneGroup Coordinator="RINCON_A" ID="RINCON_A:1"&gt;
            &lt;ZoneGroupMember UUID="RINCON_A" Location="http://192.0.2.1:1400/xml/device_description.xml" ZoneName="Entryway"/&gt;
            &lt;ZoneGroupMember UUID="RINCON_B" Location="http://192.0.2.2:1400/xml/device_description.xml" ZoneName="Surround"/&gt;
            &lt;ZoneGroupMember UUID="RINCON_C" Location="http://192.0.2.3:1400/xml/device_description.xml" ZoneName="Play"/&gt;
            &lt;/ZoneGroup&gt;&lt;/ZoneGroups&gt;"#;
        assert_eq!(
            parse_coordinators(grouped),
            vec![Coordinator {
                name: "Entryway".to_owned(),
                origin: "http://192.0.2.1:1400".to_owned()
            }]
        );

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
    fn parses_plain_and_json_payloads() {
        assert_eq!(parse_delta("+2"), Some(2));
        assert_eq!(parse_delta("-3\n"), Some(-3));
        assert_eq!(parse_delta(r#"{"delta": -4}"#), Some(-4));
        assert_eq!(parse_delta("nope"), None);
        assert_eq!(parse_mute("1"), Some(true));
        assert_eq!(parse_mute("0"), Some(false));
        assert_eq!(parse_mute(r#"{"muted":true}"#), Some(true));
        assert_eq!(parse_mute("wat"), None);
    }
}
