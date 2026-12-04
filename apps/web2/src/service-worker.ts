/// <reference types="@sveltejs/kit" />
/// <reference no-default-lib="true"/>
/// <reference lib="esnext" />
/// <reference lib="webworker" />

import { version } from '$app/env';
import { assets, immutable } from '$app/manifest';

const sw = self as unknown as ServiceWorkerGlobalScope;
const CACHE = `humbled-os-${version}`;
const ASSETS = [...immutable, ...assets];

sw.addEventListener('install', (event) => {
	event.waitUntil(
		caches
			.open(CACHE)
			.then((cache) => cache.addAll(ASSETS))
			.then(() => sw.skipWaiting())
	);
});

sw.addEventListener('activate', (event) => {
	event.waitUntil(
		caches.keys().then(async (keys) => {
			for (const key of keys) {
				if (key !== CACHE) {
					await caches.delete(key);
				}
			}
			await sw.clients.claim();
		})
	);
});

sw.addEventListener('fetch', (event) => {
	if (event.request.method !== 'GET') return;

	const url = new URL(event.request.url);
	if (url.origin !== sw.location.origin) return;

	// Never cache live hardware/auth/prompt API traffic or PIN/sign prompts
	if (
		url.pathname.startsWith('/api/') ||
		url.pathname.startsWith('/oauth/') ||
		url.pathname.startsWith('/auth/') ||
		url.pathname.startsWith('/sign') ||
		url.searchParams.has('code')
	) {
		return;
	}

	if (ASSETS.includes(url.pathname)) {
		event.respondWith(
			caches.match(url.pathname).then((cached) => cached ?? fetch(event.request))
		);
		return;
	}

	// Network-first with cache fallback for HTML shell routes so returning users load fast offline
	if (event.request.mode === 'navigate') {
		event.respondWith(
			fetch(event.request)
				.then((response) => {
					if (response.status === 200) {
						const copy = response.clone();
						void caches.open(CACHE).then((cache) => cache.put(event.request, copy));
					}
					return response;
				})
				.catch(async () => {
					const cached = await caches.match(event.request);
					return cached ?? (await caches.match('/')) ?? Response.error();
				})
		);
	}
});
