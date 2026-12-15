function assert(cond, msg) {
  if (!cond) throw new Error("ASSERTION FAILED: " + msg);
}

function makeEl(tag) {
  var attrs = {};
  var classes = new Set();
  var listeners = {};
  var children = [];
  var el = {
    tagName: String(tag || "DIV").toUpperCase(),
    nodeName: String(tag || "DIV").toUpperCase(),
    nodeType: 1,
    style: { setProperty(name, value) { this[name] = value; } },
    children: children,
    childNodes: children,
    className: "",
    get textContent() { return children.map(child => child.textContent).join(""); },
    set textContent(value) {
      for (const child of children) child.parentNode = null;
      children.length = 0;
      if (value) this.appendChild({ nodeType: 3, textContent: String(value) });
    },
    innerHTML: "",
    clientWidth: 320,
    clientHeight: 320,
    offsetWidth: 320,
    offsetHeight: 320,
    offsetLeft: 0,
    offsetTop: 0,
    offsetParent: null,
    getBoundingClientRect: function () {
      return { left: 0, top: 0, width: 320, height: 40, right: 320, bottom: 40 };
    },
    getBBox: function () {
      return { x: 0, y: 0, width: 100, height: 20 };
    },
    setAttribute: function (k, v) {
      attrs[k] = String(v);
      if (k === "class") {
        classes = new Set(String(v).split(/\s+/).filter(Boolean));
        el.className = String(v);
      }
    },
    getAttribute: function (k) {
      if (k === "class") return Array.from(classes).join(" ");
      return k in attrs ? attrs[k] : null;
    },
    removeAttribute: function (k) {
      delete attrs[k];
    },
    classList: {
      add: function () {
        for (var i = 0; i < arguments.length; i++) classes.add(arguments[i]);
        el.className = Array.from(classes).join(" ");
      },
      remove: function () {
        for (var i = 0; i < arguments.length; i++) classes.delete(arguments[i]);
        el.className = Array.from(classes).join(" ");
      },
      contains: function (c) {
        return classes.has(c);
      },
      toggle: function (c) {
        if (classes.has(c)) classes.delete(c);
        else classes.add(c);
        el.className = Array.from(classes).join(" ");
      },
    },
    appendChild: function (c) {
      var prev = children.indexOf(c);
      if (prev >= 0) children.splice(prev, 1);
      children.push(c);
      c.parentNode = el;
      return c;
    },
    insertBefore: function (c) {
      children.unshift(c);
      c.parentNode = el;
      return c;
    },
    removeChild: function (c) {
      var idx = children.indexOf(c);
      if (idx >= 0) children.splice(idx, 1);
      return c;
    },
    addEventListener: function (ev, fn) {
      (listeners[ev] = listeners[ev] || []).push(fn);
    },
    removeEventListener: function () {},
    dispatchEvent: function (ev) {
      var fns = listeners[ev.type] || [];
      for (var i = 0; i < fns.length; i++) fns[i](ev);
    },
    querySelector: function () {
      return makeEl("g");
    },
    querySelectorAll: function () {
      return [];
    },
    getElementsByTagName: function () {
      return [];
    },
    _listeners: listeners,
    _attrs: attrs,
  };
  return el;
}

var store = {};
var sentFrames = [];
var lastWs = null;

function MockWebSocket(url) {
  this.url = url;
  this.readyState = 1;
  this.bufferedAmount = 0;
  this.send = function (data) {
    sentFrames.push(JSON.parse(data));
  };
  this.close = function () {
    this.readyState = 3;
  };
  lastWs = this;
}
MockWebSocket.OPEN = 1;
MockWebSocket.CLOSED = 3;

var bodyEl = makeEl("body");
bodyEl.parentNode = makeEl("html");
var headEl = makeEl("head");
var docListeners = {};

globalThis.window = globalThis;
globalThis.self = globalThis;
globalThis.console = {
  log: function () {},
  warn: function () {},
  error: function () {},
  info: function () {},
  debug: function () {},
  table: function () {},
};
globalThis.WebSocket = MockWebSocket;
globalThis.localStorage = {
  getItem: function (k) { return k in store ? store[k] : null; },
  setItem: function (k, v) { store[k] = String(v); },
  removeItem: function (k) { delete store[k]; },
};
globalThis.location = {
  protocol: "http:",
  host: "orthoplay.nyoom.engineering",
  hostname: "orthoplay.nyoom.engineering",
  pathname: "/",
  search: "",
  hash: "",
};
Object.defineProperty(globalThis, "navigator", {
  value: { userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X)" },
  configurable: true,
});
globalThis.innerWidth = 1280;
globalThis.innerHeight = 800;
globalThis.scrollY = 0;
globalThis.scrollX = 0;
globalThis.requestAnimationFrame = () => 1;
globalThis.scrollTo = function () {};
const scheduleTask = globalThis.setTimeout;
globalThis.setTimeout = function () { return 1; };
globalThis.clearTimeout = function () {};
globalThis.setInterval = function () { return 1; };
globalThis.clearInterval = function () {};
globalThis.Image = function () { return {}; };
globalThis.URLSearchParams = function (qs) {
  var map = {};
  String(qs || "").replace(/^\?/, "").split("&").forEach(function (pair) {
    if (!pair) return;
    var kv = pair.split("=");
    map[decodeURIComponent(kv[0])] = decodeURIComponent(kv[1] || "");
  });
  this.get = function (k) { return k in map ? map[k] : null; };
};
globalThis.Raven = {
  config: function () { return { install: function () {} }; },
  setTagsContext: function () {},
  setExtraContext: function () {},
  captureMessage: function () {},
  captureException: function () {},
};
globalThis.document = {
  body: bodyEl,
  head: headEl,
  documentElement: bodyEl,
  defaultView: {
    getComputedStyle: function () {
      return { getPropertyValue: function () { return "0px"; } };
    },
  },
  cookie: "",
  hidden: false,
  createElement: makeEl,
  createElementNS: function (_ns, tag) { return makeEl(tag); },
  createTextNode: function (t) { return { nodeType: 3, textContent: String(t) }; },
  getElementById: function (id) { return id === "body" ? bodyEl : null; },
  getElementsByTagName: function (tag) {
    if (tag === "head") return [headEl];
    if (tag === "body") return [bodyEl];
    return [];
  },
  addEventListener: function (ev, fn) {
    (docListeners[ev] = docListeners[ev] || []).push(fn);
  },
  removeEventListener: function (ev, fn) {
    if (!docListeners[ev]) return;
    docListeners[ev] = docListeners[ev].filter(function (f) { return f !== fn; });
  },
  createEvent: function () {
    return {
      initCustomEvent: function (type, bubbles, cancelable, detail) {
        this.type = type;
        this.bubbles = bubbles;
        this.cancelable = cancelable;
        this.detail = detail;
      },
    };
  },
  dispatchEvent: function (ev) {
    var fns = (docListeners[ev.type] || []).slice();
    for (var i = 0; i < fns.length; i++) fns[i](ev);
    return true;
  },
  querySelectorAll: function () { return []; },
};
// keep boot_root false so orthoplay doesn't auto-boot before tests configure stubs
globalThis.boot_root = false;
globalThis.environment = "prod";
globalThis.remote_ip = "lan";
globalThis.speakers_list = [];
globalThis.speakers_revision_list = [];

