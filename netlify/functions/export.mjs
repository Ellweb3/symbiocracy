// GET /api/export?day=YYYY-MM-DD — all logged events as JSONL (maintainers only).
// DELETE /api/export?sid=<id> — delete every batch of one session (test data, deletion requests).
// Requires header "Authorization: Bearer <EXPORT_TOKEN>" (Netlify environment variable).
import { getStore } from "@netlify/blobs";

export default async (req) => {
  const token = Netlify.env.get("EXPORT_TOKEN");
  if (!token || req.headers.get("authorization") !== `Bearer ${token}`) {
    return new Response("unauthorized", { status: 401 });
  }
  const params = new URL(req.url).searchParams;
  const store = getStore("valley-logs");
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
  for (const b of blobs) parts.push((await store.get(b.key)) ?? "");
  return new Response(parts.join(""), { headers: { "content-type": "application/x-ndjson" } });
};

export const config = { path: "/api/export" };
