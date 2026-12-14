pub const SITE_DOMAIN: &str = "orthoplay.nyoom.engineering";
pub const UPSTREAM_ORIGIN: &str = "http://www.orthoplay.com";

// sprockets embeds the file's exact sha256 in the filename (verified 30/30)
pub const UPSTREAM_JS_NAME: &str =
    "application-4afd4304c49d7af412f3214ba089b9ad9d2af1a9b77c5601966f9e94d296b148.js";
pub const UPSTREAM_CSS_NAME: &str =
    "application-2aa9c4dc45ff336b7c87b9b8e674e17aa06c3e5a1336639d757c6ca6f3bd8ec6.css";

// index.html injects per-visitor remote_ip/speakers_list after <body id="body">, so pin only the static prefix
pub const HTML_BOOT_MARKER: &str = "<script>\n  Raven.config(";
pub const UPSTREAM_HTML_HEAD_SHA256: &str =
    "edeba1554d8920318997ba70aae927265e2cdc26dba6702b2f4a28dc0f1ce56c";

pub fn filename_sha256(name: &str) -> Option<&str> {
    let stem = name.rsplit_once('.')?.0;
    let hash = stem.rsplit_once('-')?.1;
    (hash.len() == 64 && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        .then_some(hash)
}
