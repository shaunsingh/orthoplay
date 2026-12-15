function trackButton(direction) {
  const back = direction === "prev";
  return function TrackButton(player) {
    this.player = player;
    this._position = 0;
    let source, track, restricted, tile;
    const refresh = () => {
      this.isSeek = !!(
        source?.supports_seek &&
        track?.url?.startsWith("spotify:episode") &&
        track.duration_ms > 0
      );
      if (!tile) return;
      const active = !restricted && (this.isSeek || !!source?.supports_skip);
      this._btn.applyClass("hidden", this.isSeek);
      this._seek.applyClass("hidden", !this.isSeek);
      tile.applyClass("clickable", active);
      tile.applyClass("inactive", !active);
    };
    this.html = $.makebuilder(() => {
      this._svg = $.div(".svgwrap");
      const node = $.div(back ? ".button.line-br.prev" : ".button.line-b.next", this._svg);
      this._svg.innerHTML = Asset.unpack_svg(direction);
      const svg = svgUtils(this._svg);
      this._btn = $(svg.find("btn").elm);
      this._seek = $(svg.find("seek").elm);
      tile = $(node);
      node.onclick = this.click;
      refresh();
      return node;
    });
    this.seek = (seconds = back ? -15 : 15) => {
      if (restricted || !source?.supports_seek || !(track?.duration_ms > 0)) return;
      const position = this._position + (seconds * 1000) / track.duration_ms;
      client.track_seek(Math.max(0, Math.min(1, position)));
    };
    this.click = () => {
      if (!tile.hasClass("clickable")) return;
      tile.addClass("clicked");
      setTimeout(() => tile.removeClass("clicked"), 100);
      if (this.isSeek) this.seek();
      else if (back) client.track_skip_to_prev();
      else client.track_skip_to_next();
    };
    $.subscribeEvent("source-changed", (next, blocked) => {
      source = next;
      restricted = blocked;
      refresh();
    });
    $.subscribeEvent("switchTrack", (next) => {
      track = next;
      this._position = 0;
      refresh();
    });
    $.subscribeEvent("pos", (position) => {
      this._position = position;
    });
  };
}
