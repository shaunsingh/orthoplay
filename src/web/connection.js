function orthoplay_ls(key, value) {
  try {
    if (value === undefined) return localStorage.getItem(key) || "";
    if (value) localStorage.setItem(key, value);
    else localStorage.removeItem(key);
  } catch {
    // Safari may deny storage in private browsing.
    return "";
  }
}

function orthoplay_connectIp() {
  const ip = window
    .prompt(
      "OD-11 IP or hostname (e.g. 192.168.1.50 or OD-11.local):",
      orthoplay_ls("orthoplay_last_ip") || "OD-11.local",
    )
    ?.trim();
  if (ip) connectSpeaker(ip, false);
}

function connectSpeaker(ip, disableScan) {
  orthoplay_ls("orthoplay_last_ip", ip);
  const manager = orthoplay.connection_manager;
  manager.disabled = disableScan;
  manager.connect(new OD11(ip, manager));
}

function bootConnection() {
  const params = new URLSearchParams(window.location.search);
  const bridge = params.get("sonos");
  if (bridge) orthoplay_sonos.setUrl(bridge);
  const ip = params.get("ip")?.trim();
  if (ip) connectSpeaker(ip, true);
  document.addEventListener("visibilitychange", () => {
    const manager = orthoplay.connection_manager;
    if (document.hidden || manager.isConnected()) return;
    manager.disabled = false;
    manager.scan();
  });
}

function bindDiscovery(lobby, app) {
  const manager = app.connection_manager;
  const screens = Orthoplay.Lobby.Subcontent;
  let scan = 0;
  function found() {
    $.dispatchEvent("lobby-updatecontent", "speaker_found");
    $.dispatchEvent("lobby-showdefaultsubcontent", screens.SpeakerFound);
  }
  manager.bindEvent("speakerDiscoveryStart", lobby, () => {
    const id = ++scan;
    if (app.background_scanning) return;
    lobby.initial_time = Date.now();
    lobby.found_fast = lobby.has_ended_scan = false;
    setTimeout(() => {
      if (id !== scan || manager.isConnected()) return;
      $.dispatchEvent("lobby-scanner", "scanning");
      $.dispatchEvent("lobby-showsubcontent", screens.Scanning);
    }, 600);
  });
  manager.bindEvent("speakerDiscoveryEnd", lobby, (speaker) => {
    const id = ++scan;
    if (app.background_scanning) {
      if (speaker) found();
      return;
    }
    lobby.has_ended_scan = true;
    lobby.found_fast = !!speaker && Date.now() - lobby.initial_time < 500;
    if (lobby.found_fast) return found();
    const state = speaker ? "speaker_found" : "no_speaker_found";
    const later = (delay, event, value) =>
      setTimeout(() => {
        if (id === scan) $.dispatchEvent(event, value);
      }, delay);
    later(400, "lobby-scanner", state);
    later(700, "lobby-updatecontent", state);
    later(
      speaker ? 600 : 1200,
      "lobby-showdefaultsubcontent",
      speaker ? screens.SpeakerFound : screens.NoSpeakerFound,
    );
  });
  manager.bindEvent("speakerConnected", lobby, () => {
    ++scan;
    if (app.state === app.STATE_LOBBY) found();
  });
}
