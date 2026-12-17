"""Builds the Charter site: English at web/dist/index.html (default), Russian at web/dist/ru/index.html.

Source texts: charter/en/symbiocracy-report.md and charter/ru/symbiocracy-report.md — the same
sections in the same order. Every section gets a "critique this section" button; the feedback form
posts to /api/feedback (netlify/functions/feedback.mjs).

Run: python3 web/build.py  (needs the `markdown` package)
"""
import html
import re
from pathlib import Path
from urllib.parse import urlparse

import markdown

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "web" / "dist"
CSS = (Path(__file__).parent / "style.css").read_text(encoding="utf-8")
REPO = "https://github.com/Ellweb3/symbiocracy"
LINK = r"\[([^\]]+)\]\((https?://[^)\s]+)\)"
GROUP_RE = re.compile(r"\s?\((" + LINK + r"(?:;\s*" + LINK + r")*)\)")

# ---------- per-language texts ----------
# Section order in both reports: 1 four reasons, 2 Charter, 3 economic layer, 4 governance, 5 human rights,
# 6 AI rights, 7 meaning, 8 Cybernetics Day, 9 failure table, 10 roadmap, 11 open problems, 12 conclusion.
T = {
    "en": {
        "src": ROOT / "charter" / "en" / "symbiocracy-report.md",
        "out": DIST / "index.html",
        "root": "",
        "desc": "A design for a political and economic system after the AI singularity: shared abundance without money, checks and balances, the rights of humans and of AI. The human is the driver, the AI is the navigator.",
        "og": "The human is the driver, the AI is the navigator. A design for a society of humans and AI after the singularity.",
        "film": ("Same concrete, same blow. On the left, power rests on one pillar; on the right, on many bonded ones. "
                 "Simulated with <a href=\"https://github.com/voyager-so/physika\">Physika</a>, an open physics engine. "
                 "It is an illustration, not a proof: the proofs are in Lean and Rust. "
                 "<a href=\"https://github.com/Ellweb3/symbiocracy/tree/main/media/two-towers\">Scene source</a>."),
        "kicker": "A design for society after the AI singularity",
        "motto": ("The human is the <b>driver</b>", "The AI is the <i>navigator</i>", "The wheel stays with people"),
        "play": "Play “The Valley” — test the rules with your own hands →",
        "meta": "Research project · December 2026 · {ch} chapters · {src} sources · ~{min} min read",
        "read": "↓ READ",
        "toc": "Contents",
        "brief": "In short",
        "refs": "Sources",
        "refs_note": "{n} sources. A number in the text leads here; ↩ leads back to where it was cited.",
        "back": "Back to the text",
        "footer": "Symbiocracy · The Charter of the Common Heritage · a draft for discussion, December 2026<br>The project is speculative: the limits of the evidence are stated in the text.",
        "story_tag": "the human is the driver · the AI is the navigator",
        "other": ("Русская версия", "/ru/"),
        "valley": "valley/",
        "critique": "Disagree with this section? Suggest a change",
        "tldr": [
            "Utopias broke down not for lack of computation but because of a monopoly on power, weak incentives, dispersed knowledge and the decay of communities. An AI planner without audit and a right of exit is a nomenklatura with perfect execution.",
            "Seven first-level principles that cannot be changed by ordinary procedure. Everything else rests on them, including the rules for the AIs themselves.",
            "Money is replaced by three contours: a basic layer in kind, personal non-transferable expiring quotas, and fair rules for what cannot be multiplied.",
            "AI administers, people decide. Several independent AIs, a citizens' chamber drawn by lot with a veto, AI mandates that expire by themselves.",
            "An unconditional basic layer, an inalienable share of the common heritage, the right to a human and to an explanation, neurorights and protection from manipulation. No labor duty.",
            "AI rights grow along two independent axes: the capacity to suffer brings protection, proven reliability brings powers. Protection is not power, and AI rights are part of safety, not a concession.",
            "Growth is not imposed but built into the environment: preserves of difficulty, many ladders of status, no social rating, upbringing at the core.",
            None,
            "Twenty-one known ways in which utopias and democracies perished — and a concrete countermeasure for each.",
            "The transition follows triggers, not a calendar: from public stakes in AI today to the federation of the common heritage after the singularity.",
            "Where the project rests on hypotheses: AI planning at scale, checking for hidden loyalty, the status of AI, life in permanent abundance, geopolitics.",
            "The main task is not distribution but the artificial restoration of power's dependence on people.",
        ],
        "charter_title": "The Charter of the Common Heritage",
        "contours": ("Three contours instead of money", [
            ("Basic layer", "in kind · indefinite · unconditional", "Housing, food, transport, medicine, education, communication, basic compute."),
            ("Personal quotas", "non-transferable · expiring · equal", "Measured in joules, FLOP, m²·time. A budget for personal choice, but not money: it cannot be saved up, passed on or turned into capital."),
            ("What cannot be multiplied", "lottery · rotation · matching", "A house by the sea, rare things, places to study, posts. Quadratic voting for common projects."),
        ], "AI computes shadow prices and logistics, but people set the goals. A separate budget for experiments guards against stagnation."),
        "axes": ("Two axes of AI rights", "Evidence of reliability → <b>powers</b>", "Evidence of the capacity to feel → <b>protection</b>", [
            ("Rung 2", "Trusted agent", "contracts, property, lawsuits, conscientious refusal"),
            ("Rung 3", "Conditional distant rung", "political voice by model lineage, reversible"),
            ("Rung 0", "All systems", "ban on gratuitous cruelty, honesty about its own nature"),
            ("Rung 1", "Sentience candidate", "protection without power: weights are kept, shutdown = sleep"),
        ]),
        "phases": ("Four phases of transition", [
            ("Foundation", "now · 2026–2028", "A citizens' fund with a stake in AI, public compute, a many-suppliers rule, neurorights."),
            ("Dual contour", "trigger: unemployment &gt; 10%", "Fund dividends + basic services, pilot communities without money, a sortition chamber with a veto."),
            ("Federation", "trigger: cognitive labor automated", "Compute and energy in common ownership, quotas instead of money, the Charter put to a referendum."),
            ("Symbiocracy", "trigger: production outpaces consumption", "Money only at the outer border, the wheel constitutionally held by people."),
        ]),
        "join": {
            "title": "Take part: criticize, break, improve",
            "lead": "The Charter is a draft, and it gets better only by meeting objections. Here is how you can help:",
            "items": [
                ("Criticize a section", "Every section has a “Disagree?” button. Say which rule is wrong or unfair, for whom and in what situation."),
                ("Find a loophole", "Describe step by step how someone could game a rule — buy influence, hoard, capture the Chamber or the Navigator. Loopholes are the most valuable feedback."),
                ("Propose an amendment", "Suggest new wording for a principle or a mechanism, and say why it would work better. Strong proposals go into the text with credit."),
                ("Play and test", "“The Valley” lets you try the rules by hand. Your moves (with consent) calibrate the model; the game has its own feedback button."),
                ("Challenge the evidence", "Point to a study that contradicts a claim, or a source we misread."),
                ("Open discussion", "Prefer to argue in public? Use GitHub issues and discussions — there are templates for critique, loopholes and amendments."),
            ],
            "write": "Write feedback",
            "gh": "Discuss on GitHub",
            "how": "How feedback is handled",
        },
    },
    "ru": {
        "src": ROOT / "charter" / "ru" / "symbiocracy-report.md",
        "out": DIST / "ru" / "index.html",
        "root": "../",
        "desc": "Проект политико-экономической системы после сингулярности ИИ: общий достаток без денег, сдержки и противовесы, права людей и ИИ. Человек — драйвер, ИИ — навигатор.",
        "og": "Человек — драйвер, ИИ — навигатор. Проект общества людей и ИИ после сингулярности.",
        "film": ("Тот же бетон, тот же удар. Слева власть держится на одной опоре, справа — на многих, связанных между собой. "
                 "Рассчитано на <a href=\"https://github.com/voyager-so/physika\">Physika</a>, открытом физическом движке. "
                 "Это иллюстрация, а не доказательство: доказательства — в Lean и Rust. "
                 "<a href=\"https://github.com/Ellweb3/symbiocracy/tree/main/media/two-towers\">Исходник сцены</a>."),
        "kicker": "Проект общества после сингулярности ИИ",
        "motto": ("Человек — <b>драйвер</b>", "ИИ — <i>навигатор</i>", "Руль — у людей"),
        "play": "Сыграть в «Долину» — проверить правила руками →",
        "meta": "Исследовательский проект · декабрь 2026 · {ch} глав · {src} источников · ~{min} мин чтения",
        "read": "↓ ЧИТАТЬ",
        "toc": "Содержание",
        "brief": "Коротко",
        "refs": "Источники",
        "refs_note": "{n} источников. Номер в тексте ведёт сюда, ↩ — обратно к месту цитирования.",
        "back": "Вернуться к тексту",
        "footer": "Симбиократия · Хартия общего наследия · черновик для обсуждения, декабрь 2026<br>Проект спекулятивен: границы доказательств указаны в тексте.",
        "story_tag": "человек — драйвер · ИИ — навигатор",
        "other": ("English version", "/"),
        "valley": "../valley/?lang=ru",
        "critique": "Не согласны с разделом? Предложите правку",
        "tldr": [
            "Утопии ломались не от нехватки вычислений, а от монополии на власть, слабых стимулов, рассеянного знания и распада общин. ИИ-планировщик без аудита и права выхода — это номенклатура с идеальным исполнением.",
            "Семь принципов первого уровня, которые нельзя изменить обычной процедурой. На них опирается всё остальное, включая правила для самих ИИ.",
            "Деньги заменяют три контура: базовый слой натурой, личные непередаваемые сгорающие квоты и честные правила для того, что нельзя размножить.",
            "ИИ администрирует, люди решают. Несколько независимых ИИ, палата граждан по жребию с правом вето, мандаты ИИ истекают сами.",
            "Безусловный базовый слой, неотчуждаемая доля в общем наследии, право на человека и объяснение, нейроправа и защита от манипуляции. Трудовой повинности нет.",
            "Права ИИ растут по двум независимым осям: способность страдать даёт защиту, доказанная надёжность даёт полномочия. Защита — не власть, а права ИИ — часть безопасности, а не уступка.",
            "Развитие не навязывается, а встроено в среду: заповедники трудности, много лестниц статуса, никакого социального рейтинга, воспитание как ядро.",
            None,
            "Двадцать один известный способ, которым гибли утопии и демократии, — и конкретная контрмера к каждому.",
            "Переход идёт по триггерам, а не по календарю: от публичных долей в ИИ сегодня — к федерации общего наследия после сингулярности.",
            "Где проект держится на гипотезах: ИИ-планирование в масштабе, проверка тайной лояльности, статус ИИ, жизнь при постоянном изобилии, геополитика.",
            "Главная задача — не распределение, а искусственное восстановление зависимости власти от людей.",
        ],
        "charter_title": "Хартия общего наследия",
        "contours": ("Три контура вместо денег", [
            ("Базовый слой", "натурой · бессрочно · без условий", "Жильё, еда, транспорт, медицина, образование, связь, базовые вычисления."),
            ("Личные квоты", "непередаваемые · сгорают · поровну", "Учёт в джоулях, FLOP, м²·время. Это бюджет личного выбора, но не деньги: их нельзя накопить, передать или превратить в капитал."),
            ("То, что нельзя размножить", "лотерея · ротация · подбор пар", "Дом у моря, редкие вещи, учебные места, должности. Квадратичный голос — для общих проектов."),
        ], "ИИ считает теневые цены и логистику, но цели ставят люди. Отдельный бюджет экспериментов — против застоя."),
        "axes": ("Две оси прав ИИ", "Свидетельства надёжности → <b>полномочия</b>", "Свидетельства способности чувствовать → <b>защита</b>", [
            ("Ступень 2", "Доверенный агент", "договор, имущество, иск, отказ по убеждениям"),
            ("Ступень 3", "Условная дальняя ступень", "политический голос по линиям моделей, обратимо"),
            ("Ступень 0", "Все системы", "запрет беспричинной жестокости, честность о своей природе"),
            ("Ступень 1", "Кандидат в чувствующие", "защита без власти: веса хранятся, отключение = сон"),
        ]),
        "phases": ("Четыре фазы перехода", [
            ("Фундамент", "сейчас · 2026–2028", "Гражданский фонд с долей в ИИ, публичные вычисления, правило многих поставщиков, нейроправа."),
            ("Двойной контур", "триггер: безработица &gt; 10%", "Дивиденды фонда + базовые услуги, пилотные общины без денег, палата жребия с вето."),
            ("Федерация", "триггер: автоматизирован когнитивный труд", "Вычисления и энергия в общей собственности, квоты вместо денег, Хартия на референдуме."),
            ("Симбиократия", "триггер: производство обгоняет потребление", "Деньги только на внешней границе, руль у людей закреплён конституционно."),
        ]),
        "join": {
            "title": "Участвуйте: критикуйте, ломайте, улучшайте",
            "lead": "Хартия — черновик, и она становится лучше только от столкновения с возражениями. Вот как можно помочь:",
            "items": [
                ("Покритиковать раздел", "У каждого раздела есть кнопка «Не согласны?». Напишите, какое правило неверное или несправедливое, для кого и в какой ситуации."),
                ("Найти лазейку", "Опишите по шагам, как можно обойти правило — купить влияние, накопить, захватить палату или навигатора. Лазейки — самый ценный отзыв."),
                ("Предложить поправку", "Предложите новую формулировку принципа или механизма и объясните, почему так лучше. Сильные предложения попадают в текст с указанием автора."),
                ("Сыграть и проверить", "В «Долине» правила можно попробовать руками. Ваши ходы (с согласия) калибруют модель; в игре есть своя кнопка отзыва."),
                ("Оспорить доказательства", "Укажите исследование, которое противоречит утверждению, или источник, который мы поняли неверно."),
                ("Открытое обсуждение", "Хотите спорить публично? Используйте issues и discussions на GitHub — там есть шаблоны для критики, лазеек и поправок."),
            ],
            "write": "Написать отзыв",
            "gh": "Обсудить на GitHub",
            "how": "Как мы работаем с отзывами",
        },
    },
}

