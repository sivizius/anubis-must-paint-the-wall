// Service worker of the Rust/WebAssembly version: makes the game work offline
// once it has been opened.
//
// Strategy "stale while revalidate", as in the JavaScript version: answer from
// the cache straight away, and fetch a fresh copy in the background for the
// next visit. The cache name differs from the JavaScript version's, so both can
// live side by side while the WASM version is a preview at /rust/.

const CACHE = "anubis-must-paint-the-wall-wasm";

const APP_FILES = [
  "./",
  "./index.html",
  "./game_web.js",
  "./game_web_bg.wasm",
  "./style.css",
  "./manifest.webmanifest",
  "./icons/icon.svg",
  "./icons/icon-192.png",
  "./icons/icon-512.png",
  "./icons/apple-touch-icon.png"
];

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches
      .open(CACHE)
      .then((cache) => cache.addAll(APP_FILES))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(self.clients.claim());
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET" || new URL(request.url).origin !== self.location.origin) return;

  event.respondWith(
    caches.open(CACHE).then(async (cache) => {
      const cached = await cache.match(request, { ignoreSearch: true });
      const fresh = fetch(request)
        .then((response) => {
          if (response.ok) cache.put(request, response.clone());
          return response;
        })
        .catch(() => cached ?? Response.error());
      if (cached) {
        event.waitUntil(fresh);
        return cached;
      }
      return fresh;
    })
  );
});
