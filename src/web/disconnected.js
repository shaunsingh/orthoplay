function Disconnected(app) {
  const manager = app.connection_manager;
  let timer;
  this.clearTimeout = () => clearTimeout(timer);
  this.html = $.makebuilder(() => {
    const host = () => orthoplay_ls("orthoplay_last_ip") || "OD-11.local";
    const label = $($.span("disconnected"));
    const bar = $(
      $.div(".row.orthobar.disconnected.clickable.hidden", $.div(".heading.cloudtitle.nb", label)),
    );
    const hide = () => {
      this.clearTimeout();
      bar.show(false);
    };
    const show = (message) => {
      this.clearTimeout();
      timer = setTimeout(() => {
        if (!manager.isConnected()) {
          label.setText(`${message} (${host()}) · tap to retry`);
          bar.show(true);
        }
      }, 1500);
    };
    $.subscribeEvent("show-disconnected-bar", (visible, missing) => {
      if (visible) show(missing ? "no speaker found" : "reconnecting");
      else hide();
    });
    manager.bindEvent("speakerConnected", this, hide);
    manager.bindEvent("allSpeakersLost", this, () => show("disconnected"));
    bar.onClick(this, (event) => {
      event.stopPropagation();
      label.setText(`scanning (${host()})...`);
      manager.disabled = false;
      manager.scan();
    });
    return bar.elm;
  });
}
