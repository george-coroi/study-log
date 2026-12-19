// Starts Orbit. The app is written in Rust and compiled to WebAssembly (wasm/, built by rust/build.sh).
// firebase-config.js is settings, not code, and loads first so cloud sync can read it.
var V = 'd84a22ea9b';   // rust/build.sh writes each build's hash here, so a new build never mixes with a cached old one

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
    var css = 300, dpr = Math.min(window.devicePixelRatio || 1, 2), n = Math.round(css * dpr);
    var c = document.createElement('canvas'); c.width = c.height = n;
    var ctx = c.getContext('2d'), img = ctx.createImageData(n, n), d = img.data;
    for (var i = 0; i < d.length; i += 4) {
      var v = 128 + (Math.random() + Math.random() + Math.random() - 1.5) * 170;   // roughly bell-shaped, like silver grain
      d[i] = d[i + 1] = d[i + 2] = v; d[i + 3] = 255;
    }
    ctx.putImageData(img, 0, 0);
    c.toBlob(function (b) {
      if (!b) return;
      var s = document.createElement('style');
      s.textContent = ':root{--sw-grain-img:url(' + URL.createObjectURL(b) + ')}';
      document.head.appendChild(s);
    });
  } catch (e) {}
}
filmGrain();
start();