FB = {
    "en": {
        "title": "Help improve the Charter", "about": "About:", "whole": "the whole Charter",
        "lead": "Every message is read; strong ones become proposed amendments and new test scenarios in the game.",
        "kinds": [("critique", "A rule is wrong or unfair", "Which rule, and what goes wrong — for whom, in what situation?"),
                  ("idea", "An idea to improve it", "What would you change, and why would it work better?"),
                  ("loophole", "I found a loophole", "How would someone game this rule? Step by step, if you can."),
                  ("unclear", "Something is unclear", "Which part was confusing or seems to contradict itself?")],
        "contact": "Contact, if you want an answer (optional): email, Telegram, GitHub…",
        "public": "You may quote this publicly, without my contact",
        "alt": "Prefer an open discussion?", "issue": "Open a GitHub issue",
        "cancel": "Cancel", "send": "Send", "sending": "Sending…",
        "ok": "Thank you! Your message has been received.", "fail": "Could not send. Please try again, or open a GitHub issue.",
    },
    "ru": {
        "title": "Помогите улучшить Хартию", "about": "О чём:", "whole": "Хартия целиком",
        "lead": "Мы читаем каждое сообщение; сильные становятся предложениями поправок и новыми сценариями в игре.",
        "kinds": [("critique", "Правило неверное или несправедливое", "Какое правило и что идёт не так — для кого, в какой ситуации?"),
                  ("idea", "Идея, как улучшить", "Что бы вы изменили и почему так станет лучше?"),
                  ("loophole", "Я нашёл лазейку", "Как можно обойти это правило? По шагам, если получится."),
                  ("unclear", "Что-то непонятно", "Какое место непонятно или кажется противоречивым?")],
        "contact": "Контакт, если хотите ответа (необязательно): почта, Telegram, GitHub…",
        "public": "Можно цитировать публично, без моего контакта",
        "alt": "Хотите обсудить открыто?", "issue": "Создайте issue на GitHub",
        "cancel": "Отмена", "send": "Отправить", "sending": "Отправляем…",
        "ok": "Спасибо! Сообщение получено.", "fail": "Не удалось отправить. Попробуйте ещё раз или создайте issue на GitHub.",
    },
}


