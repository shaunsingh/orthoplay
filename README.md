# orthoplay

orthoplay patcher for http://orthoplay.nyoom.engineering

`orthoplay fetch` fetches assets from upstream orthoplay

## changes

- strips sentry/raven, fast.fonts.net, check.js etc.
- prev/next works w/ spotify, airplay etc.
- suppresses cookie spacer & fixes 1px top header bleed
- restores keyboard shortcuts & fixes orthoremote bugs
- fixes connectivity/crash bugs & deprecated css (`width:intrinsic`/`instrinsic`)
- back buttons on install screens + `Esc` navigation
- top-right two squares: toggle fit-to-screen / full-width view (left square red when muted, right square spotify green on spotify connect)
- iOS PWA support: auto-enters player on connect, safe-area insets + `manifest.webmanifest`, realtime touch volume wheel, vertical scroll off speaker section
- exposes `wifi quality`, `auto sleep`, `max volume`, `standby`, and `svn_rev` in speaker info
- adds `connect by ip` in info menu & persists last ip in `localStorage`

## keybindings

- `Space` — play / stop
- `←` / `→` — prev / next (±15s on spotify episodes)
- `↑` / `↓` — volume ±2 (`Shift` for ±1)
- `M` — mute toggle
- `1` / `2` / `3` — bass / mid / treble eq
- `Esc` — back (install → lobby → player) or close info menu

## development

```bash
cargo run --release -- fetch
cargo run --release -- build
cargo run --release -- diff
cargo run --release -- verify
cargo run --release -- serve --bind 127.0.0.1:8080
```

open `http://127.0.0.1:8080/` (auto-discovers `OD-11.local` or pass `?ip=<speaker-ip>`)
