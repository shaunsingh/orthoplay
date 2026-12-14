pub mod bridge;
pub mod fetch;
pub mod manifest;
pub mod patch;
pub mod patches;
pub mod serve;
pub mod verify;

use rayon::prelude::{IntoParallelRefIterator, ParallelIterator};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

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

pub fn build_site(upstream: &Path, dist: &Path) -> Result<BuildReport, String> {
    let t0 = std::time::Instant::now();

    let js_path = upstream.join("assets").join(manifest::UPSTREAM_JS_NAME);
    let css_path = upstream.join("assets").join(manifest::UPSTREAM_CSS_NAME);
    let html_path = upstream.join("index.html");

    if !html_path.is_file() || !js_path.is_file() || !css_path.is_file() {
        fetch::fetch_upstream(upstream, false)?;
    }

    let raw_js = read_verified_asset(&js_path, manifest::UPSTREAM_JS_NAME)?;
    let raw_css = read_verified_asset(&css_path, manifest::UPSTREAM_CSS_NAME)?;
    let raw_html = fs::read_to_string(&html_path).map_err(|e| format!("read index.html: {e}"))?;
    fetch::validate_html_head(&raw_html)?;

    let patched_js =
        patch::apply_all(&raw_js, patches::JS_PATCHES).map_err(|e| format!("js patch: {e}"))?;
    let patched_css =
        patch::apply_all(&raw_css, patches::CSS_PATCHES).map_err(|e| format!("css patch: {e}"))?;

    // stable filenames w/ ?v=<hash> bust cache instantly while cached index.html never 404s across deploys
    let js_sha256 = fetch::sha256_hex(patched_js.output.as_bytes());
    let css_sha256 = fetch::sha256_hex(patched_css.output.as_bytes());
    let js_file = "application.js".to_owned();
    let css_file = "application.css".to_owned();
    let js_url = format!("{js_file}?v={}", &js_sha256[..12]);
    let css_url = format!("{css_file}?v={}", &css_sha256[..12]);
    let patched_html = patch_html(&raw_html, &js_url, &css_url)?;

    let dist_assets = dist.join("assets");
    fs::create_dir_all(&dist_assets).map_err(|e| format!("mkdir dist: {e}"))?;
    let assets_synced = sync_assets_tree(&upstream.join("assets"), &dist_assets)
        .map_err(|e| format!("sync assets: {e}"))?;
    prune_stale_bundles(&dist_assets, &js_file, &css_file)
        .map_err(|e| format!("prune stale bundles: {e}"))?;

    write_if_changed(&dist_assets.join(&js_file), patched_js.output.as_bytes())
        .map_err(|e| format!("write js: {e}"))?;
    write_if_changed(&dist_assets.join(&css_file), patched_css.output.as_bytes())
        .map_err(|e| format!("write css: {e}"))?;
    write_if_changed(&dist.join("index.html"), patched_html.as_bytes())
        .map_err(|e| format!("write html: {e}"))?;
    write_if_changed(
        &dist.join("manifest.webmanifest"),
        patches::WEB_MANIFEST.as_bytes(),
    )
    .map_err(|e| format!("write manifest: {e}"))?;
    write_if_changed(&dist.join(".nojekyll"), b"").map_err(|e| format!("write .nojekyll: {e}"))?;
    write_if_changed(
        &dist.join("CNAME"),
        format!("{}\n", manifest::SITE_DOMAIN).as_bytes(),
    )
    .map_err(|e| format!("write CNAME: {e}"))?;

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
    let start = raw_html
        .find(manifest::HTML_BOOT_MARKER)
        .ok_or("index.html missing boot script start")?;
    let close = "</script>";
    let rel_end = raw_html[start..]
        .find(close)
        .ok_or("index.html missing closing </script>")?;
    let end = start + rel_end + close.len();

    let head = raw_html[..start]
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

    let mut out = String::with_capacity(head.len() + patches::HTML_BOOT_SCRIPT.len() + raw_html.len() - end);
    out.push_str(&head);
    out.push_str(patches::HTML_BOOT_SCRIPT);
    out.push_str(&raw_html[end..]);
    Ok(out)
}

fn prune_stale_bundles(dir: &Path, keep_js: &str, keep_css: &str) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let is_bundle = name.starts_with("application-")
            && path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("js") || e.eq_ignore_ascii_case("css"));
        if is_bundle && name != keep_js && name != keep_css {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn read_verified_asset(path: &Path, filename: &str) -> Result<String, String> {
    let expected = manifest::filename_sha256(filename)
        .ok_or_else(|| format!("missing sha256 in filename: {filename}"))?;
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let actual = fetch::sha256_hex(&bytes);
    if actual != expected {
        return Err(format!(
            "sha256 mismatch for {}: expected {expected}, got {actual}",
            path.display()
        ));
    }
    String::from_utf8(bytes).map_err(|e| format!("utf8 {}: {e}", path.display()))
}

fn write_if_changed(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Ok(existing) = fs::read(path)
        && existing == bytes
    {
        return Ok(());
    }
    fs::write(path, bytes)
}

fn collect_static_pairs(
    src: &Path,
    dst: &Path,
    pairs: &mut Vec<(PathBuf, PathBuf)>,
) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let path = entry?.path();
        let Some(name) = path.file_name() else {
            continue;
        };
        if name == ".DS_Store" {
            continue;
        }
        let target = dst.join(name);
        if path.is_dir() {
            collect_static_pairs(&path, &target, pairs)?;
        } else {
            let fname = name.to_string_lossy();
            if fname != manifest::UPSTREAM_JS_NAME && fname != manifest::UPSTREAM_CSS_NAME {
                pairs.push((path, target));
            }
        }
    }
    Ok(())
}

fn sync_assets_tree(src: &Path, dst: &Path) -> io::Result<usize> {
    let mut pairs = Vec::new();
    collect_static_pairs(src, dst, &mut pairs)?;
    pairs.par_iter().try_for_each(|(from, to)| {
        // sprockets filenames embed sha256 so matching byte len guarantees identical content
        let same = matches!(
            (fs::metadata(from), fs::metadata(to)),
            (Ok(sm), Ok(dm)) if sm.len() == dm.len()
        );
        if !same {
            fs::copy(from, to)?;
        }
        Ok::<(), io::Error>(())
    })?;
    Ok(pairs.len() + 2)
}
