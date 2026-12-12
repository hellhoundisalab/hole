"use strict";
// hole service worker: makes the page installable and receives Android's "Share -> hole".
// Shared files and text are uploaded from here (same origin, so the board cookie goes along)
// to the sharer's personal board, then the app opens on it.

self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (e) => e.waitUntil(self.clients.claim()));

self.addEventListener("fetch", (e) => {
  const url = new URL(e.request.url);
  if (e.request.method !== "POST" || url.pathname !== "/share") return;   // everything else: network as usual
  e.respondWith((async () => {
    const form = await e.request.formData();
    const files = form.getAll("files").filter((f) => f && typeof f === "object" && f.size > 0);
    for (const f of files) {
      const q = new URLSearchParams({ board: "me", kind: "file", name: f.name || "shared", ttl: "5m" });
      await fetch(`/api/items?${q}`, { method: "POST", body: f, headers: f.type ? { "Content-Type": f.type } : {} });
    }
    const text = ["title", "text", "url"].map((k) => form.get(k)).filter((v) => typeof v === "string" && v.trim()).join("\n");
    if (text) await fetch(`/api/items?board=me&kind=text&ttl=5m`, { method: "POST", body: text });
    return Response.redirect("/me", 303);
  })());
});
