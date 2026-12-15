function Orthoremote(player) {
  const size = 320,
    radius = 140;
  const sonos = orthoplay_sonos;
  this.player = player;
  this.rotation = -135;
  this.volume = 0;
  this.incoming_volume = null;

  function svg(tag, attrs) {
    const el = document.createElementNS("http://www.w3.org/2000/svg", tag);
    for (const [name, value] of Object.entries(attrs)) el.setAttribute(name, value);
    return el;
  }

  this.html = $.makebuilder(() => {
    this._svg = $.div(".svgwrap");
    const el = $.div(".player-volume.line-br_b", this._svg);
    this.wrapper = $(el);
    this._svg.innerHTML = Asset.unpack_svg("orthoremote");
    this.svg = svgUtils(this._svg);
    this._outer = this.svg.find("wheel");
    this._inner = this.svg.find("indicator");
    this._voltext = this.svg.find("text");
    this._access = this.svg.find("access");
    this._access.elm.setAttribute("fill", "transparent");
    const root = this.svg.svgRoot();
    function hit(id, width, height, action) {
      const rect = svg("rect", { id, width, height, fill: "transparent", class: "clickable" });
      const stop = (event) => event.stopPropagation();
      rect.addEventListener("touchstart", stop, { passive: true });
      rect.addEventListener("mousedown", stop);
      rect.onclick = (event) => {
        stop(event);
        action();
      };
      return root.appendChild(rect);
    }
    this._volhit = hit("vol-hit", 88, 36, () => sonos.toggle(this.volume));
    this._allspan = svg("tspan", { fill: "#ff5000" });
    this._allspan.textContent = " +all";
    this._syncbtn = root.appendChild(svg("text", { id: "sync-btn", class: "font-volume" }));
    this._syncbtn.textContent = "sync";
    this._synchit = hit("sync-hit", 96, 40, () => sonos.toggleLock(this.volume));
    this.updateView();
    updateSync();
    $(this._outer.elm).onDrag(this, this.dragStart, this.dragMove, this.dragEnd, {
      preventDefault: true,
    });
    return el;
  });

  const updateSync = () => {
    const mobile = window.innerWidth <= 800;
    this._syncbtn.style.display = this._synchit.style.display = sonos.enabled ? "" : "none";
    this._syncbtn.setAttribute("x", mobile ? 309.3 : 11);
    this._syncbtn.setAttribute("y", mobile ? 20.7 : 303.25);
    this._syncbtn.setAttribute("text-anchor", mobile ? "end" : "start");
    this._synchit.setAttribute("x", mobile ? 224 : 0);
    this._synchit.setAttribute("y", mobile ? 0 : 280);
    $(this._syncbtn).applyClass("synced", sonos.locked);
  };

  this.updateView = () => {
    const angle = (this.rotation * Math.PI) / 180;
    this._inner.elm.setAttribute("cx", Math.cos(angle) * radius + size / 2);
    this._inner.elm.setAttribute("cy", Math.sin(angle) * radius + size / 2);
    this._voltext.elm.textContent = String(Math.round(this.volume));
    if (sonos.enabled) this._voltext.elm.appendChild(this._allspan);
  };

  // Send the leading delta immediately, sum the rest per frame, and flush on release.
  let pending = 0,
    flushTimer = null;
  function flush() {
    flushTimer = null;
    if (!pending) return;
    client.group_change_volume(pending);
    pending = 0;
    flushTimer = setTimeout(flush, 16);
  }
  this.change_by = (delta) => {
    pending += delta;
    if (flushTimer == null) flush();
  };

  let dragging = false,
    dragFrom = null,
    remainder = 0,
    settle = null;
  const change = (delta) => {
    const before = this.volume;
    this.volume = clampVolume(before + delta);
    if (before === this.volume) return;
    this.change_by(this.volume - before);
    sonos.setVolume(this.volume, dragFrom);
    dragFrom = null;
  };
  this.change_volume = (delta) => {
    change(delta);
    this.updateView();
  };
  this.step = (delta) => {
    orthoplay_fadeMute.cancelForUserVol();
    dragFrom = this.volume;
    this.change_volume(delta);
  };

  let rect, previous, frame;
  const point = (event) => {
    rect ??= this.__node__.getBoundingClientRect();
    const pt = event.touches?.[0] ?? event;
    const x = (pt.clientX ?? pt.pageX - window.scrollX) - rect.left - rect.width / 2;
    const y = (pt.clientY ?? pt.pageY - window.scrollY) - rect.top - rect.height / 2;
    const scale = Math.min(rect.width, rect.height) / size;
    return { x, y, distance: Math.hypot(x, y) / (radius * scale) };
  };
  this.dragStart = (event) => {
    clearTimeout(settle);
    settle = null;
    this.incoming_volume = null;
    orthoplay_fadeMute.cancelForUserVol();
    dragging = true;
    dragFrom = this.volume;
    remainder = 0;
    window.volume_hud?.showVolume(false, true);
    this.wrapper.applyClass("interacting", true);
    rect = null;
    previous = point(event);
  };
  this.dragMove = (event) => {
    const a = previous,
      b = point(event);
    previous = b;
    if (!a.distance || !b.distance || b.distance < 0.3) return;
    // Signed angle between the two radii, without normalizing either vector.
    const angle = Math.atan2(a.x * b.y - a.y * b.x, a.x * b.x + a.y * b.y);
    const degrees = ((angle * 180) / Math.PI) * (b.distance > 0.6 ? 1 : b.distance);
    this.rotation = (this.rotation + degrees) % 360;
    remainder += degrees / 3;
    const delta = Math.trunc(remainder);
    remainder -= delta;
    if (delta) change(delta);
    if (!frame)
      frame = requestAnimationFrame(() => {
        frame = null;
        this.updateView();
      });
  };
  this.dragEnd = () => {
    dragging = false;
    dragFrom = null;
    this.wrapper.applyClass("interacting", false);
    clearTimeout(flushTimer);
    flushTimer = null;
    if (pending) client.group_change_volume(pending);
    pending = 0;
    this.updateView();
    settle = setTimeout(() => {
      window.volume_hud?.showVolume(false, false);
      settle = null;
      if (this.incoming_volume != null) {
        this.volume = this.incoming_volume;
        this.incoming_volume = null;
        this.updateView();
      }
    }, 200);
  };

  $.subscribeEvent("sonos-sync-changed", () => {
    updateSync();
    this.updateView();
  });
  $.subscribeEvent("windowResize", () => {
    rect = null;
    updateSync();
  });
  $.subscribeEvent("setColor", (index) => {
    this._outer.elm.setAttribute("fill", window.fill_colors[index]);
    this._inner.elm.setAttribute("fill", window.text_colors[index]);
  });
  let accessTimer;
  $.subscribeEvent("volumeUpdated", (volume, sid) => {
    if (orthoplay_fadeMute.shouldSuppress(volume)) return;
    if (dragging || settle != null) this.incoming_volume = volume;
    else {
      this.rotation = (this.rotation + 3 * (volume - this.volume)) % 360;
      this.volume = volume;
      this.updateView();
    }
    const remote = player.speaker?.clients[sid];
    if (!remote || sid === player.speaker.sid) return;
    const color = window.fill_colors[remote.color_index];
    this._access.elm.setAttribute("fill", color);
    this._access.elm.setAttribute("stroke", color);
    this.wrapper.addClass("accessing");
    clearTimeout(accessTimer);
    accessTimer = setTimeout(() => this.wrapper.removeClass("accessing"), 500);
  });
}
