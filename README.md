# orthoplay

orthoplay patcher for http://orthoplay.nyoom.engineering

`orthoplay fetch` fetches assets from upstream orthoplay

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
cargo run --release -- build
cargo run --release -- diff
cargo run --release -- verify
cargo run --release -- serve --bind 127.0.0.1:8080
cargo run --release -- bridge --bind 0.0.0.0:8089
```

open `http://127.0.0.1:8080/` (auto-discovers `OD-11.local` or pass `?ip=<speaker-ip>`)
