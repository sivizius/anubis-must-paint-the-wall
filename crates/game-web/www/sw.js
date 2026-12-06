// Service worker: makes the game work offline once it has been opened.
//
// Strategy "stale while revalidate": answer from the cache straight away (so
// the game starts instantly and offline), and fetch a fresh copy in the
// background for the next visit. New versions therefore arrive by themselves,
// one visit later. Caches of older versions (such as the JavaScript version of
// v1.0.0, which had a different cache) are deleted on activation.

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
  event.waitUntil(
    caches
      .keys()
      .then((names) => Promise.all(names.filter((name) => name !== CACHE).map((name) => caches.delete(name))))
      .then(() => self.clients.claim())
  );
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
