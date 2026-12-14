# notes

## deploy (`orthoplay.nyoom.engineering`)

1. push to `main` — `.github/workflows/ci.yml` fetches upstream assets, runs `clippy`, `cargo test`, `diff`, `verify`, and force-pushes `dist/` (w/ `CNAME`, `.nojekyll`, `_headers`) to `gh-pages`
2. enable github pages on `gh-pages` (leave *enforce https* off) or point cloudflare pages at `gh-pages`
3. in cloudflare dns for `nyoom.engineering`, point `CNAME` `orthoplay` -> `<owner>.github.io`
4. add a cloudflare configuration rule disabling *always use https* for `orthoplay.nyoom.engineering` so browsers connect over `http://` -> `ws://<speaker-ip>/ws` without mixed-content blocking

## od-11 hardware / firmware re notes

- stock firmware inspected: `http://teenage.engineering/_software/od11/1.1.0/root-ov4h4arg1c6e-1.1.0.bin` (`16,018,260` bytes, `FCC ID: Z23007A`)
- container layout:
  - bytes `0..65`: ascii header (`33f4c3fd6584a2e348de5534ddd50e90` md5 of `data[65:]`, uncompressed size `39583744`, payload size `16018195`, partition byte `'6'`)
  - bytes `65..`: rfc 4880 openpgp binary message — tag 1 pkesk (rsa-2048 encrypted session key, keyid `676271f29ab5ce2b`) + tag 18 seipd
- observed unit (`OD-11.local`, `_od11._tcp.local.`):
  - fw `1.1.0-c4c794b`, ws protocol `0.4` at `ws://<ip>/ws`, `http://<ip>/OD-11.png` (19x19 png used by `ODScanner`)
  - ws dsp/hw surface: `group_eq_{bass,mid,treble}_boost`, `group_set_max_volume`, `group_enter_standby`, `speaker_set_sleep_enable`, `dev_get_status`, `dev_get_speaker_info`
  - stock firmware emits malformed json on `speaker_software_update` (`"status","downloading"` comma instead of colon, patched in upstream js)
