pub mod bridge;
pub mod fetch;
pub mod manifest;
pub mod patch;
pub mod patches;
pub mod serve;
pub mod verify;

use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct BuildReport {
    pub js_file: String,
    pub css_file: String,
    pub js_url: String,
    pub css_url: String,
    pub js_sha256: String,
    pub css_sha256: String,
    pub html_sha256: String,
    pub js_spans: usize,
    pub css_spans: usize,
    pub assets_synced: usize,
    pub js_bytes: usize,
    pub css_bytes: usize,
    pub elapsed_us: u128,
}

pub fn preview(upstream: &Path) -> Result<(patch::PatchResult, patch::PatchResult), String> {
    patch_bundles(&fetch::Cache::new(upstream, false).sources()?)
}

fn patch_bundles(
    sources: &fetch::Sources,
) -> Result<(patch::PatchResult, patch::PatchResult), String> {
    let js =
        patch::apply_all(&sources.js, patches::JS_PATCHES).map_err(|e| format!("js patch: {e}"))?;
    let css = patch::apply_all(&sources.css, patches::CSS_PATCHES)
        .map_err(|e| format!("css patch: {e}"))?;
    Ok((js, css))
}

pub fn build_site(upstream: &Path, dist: &Path) -> Result<BuildReport, String> {
    let t0 = std::time::Instant::now();

    let cache = fetch::Cache::new(upstream, false);
    let sources = cache.sources()?;
    let (patched_js, patched_css) = patch_bundles(&sources)?;

    // stable filenames w/ ?v=<hash> bust cache instantly while cached index.html never 404s across deploys
    let js_sha256 = fetch::sha256_hex(patched_js.output.as_bytes());
    let css_sha256 = fetch::sha256_hex(patched_css.output.as_bytes());
    let js_file = "application.js".to_owned();
    let css_file = "application.css".to_owned();
    let js_url = format!("{js_file}?v={}", &js_sha256[..12]);
    let css_url = format!("{css_file}?v={}", &css_sha256[..12]);
    let patched_html = render_html(&sources.head, &js_url, &css_url);

    let assets_synced = cache.sync_assets(&sources, Some(dist))?;
    let assets = dist.join("assets");
    write_if_changed(&assets.join(&js_file), patched_js.output.as_bytes())?;
    write_if_changed(&assets.join(&css_file), patched_css.output.as_bytes())?;
    write_if_changed(
        &dist.join("manifest.webmanifest"),
        patches::WEB_MANIFEST.as_bytes(),
    )?;
    write_if_changed(&dist.join(".nojekyll"), b"")?;
    write_if_changed(
        &dist.join("CNAME"),
        format!("{}\n", manifest::SITE_DOMAIN).as_bytes(),
    )?;
    write_if_changed(&dist.join("index.html"), patched_html.as_bytes())?;

    Ok(BuildReport {
        js_file,
        css_file,
        js_url,
        css_url,
        js_sha256,
        css_sha256,
        html_sha256: fetch::sha256_hex(patched_html.as_bytes()),
        js_spans: patched_js.spans.len(),
        css_spans: patched_css.spans.len(),
        assets_synced,
        js_bytes: patched_js.output.len(),
        css_bytes: patched_css.output.len(),
        elapsed_us: t0.elapsed().as_micros(),
    })
}

pub fn patch_html(raw_html: &str, js_file: &str, css_file: &str) -> Result<String, String> {
    Ok(render_html(
        fetch::verified_head(raw_html)?,
        js_file,
        css_file,
    ))
}

fn render_html(head: &str, js_file: &str, css_file: &str) -> String {
    let mut head = head
        .replacen(
            r#"<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=0" />"#,
            r#"<meta name="viewport" content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=0, viewport-fit=cover" />"#,
            1,
        )
        .replacen(
            r#"<meta name="apple-mobile-web-app-status-bar-style" content="black" />"#,
            "<meta name=\"apple-mobile-web-app-status-bar-style\" content=\"black-translucent\" />\n    <meta name=\"theme-color\" content=\"#1a1a1a\" />\n    <link rel=\"manifest\" href=\"/manifest.webmanifest\" />",
            1,
        )
        .replacen(
            r#"<meta name="apple-mobile-web-app-title" content="" />"#,
            r#"<meta name="apple-mobile-web-app-title" content="orthoplay" />"#,
            1,
        )
        .replacen(manifest::UPSTREAM_JS_NAME, js_file, 1)
        .replacen(manifest::UPSTREAM_CSS_NAME, css_file, 1);

    head.push_str(patches::HTML_BOOT_SCRIPT);
    head.push_str(manifest::HTML_SUFFIX);
    head
}

fn read_optional(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("read {}: {e}", path.display())),
    }
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if read_optional(path)?.as_deref() != Some(bytes) {
        write(path, bytes)?;
    }
    Ok(())
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
    }
    fs::write(path, bytes).map_err(|e| format!("write {}: {e}", path.display()))
}