// apple jsc predefines a shell `$` global that collides w/ orthoplay's `$`
try { delete globalThis.$; } catch (_) {}
globalThis.$ = undefined;

var bundlePath = arguments[0];
assert(bundlePath, "pass patched application-*.js path as arg 0");
load(bundlePath);

globalThis.svgUtils = function () {
  return {
    svgRoot: function () { return makeEl("svg"); },
    find: function () {
      var e = makeEl("g");
      return {
        elm: e,
        getRect: function () { return { left: 0, top: 0, width: 100, height: 20 }; },
        getClientRect: function () { return { left: 0, top: 0, width: 100, height: 20, cy: 10 }; },
      };
    },
  };
};

(function testPrevNextAirPlayAndSpotify() {
  var actions = [];
  globalThis.client = {
    track_skip_to_prev: function () { actions.push("prev"); },
    track_skip_to_next: function () { actions.push("next"); },
    track_seek: function (t) { actions.push("seek:" + t.toFixed(3)); },
  };

  var prev = new Orthoplay.Player.Prev({});
  var next = new Orthoplay.Player.Next({});
  prev.html();
  next.html();

  var airplay = {
    id: 0, name: "AirPlay",
    supports_pause: true, supports_skip: true, supports_seek: false,
    supports_meta: true, supports_track_position: true,
  };
  var spotify = {
    id: 1, name: "Spotify",
    supports_pause: true, supports_skip: true, supports_seek: true,
    supports_meta: true, supports_track_position: true,
  };
  var linein = {
    id: 3, name: "Line in",
    supports_pause: false, supports_skip: false, supports_seek: false,
    supports_meta: false, supports_track_position: false,
  };

  $.dispatchEvent("source-changed", airplay, false);
  assert($(prev.__node__).hasClass("clickable"), "Prev clickable on AirPlay");
  assert(!$(prev.__node__).hasClass("inactive"), "Prev active on AirPlay");
  assert($(next.__node__).hasClass("clickable"), "Next clickable on AirPlay");
  assert(!$(next.__node__).hasClass("inactive"), "Next active on AirPlay");
  prev.click();
  next.click();
  assert(actions.join(",") === "prev,next", "AirPlay skip mismatch: " + actions);

  actions = [];
  $.dispatchEvent("source-changed", spotify, false);
  $.dispatchEvent("switchTrack", { url: "spotify:track:123", duration_ms: 200000 });
  prev.click();
  next.click();
  assert(actions.join(",") === "prev,next", "Spotify skip mismatch: " + actions);

  actions = [];
  $.dispatchEvent("switchTrack", { url: "spotify:episode:999", duration_ms: 300000 });
  $.dispatchEvent("pos", 0.5, 0, 1);
  assert(prev.isSeek === true && next.isSeek === true, "episode enters seek mode");
  prev.click();
  next.click();
  assert(actions.join(",") === "seek:0.450,seek:0.550", "episode seek mismatch: " + actions);

  actions = [];
  $.dispatchEvent("source-changed", airplay, false);
  assert(prev.isSeek === false && next.isSeek === false, "AirPlay exits seek mode");
  prev.click();
  assert(actions.join(",") === "prev", "AirPlay skips after episode");

  actions = [];
  $.dispatchEvent("source-changed", spotify, true);
  assert($(prev.__node__).hasClass("inactive"), "restricted disables Prev");
  prev.click();
  assert(actions.length === 0, "restricted click ignored");
  $.dispatchEvent("source-changed", spotify, false);
  next.click();
  assert(actions.join(",") === "seek:0.550", "episode seek recovers when the restriction clears");

  $.dispatchEvent("source-changed", linein, false);
  assert($(prev.__node__).hasClass("inactive") && $(next.__node__).hasClass("inactive"), "Line-in disables Prev/Next");

  print("PASS: testPrevNextAirPlayAndSpotify");
})();

