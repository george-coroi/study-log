// Starts the Rust build of Orbit (wasm/), then the scripts that talk to it.
// cloud.js calls window.studyLogData and friends, so it must wait until the app has set them.
import init from './wasm/orbit.js';

function load(src) {
  return new Promise(function (ok, fail) {
    var s = document.createElement('script');
    s.src = src; s.onload = ok; s.onerror = fail;
    document.body.appendChild(s);
  });
}

init()
  .then(async function () { for (var src of ['firebase-config.js', 'cloud.js', 'grid-snap.js']) await load(src); })
  .catch(function (e) { console.error('Orbit:', e); });
