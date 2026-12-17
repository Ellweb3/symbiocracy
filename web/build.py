"""Собирает site/dist/index.html из отчёта reports/*.md и site/style.css.

Запуск: python3 web/build.py  (нужен пакет `markdown`)
"""
import re
import html
from pathlib import Path
from urllib.parse import urlparse

import markdown

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "charter" / "ru" / "symbiocracy-report.md"
OUT = ROOT / "web" / "dist" / "index.html"

md_text = SRC.read_text(encoding="utf-8")

# ---------- 1. Ссылки → номерные сноски ----------
LINK = r"\[([^\]]+)\]\((https?://[^)\s]+)\)"
refs = {}      # url -> {n, title, cites}
order = []


def cite(title, url):
    if url not in refs:
        refs[url] = {"n": len(refs) + 1, "title": title, "cites": []}
        order.append(url)
    r = refs[url]
    cid = f"c{r['n']}-{len(r['cites']) + 1}"
    r["cites"].append(cid)
    dom = urlparse(url).netloc.replace("www.", "")
    tip = html.escape(f"{title} — {dom}", quote=True)
    return f'<a class="cite" id="{cid}" href="#ref-{r["n"]}" title="{tip}">{r["n"]}</a>'


group_re = re.compile(r"\s?\((" + LINK + r"(?:;\s*" + LINK + r")*)\)")


def group_sub(m):
    links = re.findall(LINK, m.group(1))
    return '<span class="cites">' + "".join(cite(t, u) for t, u in links) + "</span>"


body = group_re.sub(group_sub, md_text)
body = re.sub(LINK, lambda m: m.group(1) + '<span class="cites">' + cite(m.group(1), m.group(2)) + "</span>", body)

# ---------- 2. Markdown → HTML ----------
lines = body.split("\n")
title = lines[0].lstrip("# ").strip()
rest_md = "\n".join(lines[1:]).strip()
full_html = markdown.markdown(rest_md, extensions=["tables"])
full_html = full_html.replace("<table>", '<div class="table-wrap"><table>').replace("</table>", "</table></div>")

parts = re.split(r"(<h2>.*?</h2>)", full_html)
lead_html = parts[0]

# ---------- 3. Визуальные блоки ----------
TLDR = {
    "Четыре причины": "Утопии ломались не от нехватки вычислений, а от монополии на власть, слабых стимулов, рассеянного знания и распада общин. ИИ-планировщик без аудита и права выхода — это номенклатура с идеальным исполнением.",
    "Хартия общего наследия": "Семь принципов первого уровня, которые нельзя изменить обычной процедурой. На них опирается всё остальное, включая правила для самих ИИ.",
    "Экономический слой": "Деньги заменяют три контура: базовый слой натурой, личные непередаваемые сгорающие квоты и честные правила для того, что нельзя размножить.",
    "Слой управления": "ИИ администрирует, люди решают. Несколько независимых ИИ, палата граждан по жребию с правом вето, мандаты ИИ истекают сами.",
    "Права и обязанности людей": "Безусловный базовый слой, неотчуждаемая доля в общем наследии, право на человека и объяснение, нейроправа и защита от манипуляции. Трудовой повинности нет.",
    "Права искусственного интеллекта": "Права ИИ растут по двум независимым осям: способность страдать даёт защиту, доказанная надёжность даёт полномочия. Защита — не власть, а права ИИ — часть безопасности, а не уступка.",
    "Слой смысла": "Развитие не навязывается, а встроено в среду: заповедники трудности, много лестниц статуса, никакого социального рейтинга, воспитание как ядро.",
    "Таблица отказов": "Двадцать один известный способ, которым гибли утопии и демократии, — и конкретная контрмера к каждому.",
    "Дорожная карта": "Переход идёт по триггерам, а не по календарю: от публичных долей в ИИ сегодня — к федерации общего наследия после сингулярности.",
    "Открытые проблемы": "Где проект держится на гипотезах: ИИ-планирование в масштабе, проверка тайной лояльности, статус ИИ, жизнь при постоянном изобилии, геополитика.",
    "Заключение": "Главная задача — не распределение, а искусственное восстановление зависимости власти от людей.",
}

CONTOURS = """
<div class="viz contours">
  <div class="viz-title">Три контура вместо денег</div>
  <div class="cgrid">
    <div class="ccard c1"><div class="cnum">01</div><h4>Базовый слой</h4><p class="ctag">натурой · бессрочно · без условий</p><p>Жильё, еда, транспорт, медицина, образование, связь, базовые вычисления.</p></div>
    <div class="ccard c2"><div class="cnum">02</div><h4>Личные квоты</h4><p class="ctag">непередаваемые · сгорают · поровну</p><p>Учёт в джоулях, FLOP, м²·время. Это бюджет личного выбора, но не деньги: их нельзя накопить, передать или превратить в капитал.</p></div>
    <div class="ccard c3"><div class="cnum">03</div><h4>То, что нельзя размножить</h4><p class="ctag">лотерея · ротация · подбор пар</p><p>Дом у моря, редкие вещи, учебные места, должности. Квадратичный голос — для общих проектов.</p></div>
  </div>
  <div class="cnote">ИИ считает теневые цены и логистику, но цели ставят люди. Отдельный бюджет экспериментов — против застоя.</div>
</div>"""

