function Player(root) {
  this.root = root;
  this.speaker = null;
  this.connected = false;
  this.is_standalone = true;
  this.is_phonegap = this.is_phonegap_android = this.is_phonegap_ios = false;

  const media = navigator.mediaSession;
  let source,
    track,
    playing = false,
    restricted = false;
  function updateMedia() {
    const song = track?.getSong?.();
    const label = song && song !== "no title" ? song : source?.name;
    document.title = playing && label ? `${label} · orthoplay` : "orthoplay";
    if (!media) return;
    media.playbackState = playing ? "playing" : track || source ? "paused" : "none";
    if (!window.MediaMetadata) return;
    const title = track?.getTitle?.();
    const album = source?.name || "OD-11";
    media.metadata =
      !track && !source
        ? null
        : new MediaMetadata({
            title: title || album,
            artist: track?.getArtist?.() || (title ? album : ""),
            album,
            artwork: [
              {
                src: "/assets/favicon/AppIcon144x144-ec9aec2e9b9d5c6c3187e38f06ae873f2c15364b69bc21febca562b78d3aafbf.png",
                sizes: "144x144",
                type: "image/png",
              },
            ],
          });
  }

  const bindMedia = () => {
    if (!media?.setActionHandler) return;
    const stop = () => client.playback_stop();
    const actions = {
      play: () => client.playback_start(),
      pause: stop,
      stop,
      previoustrack: this.prev.click,
      nexttrack: this.next.click,
      seekbackward: ({ seekOffset = 15 } = {}) => this.prev.seek(-seekOffset),
      seekforward: ({ seekOffset = 15 } = {}) => this.next.seek(seekOffset),
      seekto: ({ seekTime }) => {
        if (
          !restricted &&
          source?.supports_seek &&
          track?.duration_ms > 0 &&
          Number.isFinite(seekTime)
        ) {
          client.track_seek(Math.max(0, Math.min(1, (1000 * seekTime) / track.duration_ms)));
        }
      },
    };
    for (const [name, action] of Object.entries(actions)) {
      try {
        media.setActionHandler(name, (details) => {
          if (window.client) action(details);
        });
      } catch (error) {
        if (error.name !== "NotSupportedError" && !(error instanceof TypeError)) throw error;
      }
    }
  };

  this.html = $.makebuilder(() => {
    const Player = Orthoplay.Player;
    this._draglayer = new Player.DragLayer();
    this._factoryreset = new Player.FactoryResetDialogue();
    this._toolmenu = new Player.ToolMenuDialogue();
    this.toolbar = new Player.Toolbar(root, t("player.toolbar.header"), false);
    this.orthoremote = new Player.Orthoremote(this);
    this.play = new Player.Play(this);
    this.source = new Player.Source(this);
    this.drawer = new Player.Drawer(this);
    this.prev = new Player.Prev(this);
    this.next = new Player.Next(this);
    this.color = new Player.Color(this);
    this.eq = new Player.EQ(this);
    this._player = $.div(
      ".player.disconnected",
      $.div(".row.menu-spacer", ""),
      $.div(".area-orthoremote.speaker-ui", this.orthoremote),
      $.div(
        ".area-widgets.speaker-ui",
        this.play,
        this.source,
        this.drawer,
        this.prev,
        this.next,
        this.color,
        this.eq,
      ),
      $.div(
        ".area-transport.speaker-ui.black.hidden-normal",
        new Player.Transport(this, "transportsmall"),
      ),
      $.div(".area-transport.speaker-ui.black", new Player.Transport(this, "transport")),
      (this.playlist = new Player.Playlist(this)),
      (this.groups = new Player.Groups(this)),
    );
    const wrapper = $.div(
      ".player-wrapper.hidden",
      this._draglayer,
      this._factoryreset,
      this._toolmenu,
      $.div(this.toolbar, this._player),
    );
    this._draglayer.setupDragEvents(wrapper);
    bindMedia();
    return wrapper;
  });

  $.subscribeEvent("switchTrack", (next) => {
    track = next;
    updateMedia();
  });
  $.subscribeEvent("source-changed", (next, blocked) => {
    if (source?.id !== next?.id) track = null;
    source = next;
    restricted = blocked;
    updateMedia();
  });
  $.subscribeEvent("playing", (active) => {
    playing = active;
    updateMedia();
  });
  $.subscribeEvent("pos", (fraction) => {
    if (!media?.setPositionState || !source?.supports_track_position || !Number.isFinite(fraction))
      return;
    const duration = track?.duration_ms / 1000;
    if (duration > 0 && Number.isFinite(duration)) {
      media.setPositionState({
        duration,
        playbackRate: 1,
        position: duration * Math.max(0, Math.min(1, fraction)),
      });
    }
  });
  root.connection_manager.bindEvent("allSpeakersLost", this, () => {
    playing = false;
    track = source = null;
    updateMedia();
  });

  this.show = () => $(this.__node__).removeClass("hidden");
  this.hide = () => $(this.__node__).addClass("hidden");
  let disconnectTimer;
  let updating = false;
  const renderConnection = () =>
    $(this._player).applyClass("disconnected", updating || !this.connected);
  $.subscribeEvent("speaker_software_update", (active) => {
    updating = active;
    renderConnection();
  });
  this.groupJoined = () => {
    clearTimeout(disconnectTimer);
    this.connected = true;
    renderConnection();
  };
  const setSpeaker = (speaker) => {
    // Two-argument bindEvent uses the emitter as owner. Avoid retaining past
    // speakers in the long-lived player's __binds__ list.
    this.speaker?.unbindEvent("groupJoined", this.speaker, this.groupJoined);
    this.speaker = speaker;
    speaker?.bindEvent("groupJoined", this.groupJoined);
  };
  root.connection_manager.bindEvent("speakerConnected", this, setSpeaker);
  root.connection_manager.bindEvent("speakerDisconnected", this, () => {
    setSpeaker(null);
    updating = false;
    this.connected = false;
    clearTimeout(disconnectTimer);
    disconnectTimer = setTimeout(renderConnection, 500);
  });
}
