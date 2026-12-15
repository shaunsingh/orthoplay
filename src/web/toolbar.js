function Toolbar(app, title, standalone) {
  const manager = app.connection_manager;
  let spotify = false;
  let fit = orthoplay_ls("orthoplay_view") !== "full";
  const mobile = () => window.innerWidth <= 800;

  function group() {
    const active = manager.active_speaker;
    if (!active) return [];
    const members = Object.values(manager.groups?.[active.group_id]?.speakers ?? {});
    return members.length ? members : [active];
  }

  const updateStatus = () => {
    const muted = group().some((speaker) => speaker.muted);
    const synced = orthoplay_sonos.enabled;
    const icon = $(this._view_icon);
    icon.applyClass("muted", muted);
    icon.applyClass("spotify", spotify);
    icon.applyClass("sync", synced);
    const action = muted ? "unmute" : "mute";
    const hint = mobile()
      ? `tap to ${action}`
      : `${fit ? "fit" : "full"} view (shift-click to ${action})`;
    this._view_link.setAttribute(
      "title",
      [hint, muted && "muted", synced ? "sonos sync" : spotify && "spotify"]
        .filter(Boolean)
        .join(" · "),
    );
  };
  const resize = () => {
    const height = this._orthobar.offsetHeight;
    if (height) document.documentElement.style.setProperty("--bar-h", `${height}px`);
    updateStatus();
  };
  const applyView = () => {
    $(document.body).applyClass("fit-view", fit);
    this._view_text.textContent = fit ? "full" : "fit";
  };
  this.toggleFitView = () => {
    fit = !fit;
    orthoplay_ls("orthoplay_view", fit ? "fit" : "full");
    applyView();
    $.dispatchEvent("windowResize");
  };
  this.toggleMute = () => {
    const speakers = group();
    const muted = !speakers.some((speaker) => speaker.muted);
    orthoplay_fadeMute.apply(speakers, muted, app.player?.orthoremote.volume ?? 0);
    updateStatus();
  };

  this.standalone = standalone;
  this.timeout = null;
  this.hasMessage = false;
  this.html = $.makebuilder(() => {
    this._tool_icon = Asset.unpack_svg_in_wrap(".tool-icon", "tool_icon");
    this._tool_icon_anim = Asset.unpack_svg_in_wrap(".tool-icon-anim", "tool_icon");
    this._tool_text = $.div(".tool-text.nb", "info\xa0\xa0");
    this._tool_link = $.div(".tool-link", this._tool_icon, this._tool_icon_anim, this._tool_text);
    this._title = $.div(".heading.title.nb", title);
    this._view_icon = Asset.unpack_svg_in_wrap(".view-icon", "tool_icon");
    this._view_text = $.div(".view-text.nb");
    this._view_link = $.div(".view-link.clickable", this._view_icon, this._view_text);
    this._orthobar = $.div(
      ".row.orthobar.line-b.clickable",
      this._tool_link,
      this._title,
      new Orthoplay.Player.Toolbar.Alert(this),
      this._view_link,
    );
    this._orthobar.onclick = (event) => {
      event.stopPropagation();
      app.showLobby();
    };
    this._tool_link.onclick = (event) => {
      event.stopPropagation();
      const link = $(this._tool_link);
      link.addClass("active");
      $.dispatchEvent("showtoolmenu", true, () => link.removeClass("active"));
    };
    if (!$.isTouch())
      this._tool_link.onmouseenter = () => {
        const icon = $(this._tool_icon_anim);
        if (icon.hasClass("turnpage")) return;
        icon.addClass("turnpage");
        setTimeout(() => icon.removeClass("turnpage"), 1000);
      };
    this._view_link.onclick = (event) => {
      event.stopPropagation();
      if (event.shiftKey || mobile()) this.toggleMute();
      else this.toggleFitView();
    };
    applyView();
    updateStatus();
    setTimeout(resize, 0);
    manager.bindEvent("speakerConnected", this, updateStatus);
    manager.bindEvent("allSpeakersLost", this, () => {
      spotify = false;
      updateStatus();
    });
    $.subscribeEvent("speaker-state", updateStatus);
    $.subscribeEvent("sonos-sync-changed", updateStatus);
    $.subscribeEvent("source-changed", (source) => {
      spotify = source?.id === 1;
      updateStatus();
    });
    $.subscribeEvent("windowResize", resize);
    return $.div(
      ".orthoheader",
      $.div(".row.orthobar.autocollapse", new Orthoplay.Player.Toolbar.Disconnected(app)),
      this._orthobar,
    );
  });
  this.setLedColor = this.notifyShowingLogout = () => {};
  this.setBlink = (color) => $(this._orthobar).addClass(color);
  this.removeBlink = () => {
    const bar = $(this._orthobar);
    bar.removeClass("grey");
    bar.removeClass("red");
  };
  this.showMessage = (visible) => $(this._orthobar).applyClass("show-message", visible);
}
