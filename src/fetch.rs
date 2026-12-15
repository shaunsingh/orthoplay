use crate::manifest;
use crate::{read_optional, write, write_if_changed};
use rayon::prelude::{IntoParallelRefIterator, ParallelIterator};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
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
        return Err(format!(
            "sha256 mismatch for {name}: expected {expected}, got {actual}"
        ));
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
    let cache = Cache::new(upstream, force);
    let sources = cache.sources()?;
    cache.sync_assets(&sources, None)
}

pub fn validate_html_head(html: &str) -> Result<(), String> {
    verified_head(html).map(drop)
}

pub(crate) fn verified_head(html: &str) -> Result<&str, String> {
    let (head, boot) = html
        .split_once(manifest::HTML_BOOT_MARKER)
        .ok_or("index.html missing expected boot script marker")?;
    let actual = sha256_hex(head.as_bytes());
    if actual != manifest::UPSTREAM_HTML_HEAD_SHA256 {
        return Err(format!(
            "index.html static prefix sha256 mismatch: expected {}, got {actual}",
            manifest::UPSTREAM_HTML_HEAD_SHA256
        ));
    }
    if !matches!(
        boot.split_once("</script>"),
        Some((_, manifest::HTML_SUFFIX))
    ) {
        return Err("unexpected index.html boot script ending or suffix".into());
    }
    Ok(head)
}

pub(crate) struct Sources {
    pub head: String,
    pub js: String,
    pub css: String,
}

pub(crate) struct Cache<'a> {
    root: &'a Path,
    force: bool,
    agent: ureq::Agent,
}

impl<'a> Cache<'a> {
    pub fn new(root: &'a Path, force: bool) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .new_agent();
        Self { root, force, agent }
    }

    pub fn sources(&self) -> Result<Sources, String> {
        let text =
            |rel: &str| String::from_utf8(self.load(rel)?).map_err(|e| format!("utf8 {rel}: {e}"));
        Ok(Sources {
            head: text("index.html")?,
            js: text(&format!("assets/{}", manifest::UPSTREAM_JS_NAME))?,
            css: text(&format!("assets/{}", manifest::UPSTREAM_CSS_NAME))?,
        })
    }

    // Follow only references rooted in the pinned HTML and CSS, never the cache tree.
    pub fn sync_assets(&self, sources: &Sources, dist: Option<&Path>) -> Result<usize, String> {
        let mut refs = BTreeSet::new();
        collect_asset_refs(&sources.head, &mut refs);
        collect_asset_refs(&sources.css, &mut refs);
        for name in [manifest::UPSTREAM_JS_NAME, manifest::UPSTREAM_CSS_NAME] {
            refs.remove(&format!("/assets/{name}"));
        }
        refs.par_iter().try_for_each(|url| {
            let rel = &url[1..];
            let bytes = self.load(rel)?;
            if let Some(dir) = dist {
                write_if_changed(&dir.join(rel), &bytes)?;
            }
            Ok::<_, String>(())
        })?;
        Ok(refs.len() + 2)
    }

    fn load(&self, rel: &str) -> Result<Vec<u8>, String> {
        let path = self.root.join(rel);
        let (mut bytes, save) = match read_optional(&path)? {
            Some(bytes) if !self.force => (bytes, false),
            cached => {
                let route = if rel == "index.html" { "" } else { rel };
                let bytes = get_bytes(
                    &self.agent,
                    &format!("{}/{route}", manifest::UPSTREAM_ORIGIN),
                )?;
                let changed = cached.as_ref() != Some(&bytes);
                (bytes, changed)
            }
        };
        let len = if rel == "index.html" {
            let html = std::str::from_utf8(&bytes).map_err(|e| format!("utf8 {rel}: {e}"))?;
            verified_head(html)?.len()
        } else {
            verify_sha256(rel, &bytes)?;
            bytes.len()
        };
        if save {
            write(&path, &bytes)?;
        }
        bytes.truncate(len);
        Ok(bytes)
    }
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