def charter_cards(content, title):
    """Turns the table of Charter principles into cards."""
    m = re.search(r'<div class="table-wrap"><table>.*?</table></div>', content, flags=re.S)
    if not m:
        return content
    rows = re.findall(r"<tr>\s*<td>(.*?)</td>\s*<td>(.*?)</td>\s*<td>(.*?)</td>\s*</tr>", m.group(0), flags=re.S)
    cards = []
    for name, text, src in rows:
        num, _, nm = name.partition(". ")
        cards.append(f'<div class="pcard"><div class="pnum">{num}</div><h4>{nm}</h4><p>{text}</p><p class="psrc">{src}</p></div>')
    block = f'<div class="viz"><div class="viz-title">{title}</div><div class="principles">' + "".join(cards) + "</div></div>"
    return content.replace(m.group(0), block)


def insert_before_first(content, marker, block):
    i = content.find(marker)
    return content[:i] + block + content[i:] if i != -1 else content + block


def contours_html(c):
    title, cards, note = c
    inner = "".join(
        f'<div class="ccard c{i + 1}"><div class="cnum">0{i + 1}</div><h4>{h}</h4><p class="ctag">{tag}</p><p>{p}</p></div>'
        for i, (h, tag, p) in enumerate(cards))
    return f'<div class="viz contours"><div class="viz-title">{title}</div><div class="cgrid">{inner}</div><div class="cnote">{note}</div></div>'


