function KeyManager(app) {
  document.onkeydown = (event) => {
    const { target, keyCode: key, shiftKey } = event;
    if (
      event.metaKey ||
      event.ctrlKey ||
      event.altKey ||
      target.isContentEditable ||
      ["INPUT", "TEXTAREA", "SELECT"].includes(target.tagName)
    )
      return;
    const player = app.player;
    if (key === 27) {
      if (app.state === app.STATE_LOBBY) {
        event.preventDefault();
        const { currentScreen, first } = app.lobby;
        if (currentScreen && currentScreen !== first) app.lobby.pop();
        else if (app.connection_manager.isConnected()) app.showPlayer();
      } else if (app.state === app.STATE_PLAYER) {
        if (player.drawer.current) player.drawer.hideDrawer();
        $.dispatchEvent("showtoolmenu", false);
      }
      return;
    }
    if (app.state !== app.STATE_PLAYER || !window.client) return;
    if ([32, 37, 38, 39, 40].includes(key)) event.preventDefault();
    switch (key) {
      case 32:
        return player.play.click();
      case 37:
        return player.prev.click();
      case 39:
        return player.next.click();
      case 38:
        return player.orthoremote.step(shiftKey ? 1 : 2);
      case 40:
        return player.orthoremote.step(shiftKey ? -1 : -2);
      case 77:
        return player.toolbar.toggleMute();
      case 49:
        return player.eq.clickBass();
      case 50:
        return player.eq.clickMid();
      case 51:
        return player.eq.clickTreble();
      case 70:
        return player.toolbar.toggleFitView();
      case 83:
        return player.source.toggle();
      case 67:
        return player.drawer.showOrCloseColors();
    }
  };
}
