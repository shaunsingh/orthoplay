use clap::{Parser, Subcommand};
use orthoplay::{bridge, fetch, manifest, patch, patches, serve, verify};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;

#[derive(Parser)]
#[command(name = "orthoplay", about = "patcher for orthoplay.nyoom.engineering")]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// fetch and verify raw upstream assets from orthoplay.com
    Fetch {
        #[arg(long)]
        force: bool,
    },
    /// build patched dist/
    Build,
    /// run static invariants, asset closure, and js runtime checks
    Verify,
    /// list all patch spans and byte deltas
    Diff,
    /// build and serve dist/ locally
    Serve {
        #[arg(long, default_value = "127.0.0.1:8080")]
        bind: String,
    },
    /// run local cors relay for synced sonos group volume/mute
    Bridge {
        #[arg(long, default_value = "0.0.0.0:8089")]
        bind: String,
        #[arg(long)]
        sonos: Option<String>,
    },
}

fn main() {
    let cli = Cli::parse();
    let root = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let upstream = root.join("upstream");
    let dist = root.join("dist");
    let js_tests = root.join("tests/verify_patched_app.js");

    let res = match cli.cmd.unwrap_or(Cmd::Build) {
        Cmd::Fetch { force } => fetch::fetch_upstream(&upstream, force).map(|n| {
            println!("fetched & verified {n} assets from {}", manifest::UPSTREAM_ORIGIN);
        }),
        Cmd::Build => orthoplay::build_site(&upstream, &dist).map(|rep| {
            println!(
                "built {} in {}.{:02} ms ({} js, {} css spans; {} assets)",
                manifest::SITE_DOMAIN,
                rep.elapsed_us / 1000,
                (rep.elapsed_us % 1000) / 10,
                rep.js_spans,
                rep.css_spans,
                rep.assets_synced,
            );
            println!("  js   {} ({} B)", &rep.js_sha256[..16], rep.js_bytes);
            println!("  css  {} ({} B)", &rep.css_sha256[..16], rep.css_bytes);
            println!("  html {}", &rep.html_sha256[..16]);
        }),
        Cmd::Verify => verify::verify_site(&upstream, &dist, &js_tests).map(|sum| {
            println!(
                "verified {} ({} assets, runtime={})",
                manifest::SITE_DOMAIN,
                sum.asset_refs_checked,
                sum.runtime_engine
            );
            for line in sum.runtime_lines {
                println!("  {line}");
            }
        }),
        Cmd::Diff => print_patch_table(&upstream),
        Cmd::Serve { bind } => orthoplay::build_site(&upstream, &dist)
            .and_then(|_| serve::serve_dir(&bind, &dist).map_err(|e| format!("serve: {e}"))),
        Cmd::Bridge { bind, sonos } => {
            bridge::serve_bridge(&bind, sonos).map_err(|e| format!("bridge: {e}"))
        }
    };

    if let Err(e) = res {
        eprintln!("error: {e}");
        process::exit(1);
    }
}

fn print_patch_table(upstream: &Path) -> Result<(), String> {
    let js_path = upstream.join("assets").join(manifest::UPSTREAM_JS_NAME);
    let css_path = upstream.join("assets").join(manifest::UPSTREAM_CSS_NAME);
    if !js_path.is_file() || !css_path.is_file() {
        fetch::fetch_upstream(upstream, false)?;
    }

    for (label, path, list) in [
        ("JS", js_path, patches::JS_PATCHES),
        ("CSS", css_path, patches::CSS_PATCHES),
    ] {
        let src = fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let res = patch::apply_all(&src, list).map_err(|e| e.to_string())?;
        println!(
            "=== {label} ({} spans, delta {:+} B) ===",
            res.spans.len(),
            res.delta_bytes
        );
        for p in list {
            let count = res.spans.iter().filter(|s| s.patch_id == p.id).count();
            println!("  [{count}x] {:38} {}", p.id, p.rationale);
        }
    }
    println!("=== HTML (1 dynamic boot block) ===");
    println!("  [1x] {:38} stub Raven, seed speakers_list from localStorage", "html_boot_script");
    Ok(())
}