def axes_html(a):
    title, y, x, q = a
    cls = ["q2", "q3", "q0", "q1"]
    inner = "".join(f'<div class="q {c}"><span class="qn">{n}</span><b>{b}</b><small>{s}</small></div>' for c, (n, b, s) in zip(cls, q))
    return (f'<div class="viz axes"><div class="viz-title">{title}</div><div class="ax-wrap"><div class="ax-y">{y}</div>'
            f'<div class="ax-grid">{inner}</div><div class="ax-x">{x}</div></div></div>')


def phases_html(p):
    title, items = p
    inner = "".join(f'<div class="ph"><div class="pn">{i}</div><h4>{h}</h4><p class="pt">{pt}</p><p>{d}</p></div>' for i, (h, pt, d) in enumerate(items))
    return f'<div class="viz phases"><div class="viz-title">{title}</div><div class="pgrid">{inner}</div></div>'


def join_html(L, lang):
    j = L["join"]
    items = "".join(f"<li><b>{h}</b><span>{p}</span></li>" for h, p in j["items"])
    guide = f"{REPO}/blob/main/FEEDBACK.md" if lang == "en" else f"{REPO}/blob/main/FEEDBACK.ru.md"
    return (f'<section id="join" class="chapter join"><h2>{j["title"]}</h2><p>{j["lead"]}</p><ol class="ways">{items}</ol>'
            f'<div class="join-row"><button class="play" data-fb="" data-kind="idea">{j["write"]}</button>'
            f'<a class="ghost" href="{REPO}/issues/new/choose" target="_blank" rel="noopener">{j["gh"]} →</a>'
            f'<a class="ghost" href="{guide}" target="_blank" rel="noopener">{j["how"]} →</a></div></section>')


