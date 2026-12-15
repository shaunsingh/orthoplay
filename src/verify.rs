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

    let checks: &[(&str, bool)] = &[
        ("sentry stripped", !html.contains("sentry.io")),
        ("html points to versioned js", html.contains(&report.js_url)),
        (
            "html points to versioned css",
            html.contains(&report.css_url),
        ),
        (
            "ios pwa meta & manifest",
            html.contains("viewport-fit=cover") && html.contains("manifest.webmanifest"),
        ),
        ("fast.fonts.net stripped", !js.contains("fast.fonts.net")),
        (
            "orthoplay.com/check.js stripped",
            !js.contains("orthoplay.com/check.js"),
        ),
        (
            "orthoplay.com/online.js stripped",
            !js.contains("orthoplay.com/online.js"),
        ),
        ("no width:intrinsic", !css.contains("width:intrinsic")),
        ("no width:instrinsic", !css.contains("width:instrinsic")),
        ("no -moz-max-content", !css.contains("-moz-max-content")),
        (
            "CNAME matches domain",
            cname.trim() == manifest::SITE_DOMAIN,
        ),
    ];
    for (desc, ok) in checks {
        if !ok {
            return Err(format!("invariant failed: {desc}"));
        }
    }

    let mut refs = BTreeSet::new();
    fetch::collect_asset_refs(&html, &mut refs);
    fetch::collect_asset_refs(&css, &mut refs);
    let manifest =
        fs::read_to_string(dist.join("manifest.webmanifest")).map_err(|e| e.to_string())?;
    fetch::collect_asset_refs(&manifest, &mut refs);
    for rel in &refs {
        let full = dist.join(rel.trim_start_matches('/'));
        let meta = fs::metadata(&full).map_err(|_| format!("missing asset in dist/: {rel}"))?;
        if !meta.is_file() || meta.len() == 0 {
            return Err(format!("empty asset in dist/: {rel}"));
        }
    }

    let (engine, stdout) = run_js_harness(js_test_path, &js_path)?;
    if !stdout
        .lines()
        .any(|line| line == "ALL PATCHED ORTHOPLAY VERIFICATION TESTS PASSED!")
    {
        return Err(format!(
            "{engine} did not complete the runtime checks:\n{stdout}"
        ));
    }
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
    let (engine, mut cmd) = if Path::new(MACOS_JSC).exists() {
        let mut c = Command::new(MACOS_JSC);
        c.arg(test_file).arg("--").arg(dist_js);
        ("JavaScriptCore", c)
    } else {
        let mut c = Command::new("node");
        c.arg(test_file.with_file_name("node.cjs"))
            .arg(test_file)
            .arg(dist_js);
        ("Node.js", c)
    };
    let out = cmd.output().map_err(|e| format!("spawn {engine}: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "{engine} failed:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok((
        engine.to_owned(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}