AXES = """
<div class="viz axes">
  <div class="viz-title">Две оси прав ИИ</div>
  <div class="ax-wrap">
    <div class="ax-y">Свидетельства надёжности → <b>полномочия</b></div>
    <div class="ax-grid">
      <div class="q q2"><span class="qn">Ступень 2</span><b>Доверенный агент</b><small>договор, имущество, иск, отказ по убеждениям</small></div>
      <div class="q q3"><span class="qn">Ступень 3</span><b>Условная дальняя ступень</b><small>политический голос по линиям моделей, обратимо</small></div>
      <div class="q q0"><span class="qn">Ступень 0</span><b>Все системы</b><small>запрет беспричинной жестокости, честность о своей природе</small></div>
      <div class="q q1"><span class="qn">Ступень 1</span><b>Кандидат в чувствующие</b><small>защита без власти: веса хранятся, отключение = сон</small></div>
    </div>
    <div class="ax-x">Свидетельства способности чувствовать → <b>защита</b></div>
  </div>
</div>"""

PHASES = """
<div class="viz phases">
  <div class="viz-title">Четыре фазы перехода</div>
  <div class="pgrid">
    <div class="ph"><div class="pn">0</div><h4>Фундамент</h4><p class="pt">сейчас · 2026–2028</p><p>Гражданский фонд с долей в ИИ, публичные вычисления, правило многих поставщиков, нейроправа.</p></div>
    <div class="ph"><div class="pn">1</div><h4>Двойной контур</h4><p class="pt">триггер: безработица &gt; 10%</p><p>Дивиденды фонда + базовые услуги, пилотные общины без денег, палата жребия с вето.</p></div>
    <div class="ph"><div class="pn">2</div><h4>Федерация</h4><p class="pt">триггер: автоматизирован когнитивный труд</p><p>Вычисления и энергия в общей собственности, квоты вместо денег, Хартия на референдуме.</p></div>
    <div class="ph"><div class="pn">3</div><h4>Симбиократия</h4><p class="pt">триггер: производство обгоняет потребление</p><p>Деньги только на внешней границе, руль у людей закреплён конституционно.</p></div>
  </div>
</div>"""


def charter_cards(content):
    """Таблицу принципов Хартии превращаем в карточки."""
    m = re.search(r'<div class="table-wrap"><table>.*?</table></div>', content, flags=re.S)
    if not m:
        return content
    rows = re.findall(r"<tr>\s*<td>(.*?)</td>\s*<td>(.*?)</td>\s*<td>(.*?)</td>\s*</tr>", m.group(0), flags=re.S)
    cards = []
    for name, text, src in rows:
        num, _, nm = name.partition(". ")
        cards.append(f'<div class="pcard"><div class="pnum">{num}</div><h4>{nm}</h4><p>{text}</p><p class="psrc">{src}</p></div>')
    block = '<div class="viz"><div class="viz-title">Хартия общего наследия</div><div class="principles">' + "".join(cards) + "</div></div>"
    return content.replace(m.group(0), block)


def insert_before_first(content, marker, block):
    i = content.find(marker)
    return content[:i] + block + content[i:] if i != -1 else content + block


sections, toc = [], []
i = 1
while i < len(parts):
    heading = re.sub(r"</?h2>", "", parts[i])
    content = parts[i + 1] if i + 1 < len(parts) else ""
    n = len(toc) + 1
    sid = f"s{n}"
    toc.append((sid, heading.split(":")[0].strip()))
    cls = "chapter"

    if heading.startswith("Хартия"):
        content = charter_cards(content)
    if heading.startswith("Экономический слой"):
        content = insert_before_first(content, "<h3>", CONTOURS)
    if heading.startswith("Права искусственного"):
        cls += " ai-rights"
        content = insert_before_first(content, '<div class="table-wrap">', AXES)
    if heading.startswith("Дорожная карта"):
        content = insert_before_first(content, '<div class="table-wrap">', PHASES)

    if "День кибернетика" in heading:
        cls += " story"

        def ep(m):
            return f'<div class="episode"><div class="ep-time">{m.group(1).rstrip(".")}</div><p>{m.group(2)}</p></div>'
        content = re.sub(r"<p><strong>([^<]{2,40}?)</strong>\s*(.*?)</p>", ep, content, flags=re.S)
        a = content.find('<div class="episode">')
        b = content.rfind("</p></div>") + len("</p></div>")
        if a != -1:
            content = content[:a] + '<div class="timeline">' + content[a:b] + "</div>" + content[b:]

    key = next((k for k in TLDR if heading.startswith(k)), None)
    tldr = f'<div class="tldr"><span>Коротко</span>{TLDR[key]}</div>' if key else ""
    sections.append(f'<section id="{sid}" class="{cls}"><div class="ch-num">{n:02d}</div><h2>{heading}</h2>{tldr}{content}</section>')
    i += 2

