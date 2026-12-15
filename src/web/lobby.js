function First(lobby) {
  this.lobby = lobby;
  this.showScan = false;
  this.setVisible = Orthoplay.Lobby.buildSetVisible();
  this.html = $.makebuilder(() => {
    const manager = orthoplay.connection_manager;
    function link(label, action) {
      const item = $.div(".fold.l1", $.p(".link", label));
      item.onclick = (event) => {
        event.stopPropagation();
        action();
      };
      return item;
    }
    this._connect_ip = link("connect by ip", orthoplay_connectIp);
    this._install = link(t("lobby.first.install"), () => lobby.showInstallScreen());
    this._guides = link(t("lobby.first.guides"), () =>
      window.open("https://teenageengineering.com/guides/od-11", "_blank"),
    );
    this._scan = link(t("lobby.first.scan"), () => {
      orthoplay.background_scanning = false;
      if (!manager.is_scanning) return manager.scan();
      $.dispatchEvent("lobby-scanner", "scanning");
      $.dispatchEvent("lobby-showsubcontent-image", "NONE");
      setTimeout(
        () => $.dispatchEvent("lobby-showsubcontent", Orthoplay.Lobby.Subcontent.Scanning),
        1000,
      );
    });
    $(this._scan).addClass("ed");
    $.subscribeEvent("lobby-updatecontent", this.updateContent);
    manager.bindEvent("speakerConnected", this, () => {
      this.showScan = false;
      this.updateContent();
    });
    manager.bindEvent("speakerDisconnected", this, () => {
      this.showScan = true;
      this.updateContent();
    });
    return $.div(
      ".inline",
      $.br(),
      $.br(),
      this._connect_ip,
      this._install,
      this._guides,
      this._scan,
    );
  });
  this.willAppear = () => {
    $.dispatchEvent("lobby-showdefaultsubcontent", null, { prio: 99, resetprio: 0 });
    this.updateContent();
  };
  this.willDisappear = () => this.updateContent();
  this.updateContent = (state) => {
    if (orthoplay.connection_manager.isConnected()) {
      $.dispatchEvent("lobby-showdefaultsubcontent", Orthoplay.Lobby.Subcontent.SpeakerFound);
    }
    if (state === "no_speaker_found") this.showScan = true;
    $(this._scan).applyClass("ed", !this.showScan);
  };
}
