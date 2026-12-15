function bindTouchDrag(element, context, start, move, end, options) {
  let active = false;
  function listen(type, phase, callback) {
    const prevent = options.preventDefault || options[`preventDefault${phase}`];
    const stop = options.stopPropagation || options[`stopPropagation${phase}`];
    element.addEventListener(
      type,
      (event) => {
        if (phase === "Start") active = true;
        if (!active) return;
        if (phase === "Cancel") active = false;
        if (prevent && event.cancelable) event.preventDefault();
        if (stop) event.stopPropagation();
        const touch = event.touches[0];
        if (touch) {
          event.x = touch.clientX;
          event.y = touch.clientY;
        }
        callback.call(context, event);
      },
      { passive: !prevent },
    );
  }
  listen("touchstart", "Start", start);
  listen("touchmove", "Move", move);
  listen("touchend", "Cancel", end);
  listen("touchcancel", "Cancel", end);
}