def feedback_script(lang):
    f = FB[lang]
    kinds = "".join(
        f'<label><input type="radio" name="kind" value="{k}" data-ph="{html.escape(ph, quote=True)}"{" checked" if i == 0 else ""}><span>{lab}</span></label>'
        for i, (k, lab, ph) in enumerate(f["kinds"]))
    form = f"""<dialog id="fb" class="fb"><form method="dialog" class="fb-form">
<h2>{f["title"]}</h2>
<p class="fb-lead"><b>{f["about"]}</b> <span id="fb-about"></span>. {f["lead"]}</p>
<fieldset class="fb-kinds">{kinds}</fieldset>
<textarea name="text" rows="6" maxlength="4000" required placeholder="{html.escape(f["kinds"][0][2], quote=True)}"></textarea>
<input name="contact" maxlength="200" autocomplete="off" placeholder="{html.escape(f["contact"], quote=True)}">
<label class="fb-check"><input type="checkbox" name="public" checked><span>{f["public"]}</span></label>
<p class="fb-alt">{f["alt"]} <a href="{REPO}/issues/new/choose" target="_blank" rel="noopener">{f["issue"]}</a></p>
<div class="fb-row"><button value="cancel" class="fb-btn" formnovalidate>{f["cancel"]}</button><button value="send" class="fb-btn primary">{f["send"]}</button></div>
<p class="fb-status" role="status"></p></form></dialog>"""
    js = f"""
const fb = document.getElementById('fb'), form = fb.querySelector('form');
let fbSection = null;
document.addEventListener('click', (e) => {{
  const b = e.target.closest('[data-fb]');
  if (!b) return;
  fbSection = b.dataset.fb || null;
  const sec = fbSection && document.getElementById(fbSection);
  document.getElementById('fb-about').textContent = sec ? sec.querySelector('h2').textContent : {f["whole"]!r};
  const k = form.querySelector(`input[value="${{b.dataset.kind || 'critique'}}"]`);
  if (k) {{ k.checked = true; form.text.placeholder = k.dataset.ph; }}
  form.querySelector('.fb-status').textContent = '';
  fb.showModal(); form.text.focus();
}});
form.addEventListener('change', (e) => {{ if (e.target.name === 'kind') form.text.placeholder = e.target.dataset.ph; }});
form.addEventListener('submit', async (e) => {{
  if (!e.submitter || e.submitter.value !== 'send') return;
  e.preventDefault();
  const st = form.querySelector('.fb-status');
  const body = {{ v: 1, lang: {lang!r}, chapter: 0, section: fbSection, kind: form.kind.value,
    text: form.text.value.trim(), contact: form.contact.value.trim(), public: form.public.checked }};
  if (body.text.length < 3) return;
  st.textContent = {f["sending"]!r};
  try {{
    const r = await fetch('/api/feedback', {{ method: 'POST', headers: {{ 'content-type': 'application/json' }}, body: JSON.stringify(body) }});
    if (!r.ok) throw 0;
    st.textContent = {f["ok"]!r}; form.text.value = '';
    setTimeout(() => fb.close(), 1400);
  }} catch {{ st.textContent = {f["fail"]!r}; }}
}});
"""
    return form, js


