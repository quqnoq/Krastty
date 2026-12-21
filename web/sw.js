// Jaringan lebih dulu, cache dipakai saat offline.
const CACHE = 'krastty-v3';
const ASSETS = ['./', './index.html', './krastty.js', './krastty_bg.wasm', './style.css', './bridge.js', './manifest.json', './icon-192.png', './icon-512.png'];
const SCANNER = 'https://cdnjs.cloudflare.com/ajax/libs/html5-qrcode/2.3.8/html5-qrcode.min.js';

self.addEventListener('install', e => e.waitUntil(
  caches.open(CACHE).then(async c => {
    await c.addAll(ASSETS);
    try { await c.put(SCANNER, await fetch(SCANNER, { mode: 'no-cors' })); } catch (_) {}
  }).then(() => self.skipWaiting())
));

self.addEventListener('activate', e => e.waitUntil(
  caches.keys()
    .then(keys => Promise.all(keys.filter(k => k !== CACHE).map(k => caches.delete(k))))
    .then(() => self.clients.claim())
));

self.addEventListener('fetch', e => {
  if (e.request.method !== 'GET') return;
  e.respondWith(
    fetch(e.request).then(res => {
      if (res.ok || res.type === 'opaque') {
        const copy = res.clone();
        caches.open(CACHE).then(c => c.put(e.request, copy));
      }
      return res;
    }).catch(() => caches.match(e.request))
  );
});
