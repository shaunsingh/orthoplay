use crate::{fetch, manifest};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

const MACOS_JSC: &str =
    "/System/Library/Frameworks/JavaScriptCore.framework/Versions/A/Helpers/jsc";

#[derive(Debug, Clone)]
pub struct VerifySummary {
    pub asset_refs_checked: usize,
    pub runtime_engine: String,
    pub runtime_lines: Vec<String>,
}

pub fn verify_site(
    upstream: &Path,
    dist: &Path,
    js_test_path: &Path,
) -> Result<VerifySummary, String> {
    let report = crate::build_site(upstream, dist)?;

    let html = fs::read_to_string(dist.join("index.html")).map_err(|e| e.to_string())?;
    let js_path = dist.join("assets").join(&report.js_file);
    let css_path = dist.join("assets").join(&report.css_file);
    let js = fs::read_to_string(&js_path).map_err(|e| e.to_string())?;
    let css = fs::read_to_string(&css_path).map_err(|e| e.to_string())?;
    let cname = fs::read_to_string(dist.join("CNAME")).map_err(|e| e.to_string())?;

    let checks: [(&str, bool); 24] = [
        ("sentry stripped", !html.contains("sentry.io")),
        ("html points to versioned js", html.contains(&report.js_url)),
        ("html points to versioned css", html.contains(&report.css_url)),
        ("ios pwa meta & manifest", html.contains("viewport-fit=cover") && html.contains("manifest.webmanifest") && dist.join("manifest.webmanifest").is_file()),
        ("fast.fonts.net stripped", !js.contains("fast.fonts.net")),
        ("orthoplay.com/check.js stripped", !js.contains("orthoplay.com/check.js")),
        ("orthoplay.com/online.js stripped", !js.contains("orthoplay.com/online.js")),
        ("dead te-id login screens dropped from lobby", !js.contains("new Orthoplay.Lobby.First.Login") && !js.contains("new Orthoplay.Lobby.CreateTeId")),
        ("player exposes widget refs & media session", js.contains("this.play=new Orthoplay.Player.Play") && js.contains("navigator.mediaSession")),
        ("key manager guards modifier keys", js.contains("if(t.metaKey||t.ctrlKey||t.altKey)return")),
        ("vol-number sonos sync toggle & optimistic mute", js.contains("window.orthoplay_sonos=") && js.contains("this.toggleMute=mToggle")),
        ("mobile corner mute hitbox & interacting knob transition", css.contains("min-width:116px;padding-left:44px") && css.contains("div.player div.player-volume.interacting #knob{transition:none}")),
        ("no scroll-wheel volume listener", !js.contains(r#"addEventListener("wheel""#)),
        ("state[i] ref error removed", !js.contains("state[i]")),
        ("cookie spacer suppressed", !js.contains(r#"dispatchEvent("show-cookie-bar",!0)"#)),
        ("lobby found_fast & click passthrough", js.contains("this.found_fast=!!t&&") && css.contains(".win div.lobby-container div.sub{pointer-events:none}")),
        ("header 1px bleed & safe-area patched", css.contains("top:-2px;left:0;padding-top:calc(env(safe-area-inset-top, 0px) + 2px);background-color:#1a1a1a")),
        ("fit view & status squares css", css.contains("body.fit-view div.player .area-orthoremote{height:var(--deck-h)}") && css.contains(".view-icon.muted svg #rect1{fill:#e53935}") && css.contains(".view-icon.spotify svg #rect2{fill:#1db954}") && css.contains(".view-icon.sync svg #rect2{fill:#ff5000}") && css.contains("div.row.sonos-row .link{color:#ff5000}")),
        ("groups pan-y vertical scroll", css.contains("div.groups{position:relative;overflow:hidden;margin:0;padding:0;background:#cccccc;clear:both;touch-action:pan-y}")),
        ("wheel touch-action none", css.contains("div.player .area-orthoremote svg #wheel{touch-action:none}")),
        ("no width:intrinsic", !css.contains("width:intrinsic")),
        ("no width:instrinsic", !css.contains("width:instrinsic")),
        ("no -moz-max-content", !css.contains("-moz-max-content")),
        ("CNAME matches domain", cname.trim() == manifest::SITE_DOMAIN),
    ];
    for (desc, ok) in checks {
        if !ok {
            return Err(format!("invariant failed: {desc}"));
        }
    }

    let mut refs = BTreeSet::new();
    fetch::collect_asset_refs(&html, &mut refs);
    fetch::collect_asset_refs(&css, &mut refs);
    if refs.len() < 25 {
        return Err(format!("expected >= 25 assets, found {}", refs.len()));
    }
    for rel in &refs {
        let full = dist.join(rel.trim_start_matches('/'));
        let meta =
            fs::metadata(&full).map_err(|_| format!("missing asset in dist/: {rel}"))?;
        if !meta.is_file() || meta.len() == 0 {
            return Err(format!("empty asset in dist/: {rel}"));
        }
    }

    let (engine, stdout) = run_js_harness(js_test_path, &js_path)?;
    let runtime_lines = stdout
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(ToOwned::to_owned)
        .collect();

    Ok(VerifySummary {
        asset_refs_checked: refs.len(),
        runtime_engine: engine,
        runtime_lines,
    })
}

fn run_js_harness(test_file: &Path, dist_js: &Path) -> Result<(String, String), String> {
    if Path::new(MACOS_JSC).exists() {
        let out = Command::new(MACOS_JSC)
            .arg(test_file)
            .arg("--")
            .arg(dist_js)
            .output()
            .map_err(|e| format!("spawn jsc: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "jsc failed:\n{}\n{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        return Ok((
            "JavaScriptCore".to_owned(),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        ));
    }

    // linux ci uses node; isolate in vm context so lodash doesn't see node's module/exports
    let wrapper = "const fs=require('fs'),vm=require('vm'),a=process.argv.slice(1);const c=vm.createContext({print:console.log,arguments:a.slice(1),load:p=>vm.runInContext(fs.readFileSync(p,'utf8'),c,{filename:p})});vm.runInContext(fs.readFileSync(a[0],'utf8'),c,{filename:a[0]});";
    let out = Command::new("node")
        .arg("-e")
        .arg(wrapper)
        .arg(test_file)
        .arg(dist_js)
        .output()
        .map_err(|e| format!("spawn node: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "node failed:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok((
        "Node.js".to_owned(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}
