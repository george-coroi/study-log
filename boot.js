// Starts Orbit. The app is written in Rust and compiled to WebAssembly (wasm/, built by rust/build.sh).
// firebase-config.js is settings, not code, and loads first so cloud sync can read it.
var V = '9b6562467f';   // rust/build.sh writes each build's hash here, so a new build never mixes with a cached old one

function load(src) {
  return new Promise(function (ok, fail) {
    var s = document.createElement('script');
    s.src = src; s.onload = ok; s.onerror = fail;
    document.body.appendChild(s);
  });
}

// A browser that cannot run WebAssembly (very old, or iPhone Lockdown Mode) gets a short note instead of the app.
function unsupported() {
  var box = document.createElement('div'), h = document.createElement('h1'), p = document.createElement('p');
  box.className = 'unsupported'; box.setAttribute('role', 'alert');
  h.textContent = 'Orbit cannot run in this browser';
  p.textContent = 'Orbit needs WebAssembly. Update your browser, or on an iPhone with Lockdown Mode turned on, exclude this site from Lockdown Mode in Settings.';
  box.appendChild(h); box.appendChild(p);
  document.body.appendChild(box);
}

async function start() {
  await load('firebase-config.js').catch(function () {});
  try {
    var glue = await import('./wasm/orbit.js?v=' + V);
    var bytes = await (await fetch('wasm/orbit_bg.wasm?v=' + V)).arrayBuffer();
    await glue.default({ module_or_path: await WebAssembly.compile(bytes) });
  } catch (e) {
    // A RuntimeError means the app started and then failed: leave what it drew and report it.
    if (typeof WebAssembly === 'object' && e instanceof WebAssembly.RuntimeError) { console.error('Orbit:', e); return; }
    console.error('Orbit: WebAssembly is not available here.', e);
    unsupported();
  }
}
// Film grain for the Swiss look's background: true random noise drawn once, so it has no pattern or grid.
// It is made at the screen's pixel density and handed to the CSS as --sw-grain-img.
function filmGrain() {
  try {
    // One grain per physical pixel (an iPhone is 3x), so it is never scaled up into soft blotches.
    var dpr = Math.max(1, Math.round(Math.min(window.devicePixelRatio || 1, 3))), css = 256, n = css * dpr;
    var c = document.createElement('canvas'); c.width = c.height = n;
    var ctx = c.getContext('2d'), img = ctx.createImageData(n, n), d = img.data;
    var g = new Float32Array(n * n), b = new Float32Array(n * n), x, y;
    for (x = 0; x < g.length; x++) g[x] = Math.random() + Math.random() + Math.random() - 1.5;   // roughly bell-shaped, like silver grain
    // A small Gaussian blur (1-2-1 kernel) softens each grain into its neighbours, like film rather than digital noise.
    // It wraps at the edges, so the tile still repeats seamlessly.
    for (y = 0; y < n; y++) for (x = 0; x < n; x++) {
      var l = (x + n - 1) % n, r = (x + 1) % n, u = ((y + n - 1) % n) * n, m = y * n, dn = ((y + 1) % n) * n;
      b[m + x] = (g[u + l] + 2 * g[u + x] + g[u + r] + 2 * g[m + l] + 4 * g[m + x] + 2 * g[m + r] + g[dn + l] + 2 * g[dn + x] + g[dn + r]) / 16;
    }
    for (x = 0, y = 0; x < b.length; x++, y += 4) {
      // each grain is a faint white or black speck, so no blend mode is needed (Safari draws those at low resolution)
      d[y] = d[y + 1] = d[y + 2] = b[x] > 0 ? 255 : 0; d[y + 3] = Math.min(255, Math.abs(b[x]) * 24);
    }
    ctx.putImageData(img, 0, 0);
    c.toBlob(function (b) {
      if (!b) return;
      var s = document.createElement('style');
      s.textContent = ':root{--sw-grain-img:url(' + URL.createObjectURL(b) + ');--sw-grain-size:' + css + 'px}';
      document.head.appendChild(s);
    });
  } catch (e) {}
}
filmGrain();
start();
