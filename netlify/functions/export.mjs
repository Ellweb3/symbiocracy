// GET /api/export?day=YYYY-MM-DD — all logged events as JSONL (maintainers only).
// GET /api/export?store=feedback[&day=YYYY-MM-DD] — critique and ideas sent from the game and the site, as JSONL.
// DELETE /api/export?store=feedback&key=<key> — delete one feedback message (key as listed in the export).
// DELETE /api/export?sid=<id> — delete every batch of one session (test data, deletion requests).
// Requires header "Authorization: Bearer <EXPORT_TOKEN>" (Netlify environment variable).
import { getStore } from "@netlify/blobs";

export default async (req) => {
  const token = Netlify.env.get("EXPORT_TOKEN");
  if (!token || req.headers.get("authorization") !== `Bearer ${token}`) {
    return new Response("unauthorized", { status: 401 });
  }
  const params = new URL(req.url).searchParams;
  const feedback = params.get("store") === "feedback";
  const store = getStore(feedback ? "valley-feedback" : "valley-logs");
  if (req.method === "DELETE" && feedback) {
    const key = params.get("key") || "";
    if (!/^\d{4}-\d{2}-\d{2}\/[a-z0-9-]+\.json$/.test(key)) return new Response("bad key", { status: 400 });
    await store.delete(key);
    return Response.json({ deleted: 1 });
  }
  if (req.method === "DELETE") {
    const sid = params.get("sid") || "";
    if (!/^[a-z0-9-]{8,64}$/.test(sid)) return new Response("bad sid", { status: 400 });
    const { blobs } = await store.list();
    const mine = blobs.filter((b) => b.key.split("/")[1] === sid);
    for (const b of mine) await store.delete(b.key);
    return Response.json({ deleted: mine.length });
  }
  const day = params.get("day") || "";
  if (day && !/^\d{4}-\d{2}-\d{2}$/.test(day)) return new Response("bad day", { status: 400 });
  const { blobs } = await store.list({ prefix: day ? `${day}/` : undefined });
  const parts = [];
  for (const b of blobs) {
    const v = (await store.get(b.key)) ?? "";
    parts.push(feedback ? JSON.stringify({ key: b.key, ...JSON.parse(v || "{}") }) + "\n" : v);
  }
  return new Response(parts.join(""), { headers: { "content-type": "application/x-ndjson" } });
};

export const config = { path: "/api/export" };
