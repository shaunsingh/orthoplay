# notes

## deploy (`orthoplay.nyoom.engineering`)

1. push to `main` — `.github/workflows/ci.yml` fetches upstream assets, runs `clippy`, `cargo test`, `diff`, `verify`, and force-pushes `dist/` (w/ `CNAME`, `.nojekyll`, `manifest.webmanifest`) to `gh-pages`
2. enable github pages on `gh-pages` (leave *enforce https* off)
3. in cloudflare dns for `nyoom.engineering`, point `CNAME` `orthoplay` -> `<owner>.github.io` (`proxied: true`)
4. set zone *always use https* off and configure 3 page rules (highest prio first):
   - prio 3: `https://orthoplay.nyoom.engineering/*` -> `302` forwarding url to `http://orthoplay.nyoom.engineering/$1` (matches `www.orthoplay.com`; prevents safari/ios automatic https upgrade from trapping browsers on mixed-content `https://`)
   - prio 2: `http://orthoplay.nyoom.engineering/*` -> `cache_everything`, `edge_cache_ttl: 2592000`, `browser_cache_ttl: 300`, `rocket_loader: off`, `automatic_https_rewrites: off`
   - prio 1: `http://*.nyoom.engineering/*` -> `always_use_https` (keeps other subdomains on https)

## od-11 hardware / firmware re notes

- stock firmware inspected: `http://teenage.engineering/_software/od11/1.1.0/root-ov4h4arg1c6e-1.1.0.bin` (`16,018,260` bytes, `FCC ID: Z23007A`)
- container layout:
  - bytes `0..65`: ascii header (`33f4c3fd6584a2e348de5534ddd50e90` md5 of `data[65:]`, uncompressed size `39583744`, payload size `16018195`, partition byte `'6'`)
  - bytes `65..`: rfc 4880 openpgp binary message — tag 1 pkesk (rsa-2048 encrypted session key, keyid `676271f29ab5ce2b`) + tag 18 seipd
- observed unit (`OD-11.local`, `_od11._tcp.local.`):
  - fw `1.1.0-c4c794b`, ws protocol `0.4` at `ws://<ip>/ws`, `http://<ip>/OD-11.png` (19x19 png used by `ODScanner`)
  - ws dsp/hw surface: `group_eq_{bass,mid,treble}_boost`, `group_set_max_volume`, `group_enter_standby`, `speaker_set_sleep_enable`, `dev_get_status`, `dev_get_speaker_info`
  - stock firmware emits malformed json on `speaker_software_update` (`"status","downloading"` comma instead of colon, patched in upstream js)
