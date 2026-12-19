// Starts Orbit. The app is written in Rust and compiled to WebAssembly (wasm/, built by rust/build.sh).
// firebase-config.js is settings, not code, and loads first so cloud sync can read it.
var V = '84af6233cc';   // rust/build.sh writes each build's hash here, so a new build never mixes with a cached old one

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
start();
