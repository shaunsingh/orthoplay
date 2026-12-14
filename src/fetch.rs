use crate::manifest;
use rayon::prelude::{IntoParallelRefIterator, ParallelIterator};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::time::Duration;

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

pub fn verify_sha256(name: &str, bytes: &[u8]) -> Result<(), String> {
    let expected = manifest::filename_sha256(name)
        .ok_or_else(|| format!("asset lacks sha256 fingerprint: {name}"))?;
    let actual = sha256_hex(bytes);
    if actual != expected {
        return Err(format!("sha256 mismatch for {name}: expected {expected}, got {actual}"));
    }
    Ok(())
}

pub fn collect_asset_refs(src: &str, out: &mut BTreeSet<String>) {
    for (start, _) in src.match_indices("/assets/") {
        let tail = &src[start..];
        let end = tail
            .find(['?', '#', '"', '\'', ')', ' ', '\t', '\r', '\n'])
            .unwrap_or(tail.len());
        out.insert(tail[..end].to_owned());
    }
}

pub fn fetch_upstream(upstream: &Path, force: bool) -> Result<usize, String> {
    fs::create_dir_all(upstream.join("assets")).map_err(|e| format!("mkdir upstream: {e}"))?;

    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .new_agent();

    let html_path = upstream.join("index.html");
    let html = if !force && html_path.is_file() {
        let text =
            fs::read_to_string(&html_path).map_err(|e| format!("read cached index.html: {e}"))?;
        validate_html_head(&text)?;
        text
    } else {
        let raw = get_bytes(&agent, &format!("{}/", manifest::UPSTREAM_ORIGIN))?;
        let text = String::from_utf8(raw).map_err(|e| format!("index.html utf8: {e}"))?;
        validate_html_head(&text)?;
        fs::write(&html_path, text.as_bytes()).map_err(|e| format!("write index.html: {e}"))?;
        text
    };

    // css must land first so we can scrape its font/img refs
    let css_rel = format!("/assets/{}", manifest::UPSTREAM_CSS_NAME);
    fetch_verified_asset(&agent, upstream, &css_rel, force)?;
    let css = fs::read_to_string(upstream.join("assets").join(manifest::UPSTREAM_CSS_NAME))
        .map_err(|e| format!("read css: {e}"))?;

    let mut refs = BTreeSet::new();
    collect_asset_refs(&html, &mut refs);
    collect_asset_refs(&css, &mut refs);
    refs.insert(format!("/assets/{}", manifest::UPSTREAM_JS_NAME));
    refs.remove(&css_rel);

    let remaining: Vec<String> = refs.into_iter().collect();
    remaining
        .par_iter()
        .try_for_each(|rel| fetch_verified_asset(&agent, upstream, rel, force))?;

    Ok(remaining.len() + 1)
}

pub fn validate_html_head(html: &str) -> Result<(), String> {
    let idx = html
        .find(manifest::HTML_BOOT_MARKER)
        .ok_or("index.html missing expected boot script marker")?;
    let actual = sha256_hex(&html.as_bytes()[..idx]);
    if actual != manifest::UPSTREAM_HTML_HEAD_SHA256 {
        return Err(format!(
            "index.html static prefix sha256 mismatch: expected {}, got {actual}",
            manifest::UPSTREAM_HTML_HEAD_SHA256
        ));
    }
    Ok(())
}

fn fetch_verified_asset(
    agent: &ureq::Agent,
    upstream: &Path,
    rel_url: &str,
    force: bool,
) -> Result<(), String> {
    let rel = rel_url.trim_start_matches('/');
    let dest = upstream.join(rel);
    let fname = dest
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("bad asset path: {rel_url}"))?;

    if !force
        && dest.is_file()
        && let Ok(existing) = fs::read(&dest)
        && verify_sha256(fname, &existing).is_ok()
    {
        return Ok(());
    }

    let url = format!("{}{rel_url}", manifest::UPSTREAM_ORIGIN);
    let bytes = get_bytes(agent, &url)?;
    verify_sha256(fname, &bytes)?;
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    fs::write(&dest, &bytes).map_err(|e| format!("write {}: {e}", dest.display()))
}

fn get_bytes(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>, String> {
    agent
        .get(url)
        .call()
        .map_err(|e| format!("GET {url}: {e}"))?
        .into_body()
        .with_config()
        .limit(16 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| format!("read {url}: {e}"))
}
