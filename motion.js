// Motion for the JavaScript build (the Rust build has the same in rust/src/motion.rs). It watches the page and adds the small movements that make
// changes easy to follow; the app works the same without it.
//  - The pressed option in a single-choice group glides to the new one: the leading edge moves first, the back follows.
//  - Sheets grow out of the button that opened them.
//  - Buttons marked data-hold confirm only after being held down; letting go early drains the fill back.
//  - In the Swiss look, light follows the pointer across glass panels and the main button leans toward the pointer;
//    in Chromium each glass panel also gets a map that bends the gradient along its edges.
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
  // --px/--py say where the pointer is over a panel (the light on its glass drifts there); --mag-x/--mag-y nudge the main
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
    var b = on ? t.closest('.block, .sidebar') : null;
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

  // ---------- Swiss look: glass panels that bend the gradient along their edges (Chromium) ----------
  // Like Apple's Liquid Glass: the middle of a pane is flat and clear, and its rim bends what is behind it. The bend is
  // a displacement map drawn at the panel's own size, so the band of bent colour is the same width on every panel
  // whatever its shape. Red rises from left to right and green from top to bottom; a blurred mid-grey rect covers the
  // middle, where nothing moves. Near an edge the map pulls colour from further inside the pane. --lg on a panel names
  // its filter; panels of the same size share one, and a filter no panel uses is removed.
  var NS = 'http://www.w3.org/2000/svg', lensHome = document.getElementById('lens'), lensUse = {}, lensOf = new WeakMap(), lensSeen = new WeakSet(), lensRO = null;
  function lensMap(w, h, r, b) {
    return "<svg xmlns='http://www.w3.org/2000/svg' width='" + w + "' height='" + h + "'><defs>" +
      "<linearGradient id='r' x2='1'><stop stop-color='#000'/><stop offset='1' stop-color='#f00'/></linearGradient>" +
      "<linearGradient id='g' x2='0' y2='1'><stop stop-color='#000'/><stop offset='1' stop-color='#0f0'/></linearGradient>" +
      "<filter id='b' x='-20%' y='-20%' width='140%' height='140%'><feGaussianBlur stdDeviation='" + b / 2 + "'/></filter></defs>" +
      "<rect width='" + w + "' height='" + h + "' fill='url(#r)'/><rect width='" + w + "' height='" + h + "' fill='url(#g)' style='mix-blend-mode:screen'/>" +
      "<rect x='" + b + "' y='" + b + "' width='" + (w - 2 * b) + "' height='" + (h - 2 * b) + "' rx='" + Math.max(0, r - b / 2) + "' fill='#808000' filter='url(#b)'/></svg>";
  }
  function lensMake(id, w, h, r) {
    var b = Math.round(Math.max(8, Math.min(20, Math.min(w, h) / 6)));
    var f = document.createElementNS(NS, 'filter'), img = document.createElementNS(NS, 'feImage'), d = document.createElementNS(NS, 'feDisplacementMap');
    f.id = id; [['x', '0'], ['y', '0'], ['width', '100%'], ['height', '100%'], ['color-interpolation-filters', 'sRGB']].forEach(function (a) { f.setAttribute(a[0], a[1]); });
    [['x', '0'], ['y', '0'], ['width', '100%'], ['height', '100%'], ['preserveAspectRatio', 'none'], ['result', 'map'], ['href', 'data:image/svg+xml,' + encodeURIComponent(lensMap(w, h, r, b))]].forEach(function (a) { img.setAttribute(a[0], a[1]); });
    [['in', 'SourceGraphic'], ['in2', 'map'], ['scale', String(-3 * b)], ['xChannelSelector', 'R'], ['yChannelSelector', 'G']].forEach(function (a) { d.setAttribute(a[0], a[1]); });
    f.appendChild(img); f.appendChild(d); lensHome.parentNode.appendChild(f);
  }
  function lensFit(el, w, h) {
    var old = lensOf.get(el) || '', id = '';
    if (w > 0 && h > 0 && swiss()) {
      w = Math.round(w); h = Math.round(h);
      var r = Math.round(parseFloat(getComputedStyle(el).borderTopLeftRadius) || 0);
      id = 'lg-' + w + '-' + h + '-' + r;
      if (id !== old && !lensUse[id]) lensMake(id, w, h, r);
    }
    if (id === old) return;
    if (id) { lensUse[id] = (lensUse[id] || 0) + 1; el.style.setProperty('--lg', 'url(#' + id + ')'); lensOf.set(el, id); }
    else { el.style.removeProperty('--lg'); lensOf.delete(el); }
    if (old && !--lensUse[old]) { var f = document.getElementById(old); if (f) f.remove(); delete lensUse[old]; }
  }
  function lensScan(again) {
    document.querySelectorAll('.block, .sidebar').forEach(function (el) {
      if (lensSeen.has(el) && !again) return;
      lensSeen.add(el); lensRO.unobserve(el); lensRO.observe(el, { box: 'border-box' });   // observing reports the size at once
    });
  }
  if (document.documentElement.hasAttribute('data-lens') && lensHome && window.ResizeObserver) {
    lensRO = new ResizeObserver(function (list) {
      list.forEach(function (e) { var s = e.borderBoxSize && e.borderBoxSize[0]; lensFit(e.target, s ? s.inlineSize : e.contentRect.width, s ? s.blockSize : e.contentRect.height); });
    });
    var soon = 0;
    new MutationObserver(function () { if (!soon) soon = setTimeout(function () { soon = 0; lensScan(false); }, 150); }).observe(document.body, { childList: true, subtree: true });
    new MutationObserver(function () { lensScan(true); }).observe(document.documentElement, { attributes: true, attributeFilter: ['data-skin', 'data-look'] });
    lensScan(false);
  }
})();
