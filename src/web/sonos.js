window.orthoplay_sonos = (() => {
  const key = "orthoplay_sonos_bridge";
  let url = orthoplay_ls(key);
  let session = null;

  async function request(path, body) {
    // Allow the bridge's four-second command deadline to expire first.
    const options = { signal: window.AbortSignal?.timeout?.(5000) };
    if (body !== undefined) {
      options.method = "POST";
      options.headers = { "Content-Type": "text/plain" };
      options.body = String(body);
    }
    const response = await fetch(`${url}/sonos/${path}`, options);
    if (!response.ok) throw new Error(`Sonos ${path}: ${response.status}`);
    return response.json();
  }

  function changed() {
    $.dispatchEvent("sonos-sync-changed", !!session);
  }

  function disable() {
    session = null;
    changed();
    return false;
  }

  // One request at a time per session. Commands supersede pending drag
  // samples. A detached session cannot update a new bridge or its controls.
  async function drain(s) {
    while (s === session && (s.command || s.volume || s.mute != null)) {
      if (s.command) {
        const { path, level } = s.command;
        s.command = null;
        try {
          const reply = await request(path, level);
          if (typeof reply.locked !== "boolean") throw new Error("Missing lock state");
          s.confirmed = reply.locked;
        } catch {
          if (s !== session) return;
          window.toolbarAlert?.(`sonos ${path} failed (${url})`);
          if (path === "sync") return disable();
        }
        if (s === session && !s.command && s.locked !== s.confirmed) {
          s.locked = s.confirmed;
          changed();
        }
      } else if (s.mute != null) {
        const muted = s.mute;
        s.mute = null;
        await request("mute", +muted).catch(() => null);
      } else {
        const { level, from } = s.volume;
        s.volume = null;
        await request("volume", from == null ? `v:${level}` : `v:${level}:${from}`).catch(
          () => null,
        );
      }
    }
    s.busy = false;
  }

  function pump() {
    if (session.busy) return;
    session.busy = true;
    drain(session);
  }

  function command(path, volume) {
    session.command = { path, level: clampVolume(volume) };
    session.volume = null;
    changed();
    pump();
  }

  const api = {
    get enabled() {
      return !!session;
    },
    get locked() {
      return session?.locked ?? false;
    },
    getUrl: () => url,
    setUrl(input) {
      const value = input.trim().replace(/\/+$/, "");
      const next = value && !/^https?:\/\//i.test(value) ? `http://${value}` : value;
      if (next === url) return url;
      if (session) disable();
      url = next;
      orthoplay_ls(key, url);
      $.dispatchEvent("sonos-bridge-changed", url);
      return url;
    },
    configure() {
      const value = window.prompt("Sonos bridge URL (e.g. http://192.168.1.10:8089):", url);
      return value !== null && !!api.setUrl(value);
    },
    toggle(volume) {
      if (session) return disable();
      if (!url && !api.configure()) return false;
      session = { locked: false, confirmed: false };
      command("sync", volume);
      return true;
    },
    toggleLock(volume) {
      if (!session) return false;
      session.locked = !session.locked;
      command(session.locked ? "lock" : "unlock", volume);
      return session.locked;
    },
    setVolume(value, from) {
      if (!session) return;
      session.volume = {
        level: clampVolume(value),
        from: session.volume?.from ?? (from == null ? null : clampVolume(from)),
      };
      pump();
    },
    mute(muted) {
      if (!session) return;
      session.mute = muted;
      pump();
    },
    dsp: (kind = "dsp", on) => request(kind, on === undefined ? undefined : +on).catch(() => null),
  };
  return api;
})();
