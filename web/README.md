# Website

Readable web version of the Charter: https://simbiokratiya.netlify.app (English, default) and
https://simbiokratiya.netlify.app/ru/ (Russian). Every section ends with a feedback button; the
"Take part" section lists all the ways to criticize and improve the Charter (see `FEEDBACK.md`).

```bash
pip install markdown
python web/build.py          # → web/dist/index.html (en) and web/dist/ru/index.html (ru)
../game/build-web.sh && rsync -a ../game/web/ dist/valley/     # the game, at /valley/
netlify deploy --prod --dir web/dist --functions netlify/functions   # from the repo root
```

Functions (`netlify/functions/`): `log.mjs` (opt-in gameplay events), `feedback.mjs` (feedback form),
`export.mjs` (maintainers' export, token-protected).
