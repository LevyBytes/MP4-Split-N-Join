// The site's Service Worker, registered by app/page.js when the page is served over http or https, with the build's
// version as ?v= (tools/build_page.py). The page goes network first, so a new release shows at once and the last
// copy answers when the network does not; files whose address carries this build's version go cache first, as each
// build gives them new addresses. The film comes in pieces under GitHub's file limits (app/pieces.js,
// tools/film_pieces.mjs): its one address, which no file has, is answered from them by range, as far as the player
// or the export reads, and never kept. Anything else goes to the network untouched. Only whole answers from this
// site to GET are kept, never an opaque, partial or failed one. Other builds' caches are deleted when this one takes
// over, and again after each page load, as an older worker may still finish a request and open its cache.
const V = new URL(self.location.href).searchParams.get("v") || "none", PAGES = `pages-${V}`, FILES = `files-${V}`;
try { importScripts(`app/pieces.js?v=${V}`); } catch (e) { /* no pieces: the film is a file of its own */ }
const P = self.FILM_PIECES, FILM = P && new URL(P.src, self.location.href).pathname;

const prune = async () =>
  Promise.all((await caches.keys()).filter((k) => k !== PAGES && k !== FILES).map((k) => caches.delete(k)));
self.addEventListener("install", () => self.skipWaiting());
self.addEventListener("activate", (event) => event.waitUntil(prune().then(() => self.clients.claim())));
// a page loaded past the worker (a hard reload) asks to be taken over, so its film can be read (app/page.js)
self.addEventListener("message", (event) => { if (event.data === "claim") event.waitUntil(self.clients.claim()); });

// The film's bytes from..to (inclusive), fetched by range 1 MiB at a time within a piece and passed on as they
// come, the next MiB asked for once half of one is read. A player drops reads it no longer needs; by the MiB,
// such a read costs little, where one range to a piece's end took half a slow line from the part playing.
const STEP = 1 << 20;
function pieces(from, to) {
  const stop = new AbortController();
  const open = (start) => {
    const p = P.pieces.find((x) => start < x.at + x.bytes), a = start - p.at;
    const b = Math.min(to, p.at + p.bytes - 1, start + STEP - 1) - p.at;
    const body = fetch(new URL(`film/${p.name}`, self.location.href),
      { headers: { Range: `bytes=${a}-${b}` }, signal: stop.signal }).then((res) => {
      if (res.status !== 206) throw new Error(`${p.name}: ${res.status}`);  // GitHub Pages answers ranges
      return res.body.getReader();
    });
    body.catch(() => {});
    return { start, end: start + b - a, body };
  };
  let at = from, cur = null, next = null;
  return new ReadableStream({
    async pull(out) {
      while (at <= to) {
        if (!cur) [cur, next] = [next && next.start === at ? next : open(at), null];
        const { done, value } = await (await cur.body).read();
        if (done) { cur = null; continue; }
        at += value.length;
        if (!next && cur.end < to && at >= cur.end - STEP / 2) next = open(cur.end + 1);
        return out.enqueue(value);
      }
      out.close();
    },
    cancel() { stop.abort(); },
  });
}

// The film as one file: 200 with the whole, or 206 with the range asked for (bytes=a-b, a- or -n), else 416.
function film(req) {
  const size = P.bytes, range = req.headers.get("range");
  const head = { "Content-Type": "video/mp4", "Accept-Ranges": "bytes" };
  if (!range) return new Response(pieces(0, size - 1), { headers: { ...head, "Content-Length": `${size}` } });
  const m = /^bytes=(\d*)-(\d*)$/.exec(range.trim()) || [];
  const from = m[1] ? +m[1] : m[2] ? Math.max(0, size - +m[2]) : NaN;
  const to = m[1] && m[2] ? Math.min(+m[2], size - 1) : size - 1;
  if (!(from <= to)) return new Response(null, { status: 416, headers: { "Content-Range": `bytes */${size}` } });
  return new Response(pieces(from, to), { status: 206,
    headers: { ...head, "Content-Length": `${to - from + 1}`, "Content-Range": `bytes ${from}-${to}/${size}` } });
}

const keep = (res) => res.ok && res.status === 200 && res.type === "basic";
async function networkFirst(req) {
  const cache = await caches.open(PAGES);
  try {
    const res = await fetch(req);
    if (keep(res)) await cache.put(req, res.clone());
    return res;
  } catch (err) {
    const hit = await cache.match(req, { ignoreSearch: true });
    if (hit) return hit;
    throw err;
  }
}

async function cacheFirst(req) {
  const cache = await caches.open(FILES);
  const hit = await cache.match(req);
  if (hit) return hit;
  const res = await fetch(req);
  if (keep(res)) await cache.put(req, res.clone());
  return res;
}

self.addEventListener("fetch", (event) => {
  const req = event.request, url = new URL(req.url);
  if (req.method !== "GET" || url.origin !== self.location.origin) return;
  if (P && url.pathname === FILM) return event.respondWith(film(req));
  if (req.headers.has("range")) return;
  if (req.mode === "navigate") {
    event.respondWith(networkFirst(req));
    event.waitUntil(prune());
  }
  else if (url.searchParams.get("v") === V) event.respondWith(cacheFirst(req));
});
