// Motion shared by the Rust and JavaScript builds. It watches the page and adds the small movements that make
// changes easy to follow; the app works the same without it.
//  - The pressed option in a single-choice group glides to the new one: the leading edge moves first, the back follows.
//  - Sheets grow out of the button that opened them.
//  - Buttons marked data-hold confirm only after being held down; letting go early drains the fill back.
//  - In the Swiss look, light follows the pointer across glass panels and the main button leans toward the pointer.
// Each movement is under 300 ms and can be interrupted. With reduced motion on, nothing moves: the glide and the
// grow are skipped, and the hold fill still shows how long is left.
(function () {
  'use strict';
  var calm = window.matchMedia('(prefers-reduced-motion: reduce)');
  window.orbitMotion = true;

  // ---------- tap pill glide ----------
  var ghosts = new WeakMap();
  function pressedIn(seg) { return seg.querySelectorAll(':scope > button[aria-pressed="true"]'); }
  function painted(cs) { return cs.backgroundImage !== 'none' || cs.backgroundColor !== 'rgba(0, 0, 0, 0)' || cs.boxShadow !== 'none'; }

  document.addEventListener('click', function (e) {
    if (calm.matches || !e.target.closest) return;
    var btn = e.target.closest('.seg > button');
    if (!btn) return;
    var seg = btn.parentElement, before = pressedIn(seg);
    if (before.length !== 1 || before[0] === btn) return;     // a multi-select group, or nothing changes
    var running = ghosts.get(seg);
    var from = (running || before[0]).getBoundingClientRect();  // start from wherever a glide in progress has got to
    requestAnimationFrame(function () {                          // the app has re-rendered by now, and nothing is painted yet
      var after = pressedIn(seg);
      if (seg.isConnected && after.length === 1 && after[0] !== before[0]) glide(seg, from, after[0]);
    });
  }, true);

  function glide(seg, from, to) {
    var old = ghosts.get(seg);
    if (old) { old.remove(); ghosts.delete(seg); old.to.classList.remove('glide-to'); }
    var cs = getComputedStyle(to);
    if (!painted(cs)) return;                                     // looks with no thumb (ASCII) have nothing to move
    var s = seg.getBoundingClientRect(), t = to.getBoundingClientRect();
    var ox = s.left + seg.clientLeft, oy = s.top + seg.clientTop, w = seg.clientWidth;
    var g = document.createElement('span');
    g.className = 'seg-ghost'; g.setAttribute('aria-hidden', 'true');
    g.style.cssText = 'top:' + (t.top - oy) + 'px;height:' + t.height + 'px;left:' + (t.left - ox) + 'px;right:' + (w - (t.right - ox)) + 'px;' +
      'background-color:' + cs.backgroundColor + ';background-image:' + cs.backgroundImage + ';box-shadow:' + cs.boxShadow + ';border-radius:' + cs.borderRadius + ';';
    g.to = to; seg.appendChild(g); ghosts.set(seg, g);
    to.classList.add('glide-to');
    var right = t.left > from.left, ease = 'cubic-bezier(0.32, 0.72, 0, 1)';
    var lead = { duration: 200, easing: ease }, tail = { duration: 230, delay: 50, easing: ease, fill: 'backwards' };
    var a = g.animate({ left: [(from.left - ox) + 'px', (t.left - ox) + 'px'] }, right ? tail : lead);
    var b = g.animate({ right: [(w - (from.right - ox)) + 'px', (w - (t.right - ox)) + 'px'] }, right ? lead : tail);
    Promise.all([a.finished, b.finished]).then(done, done);
    function done() {
      if (ghosts.get(seg) !== g) return;                          // a newer glide took over and cleaned up
      g.remove(); ghosts.delete(seg); to.classList.remove('glide-to');
    }
  }

  // ---------- sheets grow from what opened them ----------
  var last = { x: 0, y: 0, t: -1e9 };
  document.addEventListener('pointerdown', function (e) { last = { x: e.clientX, y: e.clientY, t: performance.now() }; }, true);
  document.addEventListener('keydown', function () { last.t = -1e9; }, true);   // a sheet opened from the keyboard grows from its centre
  new MutationObserver(function (list) {
    list.forEach(function (m) {
      var d = m.target;
      if (!d.open || !d.classList.contains('sheet')) return;
      d.style.transformOrigin = '';
      if (performance.now() - last.t > 1000 || innerWidth <= 720) return;   // opened from the keyboard, or a bottom sheet on a phone
      var r = d.getBoundingClientRect();
      d.style.transformOrigin = Math.round(last.x - r.left) + 'px ' + Math.round(last.y - r.top) + 'px';
    });
  }).observe(document.body, { subtree: true, attributes: true, attributeFilter: ['open'] });

  // ---------- hold to confirm ----------
  var HOLD_MS = 900;
  function holdBtn(e) { return e.target.closest && e.target.closest('[data-hold]'); }
  function start(b) {
    if (b.disabled || b.holdTimer) return;
    b.classList.add('holding');
    b.holdTimer = setTimeout(function () { stop(b); b.dispatchEvent(new Event('hold')); }, HOLD_MS);
  }
  function stop(b) { clearTimeout(b.holdTimer); b.holdTimer = 0; b.classList.remove('holding'); }
  document.addEventListener('pointerdown', function (e) { var b = holdBtn(e); if (b && e.button === 0) start(b); });
  ['pointerup', 'pointerleave', 'pointercancel'].forEach(function (ev) {
    document.addEventListener(ev, function (e) { var b = holdBtn(e); if (b) stop(b); }, true);
  });
  document.addEventListener('keydown', function (e) {
    var b = holdBtn(e);
    if (!b || (e.key !== ' ' && e.key !== 'Enter')) return;
    e.preventDefault(); if (!e.repeat) start(b);
  });
  document.addEventListener('keyup', function (e) { var b = holdBtn(e); if (b && (e.key === ' ' || e.key === 'Enter')) stop(b); });
  document.addEventListener('contextmenu', function (e) { if (holdBtn(e)) e.preventDefault(); });   // a long press on a phone
  document.addEventListener('close', function (e) { e.target.querySelectorAll && e.target.querySelectorAll('[data-hold]').forEach(stop); }, true);

  // ---------- Swiss look: liquid light, magnetic main buttons, refracting glass ----------
  // Only with a mouse or trackpad, and only when motion is allowed. Both effects are CSS variables the look reads:
  // --px/--py say where the pointer is over a panel (the timer's light drifts there); --mag-x/--mag-y nudge the main
  // button (at most 6px). Glass that bends what is behind it (backdrop-filter with an SVG filter) only renders in
  // Chromium, and CSS cannot test for that, so data-lens on the root turns it on there; elsewhere the glass blurs.
  if (/Chrome\//.test(navigator.userAgent)) document.documentElement.setAttribute('data-lens', '');
  var fine = window.matchMedia('(hover: hover) and (pointer: fine)');
  var pt = { x: 0, y: 0, el: null }, frame = 0, lit = null, mag = null;
  function swiss() { return document.documentElement.getAttribute('data-skin') === 'swiss'; }
  function clear(el, a, b) { if (el) { el.style.removeProperty(a); el.style.removeProperty(b); } }
  function paint() {
    frame = 0;
    var t = pt.el && pt.el.closest ? pt.el : null, on = t && swiss() && fine.matches && !calm.matches;
    var b = on ? t.closest('.block') : null;
    if (lit !== b) { clear(lit, '--px', '--py'); lit = b; }
    if (b) { var r = b.getBoundingClientRect(); b.style.setProperty('--px', Math.round(pt.x - r.left) + 'px'); b.style.setProperty('--py', Math.round(pt.y - r.top) + 'px'); }
    var m = on ? t.closest('.btn.primary:not(:disabled)') : null;
    if (mag !== m) { clear(mag, '--mag-x', '--mag-y'); mag = m; }
    if (m) {
      var q = m.getBoundingClientRect(), lean = function (d) { return Math.max(-6, Math.min(6, d * 0.2)).toFixed(1) + 'px'; };
      m.style.setProperty('--mag-x', lean(pt.x - q.left - q.width / 2)); m.style.setProperty('--mag-y', lean(pt.y - q.top - q.height / 2));
    }
  }
  document.addEventListener('pointermove', function (e) {
    pt.x = e.clientX; pt.y = e.clientY; pt.el = e.target;
    if (!frame && (lit || mag || swiss())) frame = requestAnimationFrame(paint);
  }, { passive: true });
  document.documentElement.addEventListener('pointerleave', function () { pt.el = null; if (!frame) frame = requestAnimationFrame(paint); });
})();