(function testLiveSocketAndResponderFrames() {
  sentFrames = [];
  globalThis.orthoplay = {
    latest_revision: "",
    connection_manager: { markOrSweepGroupsAndSpeakers: function () {}, reconnect: function () {} },
  };
  var fakeOd11 = {
    ip: "192.168.1.50",
    mac: "001122334455",
    services: {},
    clients: {},
    clients_uid: {},
    sources: {},
    playlist: { addTracks: function () {} },
    bindEvent: function () {},
    triggerEvent: function () {},
    setIsUpgrading: function () {},
  };
  fakeOd11.client = new OD11.Client(fakeOd11);
  globalThis.client = fakeOd11.client;
  fakeOd11.sock = new OD11.Socket("ws://192.168.1.50/ws", fakeOd11);

  lastWs.onmessage({ data: JSON.stringify({ update: "future_unknown_frame", foo: 1 }) });
  // fw 1.1.0 emits malformed json comma instead of colon after "status"
  lastWs.onmessage({ data: '{"update":"speaker_software_update","status","downloading","downloaded":50,"version":"1.2.0"}' });
  lastWs.onmessage({ data: JSON.stringify({ update: "client_color_changed", sid: 999, color_index: 2 }) });

  sentFrames = [];
  lastWs.onmessage({
    data: JSON.stringify({
      response: "group_joined",
      group_id: "00000000-0000-4000-8000-000000000001",
      sid: 172,
      sources: [
        { id: 0, name: "AirPlay", supports_pause: true, supports_skip: true, supports_seek: false, supports_meta: true, supports_track_position: true, supports_jump_to_track_url: false }
      ],
      state: [
        { update: "group_eq_bass_boost", enabled: true, sid: 0 },
        { update: "group_eq_treble_boost", enabled: true, sid: 0 },
        { update: "group_eq_mid_boost", enabled: false, sid: 0 },
        { update: "group_volume_changed", vol: 20, sid: 0 },
        { update: "group_input_source_changed", source: 0, direct_mode: false, sid: 0 },
      ],
    }),
  });
  var sentActions = sentFrames.map(function (f) { return f.action; });
  assert(sentActions.indexOf("dev_get_status") >= 0, "dev_get_status not sent");
  assert(sentActions.indexOf("dev_get_speaker_info") >= 0, "dev_get_speaker_info not sent");

  lastWs.onmessage({ data: JSON.stringify({ response: "dev_speaker_info", mac: "001122334455", mode: 0, primary: true, svn_rev: "c4c794b" }) });
  lastWs.onmessage({ data: JSON.stringify({ response: "dev_status", bass_mute: 0, treble_mute: 0, mode: 0 }) });
  assert(fakeOd11.dev_svn_rev === "c4c794b", "dev_svn_rev recorded");
  assert(fakeOd11.dev_primary === true, "dev_primary recorded");

  print("PASS: testLiveSocketAndResponderFrames");
})();

