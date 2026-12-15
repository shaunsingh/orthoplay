function SpeakerInfo(configurator) {
  const sonos = orthoplay_sonos;
  const fields = {};
  const effects = ["loudness", "trueplay"];
  let maxVolume = 100;
  let snapshot, request;

  function row(key, label, action) {
    const value = $($.div(action ? ".link" : "", "\xa0"));
    const element = $.div(".row", $.div(label), value);
    if (action)
      value.elm.onclick = (event) => {
        event.stopPropagation();
        return action();
      };
    fields[key] = { element, value };
    return element;
  }
  const text = (key, value) => fields[key].value.setText(`\xa0${value}`);
  function format(effect) {
    if (!effect?.total) return "-";
    if (!effect.on) return "off";
    return effect.on === effect.total ? "on" : `on (${effect.on}/${effect.total})`;
  }
  async function updateEffects(kind, on) {
    const pending = (request = sonos.dsp(kind, on));
    const state = await pending;
    if (request !== pending) return;
    request = null;
    snapshot = state;
    for (const key of effects) text(key, state?.ok ? format(state[key]) : "offline");
  }
  function effectRow(kind) {
    const element = row(kind, `sonos ${kind}`, () => {
      if (request || !snapshot?.[kind]?.total) return;
      const on = !snapshot[kind].on;
      text(kind, on ? "on" : "off");
      return updateEffects(kind, on);
    });
    $(element).addClass("sonos-row");
    return element;
  }
  this.refreshSonos = () => {
    const enabled = !!sonos.getUrl();
    for (const key of effects) $(fields[key].element).applyClass("hidden", !enabled);
    if (enabled && !request) return updateEffects();
  };
  this.html = $.makebuilder(() => {
    const table = $.div(
      ".tbl.info.line-br_b",
      row("serial", t("player.configurator.serial_number")),
      row("mcu", t("player.configurator.mcu_serial_number")),
      row("revision", t("player.configurator.software_version")),
      row("ip", t("player.configurator.ip_address")),
      row("ssid", t("player.configurator.ssid")),
      row("wifi", "wifi quality"),
      row("sleep", "auto sleep", () => {
        const speaker = configurator.speaker;
        client.speaker_set_sleep_enable(!speaker.sleep_enable, speaker.mac);
      }),
      row("max", "max volume", () => {
        const input = window.prompt("max volume (10-100):", String(maxVolume));
        if (!input?.trim()) return;
        const level = Number(input);
        if (Number.isInteger(level) && level >= 10 && level <= 100)
          client.group_set_max_volume(level);
      }),
      row("power", "power", () => {
        if (window.confirm("put OD-11 into standby?")) client.group_enter_standby();
      }),
      ...effects.map(effectRow),
    );
    text("power", "standby");
    text("max", maxVolume);
    $.subscribeEvent("maxVol", (level) => {
      maxVolume = level;
      text("max", level);
    });
    $.subscribeEvent("dev-telemetry", () => {
      if (configurator.speaker) this.updateView(configurator.speaker);
    });
    $.subscribeEvent("sonos-bridge-changed", () => {
      request = snapshot = null;
      if (!configurator._extras || !$(configurator._extras).hasClass("hidden")) this.refreshSonos();
    });
    return table;
  });
  this.updateView = (speaker) => {
    text("serial", speaker.box_serial);
    text("mcu", speaker.mcu_serial);
    text("revision", speaker.revision + (speaker.dev_svn_rev ? ` (${speaker.dev_svn_rev})` : ""));
    text("ip", speaker.ip);
    $(fields.ssid.element).applyClass("hidden", !speaker.ssid);
    if (speaker.ssid) text("ssid", speaker.ssid);
    text("wifi", speaker.wifi_quality == null ? "-" : `${speaker.wifi_quality}%`);
    text("sleep", speaker.sleep_enable === false ? "off" : "on");
  };
}
