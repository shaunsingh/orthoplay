function clampVolume(value) {
  return Math.max(0, Math.min(100, Math.round(value)));
}

window.orthoplay_fadeMute = (() => {
  const key = "orthoplay_pre_mute_vol";
  let saved = null;
  let current = 0;
  let timer = null;
  let suppressUntil = 0;

  function save(volume) {
    saved = volume;
    orthoplay_ls(key, volume == null ? "" : String(volume));
  }

  function stop() {
    clearInterval(timer);
    timer = null;
  }

  function moveTo(level) {
    const delta = level - current;
    current = level;
    if (delta) client.group_change_volume(delta);
  }

  function ramp(to, done) {
    const from = current;
    let step = 0;
    function tick() {
      const fraction = ++step / 7;
      const gain = from > to ? 1 - (1 - fraction) ** 2 : fraction ** 2;
      moveTo(Math.round(from + (to - from) * gain));
      if (step === 7) {
        stop();
        suppressUntil = Date.now() + 280;
        done();
      }
    }
    timer = setInterval(tick, 30);
    tick();
  }

  return {
    cancelForUserVol() {
      stop();
      suppressUntil = 0;
      if (saved != null) {
        moveTo(saved);
        save(null);
      }
    },
    shouldSuppress(volume) {
      if (timer != null || Date.now() < suppressUntil) return true;
      if (saved == null) return false;
      if (volume === 0) return true;
      save(null);
      return false;
    },
    apply(speakers, muted, volume) {
      const reversing = timer != null;
      stop();
      for (const speaker of speakers) speaker.muted = muted;
      orthoplay_sonos.mute(muted);
      if (!window.client) return;
      function hardMute() {
        for (const speaker of speakers) client.speaker_set_mute_state(speaker.mac, muted);
      }
      if (!client.group_change_volume) return hardMute();
      if (muted) {
        if (!reversing) current = clampVolume(volume);
        if (current === 0) return hardMute();
        if (saved == null) save(current);
        ramp(0, hardMute);
      } else {
        hardMute();
        const target = saved ?? Number(orthoplay_ls(key));
        if (!(target > 0 && target <= 100) || (!reversing && volume > 0 && saved == null)) {
          save(null);
          return;
        }
        if (!reversing) current = 0;
        ramp(target, () => save(null));
      }
    },
  };
})();