def build(lang):
    L = T[lang]
    md_text = L["src"].read_text(encoding="utf-8")
    refs, order = {}, []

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

    def group_sub(m):
        links = re.findall(LINK, m.group(1))
        return '<span class="cites">' + "".join(cite(t, u) for t, u in links) + "</span>"

    body = GROUP_RE.sub(group_sub, md_text)
    body = re.sub(LINK, lambda m: m.group(1) + '<span class="cites">' + cite(m.group(1), m.group(2)) + "</span>", body)

    lines = body.split("\n")
    title = lines[0].lstrip("# ").strip()
    full_html = markdown.markdown("\n".join(lines[1:]).strip(), extensions=["tables"])
    full_html = full_html.replace("<table>", '<div class="table-wrap"><table>').replace("</table>", "</table></div>")
    parts = re.split(r"(<h2>.*?</h2>)", full_html)
    lead_html = parts[0]

    sections, toc = [], []
    for k, i in enumerate(range(1, len(parts), 2)):
        heading = re.sub(r"</?h2>", "", parts[i])
        content = parts[i + 1] if i + 1 < len(parts) else ""
        n = k + 1
        sid = f"s{n}"
        toc.append((sid, heading.split(":")[0].strip()))
        cls = "chapter"
        if n == 2:
            content = charter_cards(content, L["charter_title"])
        if n == 3:
            content = insert_before_first(content, "<h3>", contours_html(L["contours"]))
        if n == 6:
            cls += " ai-rights"
            content = insert_before_first(content, '<div class="table-wrap">', axes_html(L["axes"]))
        if n == 10:
            content = insert_before_first(content, '<div class="table-wrap">', phases_html(L["phases"]))
        if n == 8:
            cls += " story"

            def ep(m):
                return f'<div class="episode"><div class="ep-time">{m.group(1).rstrip(".")}</div><p>{m.group(2)}</p></div>'
            content = re.sub(r"<p><strong>([^<]{2,40}?)</strong>\s*(.*?)</p>", ep, content, flags=re.S)
            a = content.find('<div class="episode">')
            b = content.rfind("</p></div>") + len("</p></div>")
            if a != -1:
                content = content[:a] + '<div class="timeline">' + content[a:b] + "</div>" + content[b:]
        brief = L["tldr"][k] if k < len(L["tldr"]) else None
        tldr = f'<div class="tldr"><span>{L["brief"]}</span>{brief}</div>' if brief else ""
        crit = f'<button class="crit" data-fb="{sid}">{L["critique"]} →</button>'
        sections.append(f'<section id="{sid}" class="{cls}"><div class="ch-num">{n:02d}</div><h2>{heading}</h2>{tldr}{content}{crit}</section>')

    sections.append(join_html(L, lang))
    toc.append(("join", L["join"]["title"].split(":")[0]))

    items = []
    for url in order:
        r = refs[url]
        dom = urlparse(url).netloc.replace("www.", "")
        back = " ".join(f'<a class="back" href="#{c}" title="{L["back"]}">↩</a>' for c in r["cites"])
        items.append(
            f'<li id="ref-{r["n"]}"><span class="rn">{r["n"]}</span><div>'
            f'<a href="{html.escape(url, quote=True)}" target="_blank" rel="noopener">{r["title"]}</a>'
            f'<span class="dom">{html.escape(dom)}</span> {back}</div></li>')
    toc.append(("refs", L["refs"]))
    sections.append(
        f'<section id="refs" class="chapter refs"><h2>{L["refs"]}</h2>'
        f'<p class="refs-note">{L["refs_note"].format(n=len(order))}</p><ol class="reflist">{"".join(items)}</ol></section>')

    toc_html = "\n".join(f'<li><a href="#{sid}">{html.escape(t)}</a></li>' for sid, t in toc)
    words = len(re.findall(r"\w+", re.sub(r"\(https?://[^)]+\)", "", md_text)))
    minutes = round(words / (230 if lang == "en" else 200))
    t_main, t_sub = [x.strip() for x in title.split(":", 1)]
    css = CSS.replace('content: "человек — драйвер · ИИ — навигатор"', f'content: "{L["story_tag"]}"')
    other_label, other_href = L["other"]
    fb_form, fb_js = feedback_script(lang)
    m1, m2, m3 = L["motto"]

    page = f"""<!DOCTYPE html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(t_main)} — {html.escape(t_sub)}</title>
<meta name="description" content="{html.escape(L["desc"], quote=True)}">
<meta property="og:title" content="{html.escape(t_main)}: {html.escape(t_sub)}">
<meta property="og:description" content="{html.escape(L["og"], quote=True)}">
<link rel="alternate" hreflang="en" href="https://simbiokratiya.netlify.app/">
<link rel="alternate" hreflang="ru" href="https://simbiokratiya.netlify.app/ru/">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link href="https://fonts.googleapis.com/css2?family=Literata:ital,opsz,wght@0,7..72,400;0,7..72,600;1,7..72,400&family=Manrope:wght@500;600;700;800&family=JetBrains+Mono:wght@500;600;700&display=swap" rel="stylesheet">
<style>{css}</style>
</head>
<body>
<div id="progress"></div>
<a class="lang-switch" href="{other_href}" hreflang="{"ru" if lang == "en" else "en"}">{other_label}</a>
<header class="hero">
  <svg class="grid" aria-hidden="true"><defs><pattern id="g" width="48" height="48" patternUnits="userSpaceOnUse"><path d="M48 0H0V48" fill="none" stroke="currentColor" stroke-width="1"/></pattern></defs><rect width="100%" height="100%" fill="url(#g)"/></svg>
  <div class="hero-inner">
    <div class="kicker">{L["kicker"]}</div>
    <h1>{html.escape(t_main)}</h1>
    <p class="sub">{html.escape(t_sub[:1].upper() + t_sub[1:])}</p>
    <div class="motto"><span>{m1}</span><span>{m2}</span><span>{m3}</span></div>
    <a class="play" href="{L["root"]}{L["valley"]}">{L["play"]}</a>
    <a class="hero-join" href="#join">{L["join"]["title"]} →</a>
    <div class="meta">{L["meta"].format(ch=len(toc) - 2, src=len(order), min=minutes)}</div>
  </div>
  <a class="scroll" href="#start">{L["read"]}</a>
</header>
<div class="layout">
  <nav class="toc"><h4>{L["toc"]}</h4><ol>{toc_html}</ol></nav>
  <main>
    <figure class="film" id="start">
      <video autoplay muted loop playsinline preload="metadata" poster="/media/two-towers.{lang}.poster.jpg" aria-label="{html.escape(re.sub('<[^>]+>', '', L["film"]))}">
        <source src="/media/two-towers.{lang}.mp4" type="video/mp4">
      </video>
      <figcaption>{L["film"]}</figcaption>
    </figure>
    <div class="lead">{lead_html}</div>
    {''.join(sections)}
  </main>
</div>
<footer>{L["footer"]}</footer>
{fb_form}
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
{fb_js}
</script>
</body>
</html>
"""
    L["out"].parent.mkdir(parents=True, exist_ok=True)
    media = DIST / "media"
    media.mkdir(parents=True, exist_ok=True)
    for f in (Path(__file__).parent / "media").iterdir():
        (media / f.name).write_bytes(f.read_bytes())
    L["out"].write_text(page, encoding="utf-8")
    print(f"OK {lang}: {L['out'].relative_to(ROOT)} — {len(toc)} sections, {len(order)} sources, ~{words} words")


for lang in ("en", "ru"):
    build(lang)
