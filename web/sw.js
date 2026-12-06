const CACHE_NAME = 'ilumina-v5';
const BASE_PATH = new URL('./', self.location.href).pathname;
const ASSETS_TO_CACHE = [
  '',
  'index.html',
  'style.css',
  'manifest.json',
  'ilumina.js',
  'ilumina_bg.wasm',
  'imgs/Gemini_Generated_Image_tw9nettw9nettw9n.jpeg',
  'imgs/Gemini_Generated_Image_bxh6uebxh6uebxh6.jpeg',
  'imgs/Gemini_Generated_Image_3a2hf43a2hf43a2h.jpeg',
  'imgs/Gemini_Generated_Image_au1keyau1keyau1k.jpeg',
  'imgs/Gemini_Generated_Image_3ghuvc3ghuvc3ghu.jpeg',
  'imgs/Gemini_Generated_Image_s3wuf3s3wuf3s3wu.jpeg',
].map(asset => `${BASE_PATH}${asset}`);

// Install event: cache assets
self.addEventListener('install', event => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE_NAME);
      await Promise.all(ASSETS_TO_CACHE.map(async asset => {
        const response = await fetch(new Request(asset, { cache: 'reload' }));
        if (!response.ok) {
          throw new Error(`Failed to cache ${asset}: ${response.status}`);
        }
        await cache.put(asset, response);
      }));
      await self.skipWaiting();
    })()
  );
});

// Activate event: clean up old caches
self.addEventListener('activate', event => {
  console.log('Service Worker activando...');
  event.waitUntil(
    caches.keys().then(cacheNames => {
      return Promise.all(
        cacheNames.map(cacheName => {
          if (cacheName !== CACHE_NAME) {
            console.log('Borrando cache antigua:', cacheName);
            return caches.delete(cacheName);
          }
        })
      );
    }).then(() => self.clients.claim())
  );
});

// Fetch event: network-first with cache fallback
self.addEventListener('fetch', event => {
  const { request } = event;
  
  // Skip cross-origin requests
  if (!request.url.startsWith(self.location.origin)) {
    return;
  }

  // For WASM and static assets: cache-first
  if (request.url.includes('.wasm') || 
      request.url.endsWith('.css') || 
      request.url.endsWith('.js')) {
    event.respondWith(
      caches.match(request).then(response => {
        if (response) {
          return response;
        }
        return fetch(request).then(response => {
          if (!response || response.status !== 200 || response.type === 'error') {
            return response;
          }
          const responseToCache = response.clone();
          caches.open(CACHE_NAME).then(cache => {
            cache.put(request, responseToCache);
          });
          return response;
        }).catch(() => {
          // Network error: try cache
          return caches.match(request).then(cachedResponse => {
            return cachedResponse || new Response('Offline', { status: 503 });
          });
        });
      })
    );
    return;
  }

  // For HTML: network-first
  if (request.method === 'GET') {
    event.respondWith(
      fetch(request).then(response => {
        if (!response || response.status !== 200) {
          return response;
        }
        const responseToCache = response.clone();
        caches.open(CACHE_NAME).then(cache => {
          cache.put(request, responseToCache);
        });
        return response;
      }).catch(() => {
        return caches.match(request).then(cachedResponse => {
          return cachedResponse || new Response('Offline', { status: 503 });
        });
      })
    );
    return;
  }
});

// Push notification (optional)
self.addEventListener('push', event => {
  const data = event.data?.json?.() ?? {};
  const options = {
    body: data.body || 'Ilumina',
    icon: '/ilumina/icon-192x192.png',
    badge: '/ilumina/badge-72x72.png',
  };
  
  event.waitUntil(
    self.registration.showNotification(data.title || 'Ilumina', options)
  );
});