(async function run() {
await (async function testOrthoremoteGuards() {
  var sentVol = [];
  globalThis.client = {
    group_change_volume: function (d) { sentVol.push(d); },
  };
  var wheel = new Orthoplay.Player.Orthoremote({ speaker: null });
  wheel.html();

  // external volume update while idle updates volume and rotates dot
  wheel.volume = 30;
  var rotBefore = wheel.rotation;
  $.dispatchEvent("volumeUpdated", 40, 0);
  assert(wheel.volume === 40 && wheel.rotation !== rotBefore, "external volumeUpdated syncs volume and rotates dot");

  wheel.dragStart({ pageX: 160, pageY: 160 });
  wheel.dragMove({ pageX: 160, pageY: 160 });
  assert(isFinite(wheel.rotation), "center click rotation finite");

  // leading-edge realtime volume dispatch fires immediately (0ms) on drag tick
  wheel.volume = 30;
  wheel.dragStart({ clientX: 300, clientY: 160 });
  wheel.dragMove({ clientX: 290, clientY: 220 });
  assert(sentVol.length >= 1, "first drag tick dispatches group_change_volume immediately");

  wheel.volume = 30;
  $.dispatchEvent("volumeUpdated", 20, 0);
  assert(wheel.volume === 30 && wheel.incoming_volume === 20, "mid-drag volume defers");
  wheel.dragEnd();

  // dragEnd flushes queued volume delta immediately + vol-number hit toggles sonos sync
  sentVol = [];
  var fetched = [];
  var inflight = [];
  globalThis.fetch = (url, options) => new Promise(resolve => {
    fetched.push({ url, body: options.body });
    inflight.push(resolve);
  });
  async function respond(locked = false, ok = true) {
    const resolve = inflight.shift();
    assert(resolve, "expected a pending bridge request");
    resolve({ ok, json: async () => ({ ok, locked }) });
    // Resume on the next task, after fetch and all chained microtasks.
    await new Promise(done => scheduleTask(done, 0));
  }
  wheel.dragStart({ clientX: 280, clientY: 160 });
  wheel.change_by(2); // leading send
  wheel.change_by(3); // queued
  $.dispatchEvent("volumeUpdated", 20, 0);
  wheel.dragEnd();    // must flush 3 immediately
  assert(sentVol.join(",") === "2,3", "dragEnd flushes queued volume delta immediately: " + sentVol);

  const releaseAngle = wheel.rotation;
  wheel.step(2);
  assert(wheel.volume === 32 && wheel.rotation === releaseAngle + 6, "keyboard steps rotate the wheel immediately");
  assert(wheel.incoming_volume === null, "an older drag reply cannot overwrite the key step");

  // tapping volume number toggles OD-11 only <-> OD-11 + all Sonos sync (+all kept on plain black text, #rect2 lights KO-II orange)
  assert(wheel._volhit && typeof wheel._volhit.onclick === "function", "volume number hit-rect mounted");
  window.orthoplay_sonos.setUrl("http://192.0.2.50:8089");
  var syncEvents = [];
  $.subscribeEvent("sonos-sync-changed", function (v) { syncEvents.push(v); });
  wheel.volume = 30;
  wheel._volhit.onclick({ stopPropagation: function () {} });
  assert(window.orthoplay_sonos.enabled === true && syncEvents[syncEvents.length - 1] === true, "tapping volume number enables sonos sync");
  assert(wheel._voltext.elm.textContent === "30 +all", "only one sync label accompanies the volume");
  assert(wheel._allspan && wheel._allspan.textContent === " +all" && wheel._allspan.getAttribute("fill") === "#ff5000" && wheel._voltext.elm.children.indexOf(wheel._allspan) !== -1, "+all tspan renders in KO-II orange #ff5000");
  assert(fetched.length === 1 && fetched[0].url === "http://192.0.2.50:8089/sonos/sync" && fetched[0].body === "30", "enabling sync posts anchor volume to /sonos/sync");
  // rapid volume ticks while /sonos/sync is in flight must serialize & conflate to latest target
  wheel.change_volume(2);
  wheel.change_volume(3);
  assert(fetched.length === 1, "single-flight gate holds /sonos/volume until /sonos/sync resolves");
  await respond();
  assert(fetched.length === 2 && fetched[1].url === "http://192.0.2.50:8089/sonos/volume" && fetched[1].body === "v:35", "conflates in-flight volume changes to latest target v:35");
  await respond();

  // sync button: landscape bottom-left vs portrait top-right, #000 sync -> /sonos/lock -> KO-II orange sync (.synced) -> /sonos/unlock
  assert(wheel._syncbtn && wheel._synchit, "sync button & hit rect mounted");
  assert(wheel._syncbtn.style.display === "" && wheel._syncbtn.textContent === "sync" && !$(wheel._syncbtn).hasClass("synced"), "starts unlocked in split-scale mode when +all enabled");
  assert(wheel._syncbtn.getAttribute("x") === "11" && wheel._syncbtn.getAttribute("y") === "303.25", "landscape mirrors volume left/bottom margins");
  globalThis.innerWidth = 390;
  $.dispatchEvent("windowResize");
  assert(wheel._syncbtn.getAttribute("x") === "309.3" && wheel._syncbtn.getAttribute("y") === "20.7" && wheel._syncbtn.getAttribute("text-anchor") === "end", "portrait mirrors volume right/top optical margins");
  globalThis.innerWidth = 1280;
  $.dispatchEvent("windowResize");

  wheel._synchit.onclick({ stopPropagation: function () {} });
  assert(window.orthoplay_sonos.locked === true && wheel._syncbtn.textContent === "sync" && $(wheel._syncbtn).hasClass("synced"), "tapping locks exact volume & lights sync in KO-II orange");
  assert(fetched[fetched.length - 1].url === "http://192.0.2.50:8089/sonos/lock" && fetched[fetched.length - 1].body === "35", "locking posts /sonos/lock with current vol");
  await respond(true);

  wheel._synchit.onclick({ stopPropagation: function () {} });
  assert(window.orthoplay_sonos.locked === false && wheel._syncbtn.textContent === "sync" && !$(wheel._syncbtn).hasClass("synced"), "tapping again restores split & clears .synced class");
  assert(fetched[fetched.length - 1].url === "http://192.0.2.50:8089/sonos/unlock" && fetched[fetched.length - 1].body === "35", "unlocking posts /sonos/unlock with current vol");
  await respond();

  // dragStart attaches pre-drag OD-11 anchor (v:<next>:<start>) for external AirPlay split detection
  wheel.volume = 35;
  wheel.dragStart({ clientX: 280, clientY: 160 });
  wheel.change_volume(3);
  wheel.dragEnd();
  assert(fetched[fetched.length - 1].url === "http://192.0.2.50:8089/sonos/volume" && fetched[fetched.length - 1].body === "v:38:35", "drag attaches pre-drag anchor: " + fetched[fetched.length - 1].body);
  await respond();
  assert(!inflight.length, "releasing the wheel does not repeat the final Sonos write");

  const sonos = window.orthoplay_sonos;
  sonos.toggleLock(38);
  sonos.toggleLock(38);
  await respond(true);
  assert(!sonos.locked && fetched.at(-1).url.endsWith("/unlock"), "old lock reply cannot overwrite a newer unlock");
  await respond(false, false);
  assert(sonos.locked, "failed unlock restores the last confirmed state");
  sonos.toggleLock(38);

  wheel._volhit.onclick({ stopPropagation: function () {} });
  assert(window.orthoplay_sonos.enabled === false && syncEvents[syncEvents.length - 1] === false, "second tap returns to OD-11 only");
  assert(wheel._syncbtn.style.display === "none", "hides sync button when +all disabled");
  sonos.toggle(38);
  await respond(true);
  assert(!sonos.locked, "late reply cannot change a new session");
  sonos.setVolume(44, 38);
  await respond(false, false);
  assert(!sonos.enabled && !inflight.length, "failed sync discards unanchored volume updates");
  assert(wheel._voltext.elm.textContent === "38" && wheel._voltext.elm.children.indexOf(wheel._allspan) === -1, "volume text drops +all tspan when unsynced");
  delete globalThis.fetch;

  print("PASS: testOrthoremoteGuards");
})();

(function testKeyManager() {
  var calls = [];
  globalThis.client = {
    group_change_volume: function (d) { calls.push("vol:" + d); },
    speaker_set_mute_state: function (_m, v) { calls.push("mute:" + v); },
  };
  var fakeApp = {
    STATE_PLAYER: 1,
    state: 1,
    connection_manager: { active_speaker: { mac: "001122334455", muted: false } },
    player: {
      play: { click: function () { calls.push("play"); } },
      prev: { click: function () { calls.push("prev"); } },
      next: { click: function () { calls.push("next"); } },
      source: { toggle: function () { calls.push("src"); } },
      orthoremote: { step: delta => client.group_change_volume(delta) },
      toolbar: { toggleFitView: () => calls.push("fit"), toggleMute: () => calls.push("mute:true") },
      drawer: {
        current: 1,
        showOrCloseColors: function () { calls.push("color"); },
        hideDrawer: function () { calls.push("hideDrawer"); },
      },
      eq: {
        clickBass: function () { calls.push("eq1"); },
        clickMid: function () { calls.push("eq2"); },
        clickTreble: function () { calls.push("eq3"); },
      },
    },
  };
  new KeyManager(fakeApp);

  function fire(code, extra) {
    document.onkeydown(Object.assign({
      keyCode: code,
      shiftKey: false,
      metaKey: false,
      ctrlKey: false,
      altKey: false,
      target: { tagName: "BODY" },
      preventDefault: function () {},
    }, extra || {}));
  }

  fire(32);
  fire(37);
  fire(39);
  fire(38);
  fire(40, { shiftKey: true });
  fire(77);
  fire(49);
  fire(50);
  fire(51);
  fire(70);
  fire(83);
  fire(67);
  fire(27);
  fire(32, { target: { tagName: "INPUT" } });
  fire(70, { metaKey: true });
  fire(32, { target: { tagName: "DIV", isContentEditable: true } });
  fire(67, { ctrlKey: true });
  fire(49, { altKey: true });

  assert(
    calls.join(",") === "play,prev,next,vol:2,vol:-1,mute:true,eq1,eq2,eq3,fit,src,color,hideDrawer",
    "KeyManager mismatch: " + calls.join(",")
  );
  print("PASS: testKeyManager");
})();

(function testTransportGuards() {
  var sought = false;
  globalThis.client = {
    track_seek: function () { sought = true; },
    playback_start: function () {},
    playback_stop: function () {},
    track_skip_to_prev: function () {},
    track_skip_to_next: function () {},
  };
  var tr = new Orthoplay.Player.Transport({}, "transport");
  tr.html();
  $.dispatchEvent("source-changed", {
    id: 0, name: "AirPlay", supports_seek: false, supports_skip: true,
    supports_pause: true, supports_meta: true, supports_track_position: true,
  }, false);
  tr.headDragStart({ preventDefault: function () {}, clientX: 50, clientY: 10 });
  tr.headDragMove({ preventDefault: function () {}, clientX: 60, clientY: 10 });
  tr.headDragEnd();
  assert(!sought, "no track_seek on non-seekable source");
  print("PASS: testTransportGuards");
})();

(function testBarCookiesSuppressed() {
  var cookieBarFired = false;
  $.subscribeEvent("show-cookie-bar", function (show) {
    if (show) cookieBarFired = true;
  });
  var origSetTimeout = globalThis.setTimeout;
  globalThis.setTimeout = function (fn) { fn(); return 1; };
  try {
    var bar = new Orthoplay.Lobby.BarCookies(true);
    bar.html();
  } finally {
    globalThis.setTimeout = origSetTimeout;
  }
  assert(!cookieBarFired, "show-cookie-bar never fires");
  print("PASS: testBarCookiesSuppressed");
})();

(function testInstallBackNavigation() {
  var events = [];
  var stopped = 0;
  var reconnected = 0;
  var subReset = null;
  $.subscribeEvent("lobby-showdefaultsubcontent", function (_s, opts) {
    subReset = opts;
  });

  var fakeLobby = {
    first: { id: "first" },
    currentScreen: null,
    setup: {
      bindEvent: function () {},
      stopLookingForSpeaker: function () { stopped++; },
    },
    showScreen: function (scr) {
      this.currentScreen = scr;
      events.push(scr.id || "other");
    },
    reconnect_if_needed: function () { reconnected++; },
    pop: null,
  };

  var mac = new Orthoplay.Lobby.InstallWacMac(fakeLobby);
  var ios = new Orthoplay.Lobby.InstallWacIos(fakeLobby);
  var conn = new Orthoplay.Lobby.InstallConnect(fakeLobby);
  var succ = new Orthoplay.Lobby.InstallSuccess(fakeLobby);
  mac.html(); ios.html(); conn.html(); succ.html();

  var fakeRoot = {
    STATE_LOBBY: 0,
    STATE_PLAYER: 1,
    state: 0,
    router: { add: function () {} },
    connection_manager: {
      bindEvent: function () {},
      isConnected: function () { return true; },
      lobbyReconnect: function () { return true; },
      scan: function () {},
    },
    showPlayer: function () { events.push("showPlayer"); },
  };
  globalThis.orthoplay = fakeRoot;
  var realLobby = new Orthoplay.Lobby(fakeRoot);
  fakeLobby.pop = realLobby.pop.bind(fakeLobby);

  [mac, ios, conn, succ].forEach(function (scr) {
    assert(scr._back && typeof scr._back.onclick === "function", "install screen missing _back");
  });

  fakeLobby.currentScreen = mac;
  mac._back.onclick({ stopPropagation: function () {} });
  assert(stopped === 1, "back stops setup scan");
  assert(reconnected === 1, "back reconnects");
  assert(fakeLobby.currentScreen === fakeLobby.first, "back returns to first");
  assert(subReset && subReset.prio === 10 && subReset.resetprio === 0, "back resets subcontent prio");

  fakeRoot.lobby = fakeLobby;
  new KeyManager(fakeRoot);
  fakeLobby.currentScreen = conn;
  document.onkeydown({ keyCode: 27, target: { tagName: "BODY" }, preventDefault: function () {} });
  assert(fakeLobby.currentScreen === fakeLobby.first, "Esc exits install screen");
  document.onkeydown({ keyCode: 27, target: { tagName: "BODY" }, preventDefault: function () {} });
  assert(events[events.length - 1] === "showPlayer", "Esc on Lobby.first returns to Player");

  print("PASS: testInstallBackNavigation");
})();

(function testToolbarStatusSquaresAndFitView() {
  localStorage.removeItem("orthoplay_view");
  var lobbyClicks = 0;
  var resizeCount = 0;
  var cmListeners = {};
  $.subscribeEvent("windowResize", function () { resizeCount++; });

  var activeSpeaker = { mac: "001122334455", group_id: "g1", muted: false };
  var fakeRoot = {
    is_phonegap: false,
    showLobby: function () { lobbyClicks++; },
    connection_manager: {
      active_speaker: activeSpeaker,
      groups: { g1: { speakers: { "001122334455": activeSpeaker } } },
      bindEvent: function (ev, ctx, fn) {
        (cmListeners[ev] = cmListeners[ev] || []).push(fn.bind(ctx));
      },
      scanner: { bindEvent: function () {} },
    },
  };

  var tb = new Orthoplay.Player.Toolbar(fakeRoot, "orthoplay", false);
  tb.html();

  // fit-view enabled by default
  assert($(document.body).hasClass("fit-view"), "fit-view on by default");
  assert(tb._view_icon && tb._view_link && typeof tb._view_link.onclick === "function", "top-right view-link mounted");
  assert(!$(tb._view_icon).hasClass("muted"), "left square starts unmuted gray");
  assert(!$(tb._view_icon).hasClass("spotify"), "right square starts non-spotify gray");

  // click toggles fit <-> full, stops propagation (does not open lobby), persists to localStorage
  var stopped = false;
  tb._view_link.onclick({ stopPropagation: function () { stopped = true; } });
  assert(stopped && lobbyClicks === 0, "view toggle stops propagation");
  assert(!$(document.body).hasClass("fit-view"), "click switches to full view");
  assert(localStorage.getItem("orthoplay_view") === "full", "persists full view");
  assert(resizeCount === 1, "dispatches windowResize on toggle");

  tb._view_link.onclick({ stopPropagation: function () {} });
  assert($(document.body).hasClass("fit-view"), "second click restores fit view");
  assert(localStorage.getItem("orthoplay_view") === "fit", "persists fit view");

  // shift-click on desktop (or normal tap on mobile <= 800px) optimistically toggles mute & unmute
  var muteSent = [];
  globalThis.client = {
    speaker_set_mute_state: function (mac, m) { muteSent.push(mac + ":" + m); },
  };
  tb._view_link.onclick({ shiftKey: true, stopPropagation: function () {} });
  assert(muteSent.join(",") === "001122334455:true", "shift-click mutes on desktop");
  assert($(tb._view_icon).hasClass("muted"), "optimistic mute turns left square red immediately");
  assert($(document.body).hasClass("fit-view"), "shift-click does not flip fit-view");
  globalThis.innerWidth = 390;
  try {
    tb._view_link.onclick({ stopPropagation: function () {} });
    assert(muteSent.join(",") === "001122334455:true,001122334455:false", "mobile tap unmutes reliably without waiting for ws echo");
    assert(!$(tb._view_icon).hasClass("muted"), "optimistic unmute clears red square immediately");
  } finally {
    globalThis.innerWidth = 1280;
  }

  // mute indicator (left square red when muted, gray when unmuted)
  activeSpeaker.muted = true;
  $.dispatchEvent("speaker-state", activeSpeaker);
  assert($(tb._view_icon).hasClass("muted"), "left square turns muted red");
  activeSpeaker.muted = false;
  $.dispatchEvent("speaker-state", activeSpeaker);
  assert(!$(tb._view_icon).hasClass("muted"), "left square returns gray when unmuted");

  // spotify connect indicator (right square spotify green only on source.id === 1)
  $.dispatchEvent("source-changed", { id: 1, name: "Spotify" }, false);
  assert($(tb._view_icon).hasClass("spotify"), "right square turns spotify green on source 1");
  $.dispatchEvent("source-changed", { id: 0, name: "AirPlay" }, false);
  assert(!$(tb._view_icon).hasClass("spotify"), "right square returns gray on AirPlay");

  // sonos sync lights right square KO-II orange (#ff5000) via .sync class on .view-icon
  window.orthoplay_sonos.setUrl("http://192.0.2.50:8089");
  window.orthoplay_sonos.toggle(25);
  assert($(tb._view_icon).hasClass("sync"), "right square enters KO-II orange sync state when sonos sync enabled");
  window.orthoplay_sonos.toggle(25);
  assert(!$(tb._view_icon).hasClass("sync"), "right square clears sync state when disabled");

  // both active simultaneously + disconnect clears both
  activeSpeaker.muted = true;
  $.dispatchEvent("speaker-state", activeSpeaker);
  $.dispatchEvent("source-changed", { id: 1, name: "Spotify" }, false);
  assert($(tb._view_icon).hasClass("muted") && $(tb._view_icon).hasClass("spotify"), "both indicators work simultaneously");
  fakeRoot.connection_manager.active_speaker = null;
  (cmListeners["allSpeakersLost"] || []).forEach(function (fn) { fn(); });
  assert(!$(tb._view_icon).hasClass("muted") && !$(tb._view_icon).hasClass("spotify"), "allSpeakersLost clears both indicators");

  print("PASS: testToolbarStatusSquaresAndFitView");
})();

(function testIosPwaLobbyControlsAndConnectByIp() {
  var shownPlayer = 0;
  var cmEv = {};
  var connected = true;
  var fakeRoot = {
    STATE_LOBBY: 0,
    STATE_PLAYER: 1,
    state: 0,
    router: { add: function () {} },
    connection_manager: {
      bindEvent: function (ev, ctx, fn) { (cmEv[ev] = cmEv[ev] || []).push(fn.bind(ctx)); },
      isConnected: function () { return connected; },
      lobbyReconnect: function () { return true; },
      scan: function () {},
    },
    showPlayer: function () { shownPlayer++; },
  };
  globalThis.orthoplay = fakeRoot;
  var lobby = new Orthoplay.Lobby(fakeRoot);
  lobby.html();

  // 600ms scanning timer must not clobber SpeakerFound after a 550ms scan ends
  var origTo = globalThis.setTimeout;
  var scanTimers = [];
  var shownSubs = [];
  $.subscribeEvent("lobby-showsubcontent", function (cls) { shownSubs.push(cls); });
  globalThis.setTimeout = function (fn, ms) { scanTimers.push({ fn: fn, ms: ms }); return scanTimers.length; };
  try {
    connected = false;
    (cmEv["speakerDiscoveryStart"] || []).forEach(function (fn) { fn(); });
    lobby.initial_time = Date.now() - 550;
    connected = true;
    (cmEv["speakerDiscoveryEnd"] || []).forEach(function (fn) { fn({ ip: "192.0.2.10" }); });
    scanTimers.filter(function (t) { return t.ms === 600; }).forEach(function (t) { t.fn(); });
    assert(shownSubs.indexOf(Orthoplay.Lobby.Subcontent.Scanning) === -1, "600ms scanning timer must not clobber after scan ends");
  } finally {
    globalThis.setTimeout = origTo;
  }

  // fast scan failure (<500ms) must NOT trigger found_fast / fake SpeakerFound
  var defaultSubs = [];
  $.subscribeEvent("lobby-showdefaultsubcontent", function (cls) { defaultSubs.push(cls); });
  lobby.initial_time = Date.now();
  (cmEv["speakerDiscoveryEnd"] || []).forEach(function (fn) { fn(false); });
  assert(lobby.found_fast === false, "fast scan failure must not set found_fast");
  assert(defaultSubs.indexOf(Orthoplay.Lobby.Subcontent.SpeakerFound) === -1, "fast failure must not show fake SpeakerFound");

  // speakerConnected in Lobby updates SpeakerFound name and reveals clickable speaker (even if already .current)
  connected = true;
  $(lobby.subContent.speaker_found.__node__).addClass("current");
  (cmEv["speakerConnected"] || []).forEach(function (fn) {
    fn({ groupName: function () { return "living room"; } });
  });
  var nameKids = lobby.subContent.speaker_found._name.children;
  assert(nameKids[nameKids.length - 1].textContent === "living room", "SpeakerFound displays active group name");
  assert(defaultSubs[defaultSubs.length - 1] === Orthoplay.Lobby.Subcontent.SpeakerFound, "speakerConnected reveals SpeakerFound in lobby");

  // speakerDisconnected while SpeakerFound is .current switches to NoSpeakerFound
  connected = false;
  (cmEv["speakerDisconnected"] || []).forEach(function (fn) { fn(); });
  assert(defaultSubs[defaultSubs.length - 1] === Orthoplay.Lobby.Subcontent.NoSpeakerFound, "speakerDisconnected hides SpeakerFound");
  connected = true;

  // tapping OD-11 cube image in lobby enters player when connected
  assert(lobby._subContentImages && typeof lobby._subContentImages.__node__.onclick === "function", "lobby cube image clickable");
  lobby._subContentImages.__node__.onclick({ stopPropagation: function () {} });
  assert(shownPlayer === 1, "tapping cube image opens player");

  // Lobby.First has connect by ip link and zero dead TE-ID login/logout forms
  assert(lobby.first._connect_ip && typeof lobby.first._connect_ip.onclick === "function", "lobby has connect by ip");
  assert(!lobby.first._login && !lobby.first._logout && !lobby.first._loginForm, "dead TE-ID login/logout stripped from Lobby.First");
  assert(!lobby.login && !lobby.create_te_id, "dead TE-ID auth screens not mounted in Lobby");

  // NoSpeakerFound preserves classic iosapp graphic over http
  var nsfHttp = new Orthoplay.Lobby.Subcontent.NoSpeakerFound(lobby.subContent);
  nsfHttp.html();
  assert(nsfHttp.subimage === "iosapp", "http NoSpeakerFound preserves classic iosapp graphic");

  // Server.checkOnline is a clean no-op (no orthoplay.com/online.js injection)
  var onlineRes = null;
  var headBefore = headEl.children.length;
  Server.checkOnline(function (v) { onlineRes = v; });
  assert(onlineRes === false && headEl.children.length === headBefore, "Server.checkOnline does not inject online.js");

  // OD11.Socket catches synchronous SecurityError (mixed-content ws:// on https://)
  var origWs = globalThis.WebSocket;
  globalThis.WebSocket = function () { throw new Error("SecurityError"); };
  try {
    var sock = new OD11.Socket("ws://192.0.2.10/ws", { mac: "aa", triggerEvent: function () {} });
    assert(sock._sock.readyState === 3, "caught ws SecurityError degrades to closed socket");
  } finally {
    globalThis.WebSocket = origWs;
  }

  // NoSpeakerFound shows open over http link when loaded on https://
  globalThis.location.protocol = "https:";
  try {
    var nsf = new Orthoplay.Lobby.Subcontent.NoSpeakerFound(lobby.subContent);
    var nsfNode = nsf.html();
    assert(nsf.subimage === null, "https NoSpeakerFound suppresses dead iosapp graphic");
    var linkEl = nsfNode.children[1] && nsfNode.children[1].children[0];
    assert(linkEl && linkEl.getAttribute("href") === "http://orthoplay.nyoom.engineering/", "https NoSpeakerFound includes http link");
  } finally {
    globalThis.location.protocol = "http:";
  }

  // _onTransitionEnd triggers fallback timer if transitionend never fires
  var origSetTimeout = globalThis.setTimeout;
  var timers = [];
  globalThis.setTimeout = function (fn) { timers.push(fn); return timers.length; };
  var fired = 0;
  try {
    $(makeEl("div"))._onTransitionEnd(function () { fired++; });
    assert(timers.length === 1, "_onTransitionEnd schedules fallback timer");
    timers[0]();
    assert(fired === 1, "_onTransitionEnd fallback fires callback once");
  } finally {
    globalThis.setTimeout = origSetTimeout;
  }

  print("PASS: testIosPwaLobbyControlsAndConnectByIp");
})();

(function testPlayerNativeMediaSessionAndTitle() {
  var handlers = {};
  var posState = null;
  var msObj = {
    playbackState: "none",
    metadata: null,
    setActionHandler: function (name, fn) { handlers[name] = fn; },
    setPositionState: function (st) { posState = st; },
  };
  Object.defineProperty(globalThis, "navigator", {
    value: { userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X)", mediaSession: msObj },
    configurable: true,
  });
  globalThis.MediaMetadata = function (init) { Object.assign(this, init); };
  document.title = "orthoplay";

  var rpcCalls = [];
  globalThis.client = {
    playback_start: function () { rpcCalls.push("play"); },
    playback_stop: function () { rpcCalls.push("stop"); },
    track_skip_to_prev: function () { rpcCalls.push("prev"); },
    track_skip_to_next: function () { rpcCalls.push("next"); },
    track_seek: function (p) { rpcCalls.push("seek:" + p.toFixed(2)); },
  };
  var fakeRoot = {
    is_standalone: false,
    is_phonegap: false,
    showLobby: function () {},
    connection_manager: {
      isConnected: function () { return true; },
      groups: {},
      active_speaker: null,
      scanner: { bindEvent: function () {} },
    },
  };
  globalThis.orthoplay = fakeRoot;
  const events = fakeRoot.connection_manager;
  addEventHandling(events);
  const speaker = {};
  addEventHandling(speaker);
  var player = new Orthoplay.Player(fakeRoot);
  player.html();
  events.triggerEvent("speakerConnected", speaker);
  speaker.triggerEvent("groupJoined");
  assert(player.connected, "player activates after joining the speaker group");
  events.triggerEvent("speakerDisconnected");
  speaker.triggerEvent("groupJoined");
  assert(!player.connected, "a detached speaker cannot reactivate the player");

  assert(player.play && player.source && player.prev && player.next && player.color && player.eq, "Player binds all widget refs");
  assert(!player._cloudinput && !player._upgrade_available_sheet && !player._cookierow, "dead Player cloud widgets stripped");
  assert(typeof handlers.play === "function" && typeof handlers.nexttrack === "function" && typeof handlers.seekto === "function", "MediaSession handlers registered");

  var spotify = { id: 1, name: "Spotify", supports_pause: true, supports_skip: true, supports_seek: true, supports_meta: true, supports_track_position: true };
  $.dispatchEvent("source-changed", spotify, false);
  var trk = new OD11.Model.Track({ title: "Come Together", artist: "The Beatles", duration_ms: 200000, url: "spotify:track:1" });
  $.dispatchEvent("switchTrack", trk);
  $.dispatchEvent("playing", true);
  $.dispatchEvent("pos", 0.25, 0, 1);

  assert(document.title.indexOf("The Beatles") !== -1 && document.title.indexOf("Come Together") !== -1, "document.title reflects Now Playing: " + document.title);
  assert(msObj.playbackState === "playing", "mediaSession playbackState=playing");
  assert(msObj.metadata && msObj.metadata.title === "Come Together" && msObj.metadata.artist === "The Beatles", "mediaSession metadata populated");
  assert(posState && posState.duration === 200 && posState.position === 50, "mediaSession setPositionState synced");

  handlers.pause();
  handlers.play();
  handlers.previoustrack();
  handlers.nexttrack();
  handlers.seekto({ seekTime: 100 });
  assert(rpcCalls.join(",") === "stop,play,prev,next,seek:0.50", "mediaSession actions dispatch RPCs: " + rpcCalls.join(","));
  rpcCalls.length = 0;
  handlers.seekforward({ seekOffset: 30 });
  handlers.seekbackward({ seekOffset: 90 });
  $.dispatchEvent("source-changed", spotify, true);
  handlers.seekto({ seekTime: 42 });
  handlers.seekforward();
  assert(rpcCalls.join(",") === "seek:0.40,seek:0.00", "media seek uses offsets, clamps and respects restrictions");

  $.dispatchEvent("playing", false);
  assert(document.title === "orthoplay" && msObj.playbackState === "paused", "stopping resets title & marks paused");

  print("PASS: testPlayerNativeMediaSessionAndTitle");
})();

await (async function testFadeMuteAndSonosDspInfo() {
  // 1. smooth OD-11 mute fade-out & fade-in
  var origSetInt = globalThis.setInterval, origClrInt = globalThis.clearInterval;
  var activeFn = null;
  globalThis.setInterval = function (fn) { activeFn = fn; return 77; };
  globalThis.clearInterval = function () { activeFn = null; };
  var deltas = [], mutes = [];
  globalThis.client = {
    group_change_volume: function (d) { deltas.push(d); },
    speaker_set_mute_state: function (m, st) { mutes.push(m + ":" + st); },
  };
  var sp = { mac: "aa:bb:cc", muted: false, box_serial: "S1", mcu_serial: "M1", revision: "1.1.0", ip: "192.0.2.10", ssid: "net", wifi_quality: 90, sleep_enable: false };
  window.orthoplay_fadeMute.apply([sp], true, 32);
  while (activeFn) activeFn();
  var sumOut = deltas.reduce(function (a, b) { return a + b; }, 0);
  assert(deltas.length >= 5 && deltas.every(function (d) { return d < 0; }) && sumOut === -32, "fade-out ramps smoothly via group_change_volume deltas summing to -32: " + deltas);
  assert(mutes.join(",") === "aa:bb:cc:true", "hard mute fires after ramp hits 0: " + mutes);
  assert(window.orthoplay_fadeMute.shouldSuppress(0) === true, "suppresses volumeUpdated(0) echo while soft-muted");

  deltas = []; mutes = [];
  window.orthoplay_fadeMute.apply([sp], false, 0);
  while (activeFn) activeFn();
  var sumIn = deltas.reduce(function (a, b) { return a + b; }, 0);
  assert(mutes.join(",") === "aa:bb:cc:false", "hard unmute fires at 0 before fade-in: " + mutes);
  assert(deltas.length >= 5 && deltas.every(function (d) { return d > 0; }) && sumIn === 32, "fade-in ramps smoothly via group_change_volume deltas summing to +32: " + deltas);
  deltas = []; mutes = [];
  orthoplay_fadeMute.apply([sp], true, 32);
  activeFn();
  orthoplay_fadeMute.apply([sp], false, 32);
  while (activeFn) activeFn();
  assert(deltas.reduce((a, b) => a + b, 0) === 0 && mutes.join() === "aa:bb:cc:false", "reversing a fade restores the original level without hard muting");
  globalThis.setInterval = origSetInt;
  globalThis.clearInterval = origClrInt;

  // 2. Configurator.Info Sonos loudness & trueplay toggles
  var dspCalls = [];
  var dspState = { ok: true, loudness: { on: 3, total: 3 }, trueplay: { on: 2, total: 3 } };
  globalThis.fetch = function (url, opts) {
    dspCalls.push({ url: url, body: opts && opts.body });
    if (url.indexOf("/sonos/loudness") !== -1) dspState.loudness.on = opts.body === "1" ? 3 : 0;
    if (url.indexOf("/sonos/trueplay") !== -1) dspState.trueplay.on = opts.body === "1" ? 3 : 0;
    return Promise.resolve({ ok: true, json: async () => dspState });
  };
  const info = new Orthoplay.Player.Groups.Configurator.Info({ speaker: sp });
  const table = info.html();
  const [loud, tp] = table.children.slice(-2);
  const value = row => row.children[1];
  const text = row => value(row).childNodes.at(-1).textContent.trim();
  const click = row => value(row).onclick({ stopPropagation() {} });
  orthoplay_sonos.setUrl("");
  info.updateView(sp);
  assert($(loud).hasClass("hidden") && $(tp).hasClass("hidden"), "effects hidden without a bridge");
  const extras = makeEl("div");
  $(extras).addClass("hidden");
  const panel = new Orthoplay.Player.Groups.Configurator.Info({ speaker: sp, _extras: extras });
  const [loudRow, tpRow] = panel.html().children.slice(-2);
  orthoplay_sonos.setUrl("192.0.2.50:8089/");
  const before = dspCalls.length;
  $.dispatchEvent("dev-telemetry");
  assert(dspCalls.length === before, "OD-11 telemetry does not query every Sonos player");
  await panel.refreshSonos();
  assert(text(loudRow) === "on" && text(tpRow) === "on (2/3)", "mixed DSP counts");
  await click(tpRow);
  assert(dspCalls.at(-1).url === "http://192.0.2.50:8089/sonos/trueplay" && text(tpRow) === "off", "mixed trueplay toggles all off");
  await click(tpRow);
  assert(text(tpRow) === "on", "trueplay toggles all on");
  await click(loudRow);
  assert(dspCalls.at(-1).url.endsWith("/loudness") && text(loudRow) === "off", "loudness toggles off");
  dspState.trueplay = { on: 0, total: 0 };
  await panel.refreshSonos();
  await click(tpRow);
  assert(text(tpRow) === "-" && dspCalls.at(-1).url.endsWith("/dsp"), "skip unavailable controls");
  delete globalThis.fetch;

  print("PASS: testFadeMuteAndSonosDspInfo");
})();

print("\nALL PATCHED ORTHOPLAY VERIFICATION TESTS PASSED!");
return true;
})().catch(error => print(`${error}\n${error.stack}`));
