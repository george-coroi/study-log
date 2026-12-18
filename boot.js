// Starts Orbit. The app is written in Rust and compiled to WebAssembly (wasm/, built by rust/build.sh), motion,
// the Exercise Book grid and cloud sync included. firebase-config.js is settings, not code, and loads first.
// app.js is the same app in plain JavaScript, used only where WebAssembly cannot run (very old browsers, iPhone
// Lockdown Mode). It brings its own motion, grid and sync scripts, loaded after it, because cloud.js calls
// window.studyLogData and the other functions app.js sets up.
var V = '66ba7c3203';   // rust/build.sh writes each build's hash here, so a new build never mixes with a cached old one

function load(src) {
  return new Promise(function (ok, fail) {
    var s = document.createElement('script');
    s.src = src; s.onload = ok; s.onerror = fail;
    document.body.appendChild(s);
  });
}

async function start() {
  await load('firebase-config.js').catch(function () {});
  try {
    var glue = await import('./wasm/orbit.js?v=' + V);
    var bytes = await (await fetch('wasm/orbit_bg.wasm?v=' + V)).arrayBuffer();
    await glue.default({ module_or_path: await WebAssembly.compile(bytes) });
  } catch (e) {
    // A RuntimeError means the app started and then failed; running the JavaScript copy too would bind every button twice.
    if (typeof WebAssembly === 'object' && e instanceof WebAssembly.RuntimeError) { console.error('Orbit:', e); return; }
    console.warn('Orbit: WebAssembly is not available here, so the JavaScript version is running.', e);
    await load('sprites.js');
    await load('app.js');
    for (var src of ['motion.js', 'cloud.js', 'grid-snap.js']) await load(src);
  }
}
start();
