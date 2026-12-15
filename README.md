# orthoplay

orthoplay patcher for http://orthoplay.nyoom.engineering

Build a static site in `dist/` from the pinned Orthoplay bundle. Edit the JavaScript and CSS in `src/web/` and the upstream match rules in `src/patches.rs`. Rust embeds the patches at compile time.

## changes

- strips sentry/raven, fast.fonts.net, dead te cloud auth/bars/check.js/online.js
- prev/next works w/ spotify, airplay etc.
- suppresses cookie spacer & fixes 1px top header bleed
- wires `navigator.mediaSession` (media keys / control center) & dynamic tab title
- restores keyboard shortcuts & fixes orthoremote bugs
- fixes connectivity/crash bugs, web disconnect retry bar, & deprecated css (`width:intrinsic`/`instrinsic`)
- back buttons on install screens + `Esc` navigation
- top-right two squares: toggle fit/full view on desktop (`Shift`-click or mobile tap toggles mute w/ smooth OD-11 fade; left red when muted, right spotify green on spotify connect or KO-II orange `#ff5000` when synced w/ sonos)
- tap volume readout to toggle OD-11 only vs OD-11 + all Sonos rooms in sync (`+all`, per-player `RenderingControl` via `orthoplay bridge` LAN relay) w/ corner `sync` toggle (KO-II orange `#ff5000` when active) to lock exact matched levels vs restore & scale the prior per-room split
- iOS PWA support: safe-area insets + `manifest.webmanifest`, realtime touch volume wheel, vertical scroll off speaker section, lobby `connect by ip`
- exposes `wifi quality`, `auto sleep`, `max volume`, `standby`, `svn_rev`, and KO-II orange Sonos `loudness` & `trueplay` toggles in speaker info
- adds `connect by ip` in info menu & persists last ip in `localStorage`

## keybindings

- `Space` — play / stop
- `←` / `→` — prev / next (±15s on spotify episodes)
- `↑` / `↓` — volume ±2 (`Shift` for ±1)
- `M` — mute toggle
- `1` / `2` / `3` — bass / mid / treble eq
- `F` — toggle fit / full view
- `S` — toggle input source drawer
- `C` — toggle colorwheel drawer
- `Esc` — close drawer/menu or navigate back (install → lobby → player)

## development

```bash
cargo run --release -- fetch
cargo run --release -- diff
cargo test --release
cargo run --release -- verify
cargo run --release -- serve
```

Open `http://127.0.0.1:8080/` to discover `OD-11.local`, or add `?ip=192.168.1.50` to connect directly. For static output only, run `cargo run --release -- build`.

Use `fetch` to populate `upstream/` and `diff` to inspect patch boundaries. With the assets cached, you can build and verify offline. For `verify`, install Node.js or use the JavaScriptCore shell on macOS. The runtime tests in `tests/verify_patched_app.js` exercise the built bundle with simulated speakers.

For a loopback test of the release bridge with two simulated Sonos rooms, run `node --test tests/bridge.cjs` with Node.js 22 or later.

## Sonos bridge

In a second terminal on the same trusted LAN as the speakers, run:

```bash
cargo run --release -- bridge --bind 0.0.0.0:8089
```

If multicast discovery is unavailable, append `--sonos 192.168.1.60` with the address of one Sonos player. Open `http://127.0.0.1:8080/?sonos=192.168.1.10:8089` with the **bridge host's** address, or tap the volume readout and enter it when prompted. The bridge accepts cross-origin requests without authentication. Restrict access to trusted clients.

Tap the volume readout for `+all`, then `sync` to match levels or restore the room split. The split is kept in memory until you restart the bridge. Volume and mute requests acknowledge queueing. Lock and unlock wait for speaker responses and can partially apply if a room stops responding.