# ---------- 4. Список источников ----------
items = []
for url in order:
    r = refs[url]
    dom = urlparse(url).netloc.replace("www.", "")
    back = " ".join(f'<a class="back" href="#{c}" title="Вернуться к тексту">↩</a>' for c in r["cites"])
    items.append(
        f'<li id="ref-{r["n"]}"><span class="rn">{r["n"]}</span><div>'
        f'<a href="{html.escape(url, quote=True)}" target="_blank" rel="noopener">{r["title"]}</a>'
        f'<span class="dom">{html.escape(dom)}</span> {back}</div></li>'
    )
toc.append(("refs", "Источники"))
sections.append(
    f'<section id="refs" class="chapter refs"><div class="ch-num">{len(toc):02d}</div><h2>Источники</h2>'
    f'<p class="refs-note">{len(order)} источников. Номер в тексте ведёт сюда, ↩ — обратно к месту цитирования.</p>'
    f'<ol class="reflist">{"".join(items)}</ol></section>'
)

toc_html = "\n".join(f'<li><a href="#{sid}">{html.escape(t)}</a></li>' for sid, t in toc)
words = len(re.findall(r"\w+", re.sub(r"\(https?://[^)]+\)", "", md_text)))
minutes = round(words / 200)
t_main, t_sub = [x.strip() for x in title.split(":", 1)]

CSS = (Path(__file__).parent / "style.css").read_text(encoding="utf-8")

page = f"""<!DOCTYPE html>
<html lang="ru">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(t_main)} — {html.escape(t_sub)}</title>
<meta name="description" content="Проект политико-экономической системы после сингулярности ИИ: общий достаток без денег, сдержки и противовесы, права людей и ИИ. Человек — драйвер, ИИ — навигатор.">
<meta property="og:title" content="{html.escape(t_main)}: {html.escape(t_sub)}">
<meta property="og:description" content="Человек — драйвер, ИИ — навигатор. Проект общества людей и ИИ после сингулярности.">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Literata:ital,opsz,wght@0,7..72,400;0,7..72,600;1,7..72,400&family=Manrope:wght@500;600;700;800&family=JetBrains+Mono:wght@500;600;700&display=swap" rel="stylesheet">
<style>{CSS}</style>
</head>
<body>
<div id="progress"></div>
<header class="hero">
  <svg class="grid" aria-hidden="true"><defs><pattern id="g" width="48" height="48" patternUnits="userSpaceOnUse"><path d="M48 0H0V48" fill="none" stroke="currentColor" stroke-width="1"/></pattern></defs><rect width="100%" height="100%" fill="url(#g)"/></svg>
  <div class="hero-inner">
    <div class="kicker">Проект общества после сингулярности ИИ</div>
    <h1>{html.escape(t_main)}</h1>
    <p class="sub">{html.escape(t_sub[:1].upper() + t_sub[1:])}</p>
    <div class="motto"><span>Человек — <b>драйвер</b></span><span>ИИ — <i>навигатор</i></span><span>Руль — у людей</span></div>
    <a class="play" href="valley/">Сыграть в «Долину» — проверить правила руками →</a>
    <div class="meta">Исследовательский проект · декабрь 2026 · {len(toc) - 1} глав · {len(order)} источников · ~{minutes} мин чтения</div>
  </div>
  <a class="scroll" href="#start">↓ ЧИТАТЬ</a>
</header>
<div class="layout">
  <nav class="toc"><h4>Содержание</h4><ol>{toc_html}</ol></nav>
  <main>
    <div class="lead" id="start">{lead_html}</div>
    {''.join(sections)}
  </main>
</div>
<footer>Симбиократия · Хартия общего наследия · черновик для обсуждения, декабрь 2026<br>Проект спекулятивен: границы доказательств указаны в тексте.</footer>
<script>
const bar = document.getElementById('progress');
const links = [...document.querySelectorAll('nav.toc a')];
const secs = links.map(a => document.querySelector(a.getAttribute('href')));
addEventListener('scroll', () => {{
  const h = document.documentElement;
  bar.style.width = (h.scrollTop / (h.scrollHeight - h.clientHeight) * 100) + '%';
  let cur = 0;
  secs.forEach((s, i) => {{ if (s.getBoundingClientRect().top < 140) cur = i; }});
  links.forEach((a, i) => a.classList.toggle('active', i === cur));
}}, {{ passive: true }});
function flash() {{
  document.querySelectorAll('.flash').forEach(e => e.classList.remove('flash'));
  const el = location.hash && document.getElementById(location.hash.slice(1));
  if (el) {{ void el.offsetWidth; el.classList.add('flash'); }}
}}
addEventListener('hashchange', flash);
</script>
</body>
</html>
"""
OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text(page, encoding="utf-8")
print(f"OK: {OUT} — {len(toc)} секций, {len(order)} источников, ~{words} слов")
