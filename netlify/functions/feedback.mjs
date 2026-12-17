// POST /api/feedback — one piece of critique or an improvement idea from the game or the site.
// Body: { "v": 1, "lang": "en"|"ru", "chapter": 0-6, "step": 1-20, "section": "<site section id>",
//         "kind": "critique"|"idea"|"loophole"|"unclear", "text": "...", "contact": "...", "public": bool }
// Stored as JSON in the Netlify Blobs store "valley-feedback"; no IP address or user agent is kept.
// Maintainers read it with GET /api/export?store=feedback (see export.mjs, scripts/feedback_digest.py).
import { getStore } from "@netlify/blobs";

const KINDS = new Set(["critique", "idea", "loophole", "unclear"]);
const str = (v, max) => (typeof v === "string" ? v.trim().slice(0, max) : "");
const int = (v, lo, hi) => (Number.isInteger(v) && v >= lo && v <= hi ? v : null);

export default async (req) => {
  if (req.method !== "POST") return new Response("method not allowed", { status: 405 });
  const raw = await req.text();
  if (raw.length > 16 * 1024) return new Response("too large", { status: 413 });
  let b;
  try {
    b = JSON.parse(raw);
  } catch {
    return new Response("bad json", { status: 400 });
  }
  const text = str(b?.text, 4000);
  if (b?.v !== 1 || !KINDS.has(b.kind) || text.length < 3) return new Response("bad feedback", { status: 400 });
  const item = {
    at: new Date().toISOString(),
    lang: b.lang === "ru" ? "ru" : "en",
    chapter: int(b.chapter, 0, 6),
    step: int(b.step, 1, 20),
    section: str(b.section, 80) || null,
    kind: b.kind,
    text,
    contact: str(b.contact, 200) || null,
    public: b.public === true,
  };
  const key = `${item.at.slice(0, 10)}/${Date.now()}-${Math.random().toString(36).slice(2, 8)}.json`;
  await getStore("valley-feedback").setJSON(key, item);
  return new Response(null, { status: 204 });
};

export const config = { path: "/api/feedback" };
