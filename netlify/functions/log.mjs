// POST /api/log — store one batch of anonymous gameplay events (opt-in, see docs/telemetry.md).
// Body: { "v": 1, "sid": "<random id>", "events": [ { "t": ms, "e": "name", ... }, ... ] }
// No IP address, user agent or other identifying data is stored.
import { getStore } from "@netlify/blobs";

const MAX_BYTES = 64 * 1024;
const MAX_EVENTS = 500;
const SID = /^[a-z0-9-]{8,64}$/;

export default async (req) => {
  if (req.method !== "POST") return new Response("method not allowed", { status: 405 });
  const raw = await req.text();
  if (raw.length > MAX_BYTES) return new Response("too large", { status: 413 });
  let body;
  try {
    body = JSON.parse(raw);
  } catch {
    return new Response("bad json", { status: 400 });
  }
  if (body?.v !== 1 || typeof body.sid !== "string" || !SID.test(body.sid)) {
    return new Response("bad envelope", { status: 400 });
  }
  if (!Array.isArray(body.events) || body.events.length === 0 || body.events.length > MAX_EVENTS) {
    return new Response("bad events", { status: 400 });
  }
  const events = body.events.filter((ev) => ev && typeof ev === "object" && typeof ev.e === "string" && ev.e.length <= 40);
  const day = new Date().toISOString().slice(0, 10);
  const key = `${day}/${body.sid}/${Date.now()}-${Math.random().toString(36).slice(2, 8)}.jsonl`;
  const lines = events.map((ev) => JSON.stringify({ sid: body.sid, ...ev })).join("\n") + "\n";
  await getStore("valley-logs").set(key, lines);
  return new Response(null, { status: 204 });
};

export const config = { path: "/api/log" };
