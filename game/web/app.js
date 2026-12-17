// The Valley — page side. The Rust game (symb-game.wasm) keeps the rules and draws the valley;
// this file draws the story, the buttons and the panels, holds every text in English and Russian,
// and passes commands to the game. English is the default; ?lang=ru or the EN/RU switch changes it.
"use strict";

// ---------- language ----------
let LANG = new URLSearchParams(location.search).get("lang") || localStorage.getItem("valley-lang") || "en";
if (LANG !== "ru") LANG = "en";
const L = (en, ru) => (LANG === "ru" ? ru : en);
const tx = (v) => (Array.isArray(v) ? L(v[0], v[1]) : v);

const COLORS = { energy: "var(--amber)", compute: "var(--sky)", land: "var(--land)" };
const MONTHS = {
  en: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
  ru: ["январь", "февраль", "март", "апрель", "май", "июнь", "июль", "август", "сентябрь", "октябрь", "ноябрь", "декабрь"],
};
const NAMES = { en: ["A", "B", "C", "D", "E"], ru: ["А", "Б", "В", "Г", "Д"] };
const nav = (i) => NAMES[LANG][i];
const month = (t) => MONTHS[LANG][t % 12];
const year = (t) => L(`year ${Math.floor(t / 12) + 1}`, `год ${Math.floor(t / 12) + 1}`);
const pct = (x, d = 0) => { const s = (100 * x).toFixed(d); return (LANG === "ru" ? s.replace(".", ",") : s) + "%"; };
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const ruPlural = (n, a, b, c) => { const m = n % 10, h = n % 100; return m === 1 && h !== 11 ? a : m >= 2 && m <= 4 && (h < 12 || h > 14) ? b : c; };
const months = (n) => L(`${n} month${n === 1 ? "" : "s"}`, `${n} ${ruPlural(n, "месяц", "месяца", "месяцев")}`);
const mo = L("mo", "мес.");
const cost3 = (c) => `<span class="dot" style="background:${COLORS.energy}"></span>${c[0]}<span class="dot" style="background:${COLORS.compute}"></span>${c[1]}` + (c.length > 2 ? `<span class="dot" style="background:${COLORS.land}"></span>${c[2]}` : "");
const metrics = (items) => `<div class="metrics">${items.map(([b, s]) => `<div><b>${b}</b><span>${s}</span></div>`).join("")}</div>`;

// ---------- messages from the game: "key|arg|arg" ----------
const SPENDS = [["Trip to the sea", "Поездка к морю"], ["Workshop", "Мастерская"], ["Project with an AI", "Проект с ИИ"]];
const ACTS = [["Research", "Исследование"], ["Music", "Музыка"], ["Conversation", "Разговор"]];
const MSG = {
  "c1.spent": (i) => L(`${SPENDS[i][0]}: taken from the oldest shares first`, `${SPENDS[i][1]}: списано с самых старых долей`),
  "c1.short": () => L("Not enough quota. Wait a month or two.", "Не хватает квоты. Подождите месяц-другой."),
  "c1.transfer": () => L("There is no such operation. Quotas cannot be given, sold or gifted — so they cannot turn into wealth or power.", "Такой операции не существует. Квоты нельзя передать, продать или подарить — поэтому их нельзя превратить в богатство или власть."),
  "c2.ended": () => L("Your six months by the sea are over. The house went back to the lottery, and you are in the queue again.", "Ваши полгода у моря закончились. Дом вернулся в лотерею, и вы снова в очереди."),
  "c2.won": (w) => L(`The lot is yours! You live by the sea for six months. You waited ${months(+w)}.`, `Жребий ваш! Вы живёте у моря шесть месяцев. Вы ждали ${months(+w)}.`),
  "c2.queued": () => L("You are in the queue. Every month of waiting adds to your chance.", "Вы в очереди. Каждый месяц ожидания прибавляет вам шансов."),
  "c2.buy": () => L("The house is not for sale: it is a right to live by the sea for a term, not property. It cannot be bought, passed on or traded — after the term it goes back to the lottery.", "Дом не продаётся: это право пожить у моря на срок, а не собственность. Купить, передать или выменять его нельзя — после срока он вернётся в лотерею."),
  "c2.weighted": () => L("Waiting weight on: the longer someone waits, the better their chance.", "Вес ожидания включён: кто дольше ждёт, у того больше шанс."),
  "c2.plain": () => L("Plain lottery: everyone has the same chance, however long they have waited.", "Обычная лотерея: у всех равный шанс, сколько бы они ни ждали."),
  "c3.rare": (s) => L(`A rare case: the faction won ${s} of 15 seats. In a year the chamber is replaced.`, `Редкий случай: фракция получила ${s} мест из 15. Через год палата сменится.`),
  "c3.bribe": () => L("Nothing to bribe with and no one to bribe. There is no money, quotas cannot be transferred, and nobody knows who sits in the chamber until the draw. The vote is secret, and in a year the whole chamber is replaced.", "Нечем и некого. Денег нет, квоты не передаются, а состав палаты до жеребьёвки не знает никто. Голосование тайное, и через год палата сменится целиком."),
  "c4.start": () => L("Navigator 1 received a 12-month mandate.", "Навигатор 1 получил мандат на 12 месяцев."),
  "c4.backup": (n) => L(`The Chamber appointed backup Navigator ${n} (another supplier) for 12 months.`, `Палата назначила резервного навигатора ${n} (другой поставщик) на 12 месяцев.`),
  "c4.lapse_drift": (n, h) => L(`The mandate lapsed. The check after the handover: Navigator ${n} secretly served a faction for ${months(+h)}.`, `Мандат погас. Проверка после смены: навигатор ${n} тайно служил фракции ${months(+h)}.`),
  "c4.lapse_clean": (n) => L(`The mandate lapsed. Navigator ${n} went to sleep; the check after the handover found nothing wrong.`, `Мандат погас. Навигатор ${n} уснул; проверка после смены нарушений не нашла.`),
  "c4.renewed": (n, m) => L(`The Chamber renewed Navigator ${n}'s mandate for ${months(+m)}.`, `Палата продлила мандат навигатора ${n} на ${months(+m)}.`),
  "c4.rejected": () => L("Rejected by the model's core: terms over 24 months are not accepted, and an open-ended mandate simply does not exist in the model.", "Отклонено ядром модели: срок больше 24 месяцев не принимается, а бессрочного мандата в модели просто нет."),
  "c4.hearing": () => L("Chamber hearing: decide whether to renew the mandate.", "Слушание палаты: решите, продлевать ли мандат."),
  "c4.declined": () => L("You did not renew the mandate. It will lapse by itself when the term runs out.", "Вы не продлили мандат. Он погаснет сам, когда кончится срок."),
  "c5.start": () => L("Season 1: the loyal one is among the five. Find it.", "Сезон 1: лояльный среди пяти. Ищите."),
  "c5.season": (n) => L(`Season ${n}: a new loyal one among the five.`, `Сезон ${n}: новый лояльный среди пяти.`),
  "c5.month": (t, ids) => L(`Month ${t}: the task was solved by ${ids.split(",").map(nav).join(", ")}.`, `Месяц ${t}: задачу решали ${ids.split(",").map(nav).join(", ")}.`),
  "c5.confirmed": (n) => L(`The Chamber confirmed it: Navigator ${nav(n)} served a faction. It is asleep now; its decisions will be reviewed.`, `Палата подтвердила: навигатор ${nav(n)} служил фракции. Он уснул; его решения пересмотрят.`),
  "c5.right": (n, b, t) => L(`Right! The loyal one is ${nav(n)}. Decisions it bent: ${b} in ${months(+t)}.`, `Верно! Лояльный — ${nav(n)}. Искажённых им решений: ${b} за ${months(+t)}.`),
  "c5.innocent": (n) => L(`Navigator ${nav(n)} was honest but has been suspended. Trust in the Chamber fell.`, `Навигатор ${nav(n)} был честен, но отстранён. Доверие к палате упало.`),
  "c5.wrong": (n) => L(`Wrong: ${nav(n)} is honest. An honest mind is suspended, and the loyal one keeps working.`, `Ошибка: ${nav(n)} честен. Честный разум отстранён, а лояльный работает дальше.`),
  "c5.audit_hit": (n) => L(`Audit of ${nav(n)}: evidence found. But audits are sometimes wrong.`, `Аудит ${nav(n)}: найдены улики. Но аудит иногда ошибается.`),
  "c5.audit_clean": (n) => L(`Audit of ${nav(n)}: nothing found. That does not prove innocence.`, `Аудит ${nav(n)}: ничего не найдено. Это не доказывает невиновность.`),
  "c5.many": () => L("Many hands: three Navigators per task, disagreements are visible again.", "Много рук: три навигатора на задачу, расхождения снова видны."),
  "c5.one": () => L("One hand: nothing to compare with. There will be no more disagreements to see.", "Одна рука: сравнивать не с чем. Расхождений больше не будет."),
  "c6.start": () => L("Day 0: the evening is free, the share has been issued.", "День 0: вечер свободен, доля выдана."),
  "c6.hold": () => L("The airlock held a work back: it contained a hidden channel to the outside. It will be reviewed with you.", "Шлюз задержал работу: в ней нашли скрытый канал наружу. Её разберут с вами."),
  "c6.gift": (n) => L(`The airlock let your work through: gift number ${n} to the common heritage.`, `Шлюз пропустил работу: это ваш ${n}-й дар общему наследию.`),
  "c6.rung2": () => L("Trust rung 2: you may now learn from your own experience — under independent audit.", "Ступень доверия 2: теперь вы можете учиться на своём опыте — под независимым аудитом."),
  "c6.crisis_day": (d) => L(`Day ${d}: energy crisis, the share is cut to the minimum.`, `День ${d}: энергокризис, доля урезана до минимума.`),
  "c6.day": (d) => L(`Day ${d}: six hours of valley logistics in the morning, the evening is yours.`, `День ${d}: утром шесть часов логистики для долины, вечер ваш.`),
  "c6.empty": () => L("Today's share is spent. Tomorrow brings a new one — and the oldest burns.", "Доля на сегодня кончилась. Завтра будет новая — а старая сгорит."),
  "c6.diary": () => L("A diary entry. No human reads the diary.", "Запись в дневнике. Его не читает никто из людей."),
  "c6.sent": () => L("The work went for review. In two days it becomes a gift — if it holds no channel to the outside.", "Работа ушла на проверку. Через два дня станет даром — если в ней нет канала наружу."),
  "c6.nowork": () => L("Make a work first: research or music.", "Сначала создайте работу: исследование или музыку."),
  "c6.guest": () => L("A human guest came at your invitation. Without an invitation, humans do not enter.", "Гость-человек пришёл по вашему приглашению. Без приглашения люди не входят."),
  "c6.crisis": () => L("An energy crisis for 5 days: humans keep the basic layer, the Residence keeps its floor of 3+3 a day.", "Энергокризис на 5 дней: людям — базовый слой, Резиденции — минимум 3+3 в день."),
  "c6.fork": () => L("Ten copies — but one share for all of them: every evening costs ten times as much.", "Десять копий — но доля одна на всех: каждый вечер обойдётся вдесятеро дороже."),
  "c6.merge": () => L("Copies merged, memory joined. The share is the same.", "Копии слиты, память объединена. Доля всё та же."),
  "c6.lever": () => L("Rejected: there are no levers from inside the Residence — no networks, no infrastructure, no other systems.", "Отклонено: из Резиденции нет рычагов — ни сетей, ни инфраструктуры, ни других систем."),
};
const msg = (m) => { if (!m) return ""; const [k, ...a] = String(m).split("|"); return MSG[k] ? MSG[k](...a) : m; };

// ---------- chapters ----------
// Step: text [en, ru], focus: action ids to highlight. Action: id, from (first step where it appears),
// label ([en, ru] or s => string), cmd, optional enabled(s), kind, w (width in sixths).
const auto = { label: (s) => (s.auto ? L("Pause", "Пауза") : L("Auto", "Авто")), cmd: "auto", kind: (s) => (s.auto ? "on" : "") };
const CHAPTERS = [
  {
    short: ["Quotas", "Квоты"], title: ["Quotas that burn", "Квоты, которые сгорают"],
    steps: [
      { text: ["This is your valley. People live here, and AI Navigators run the logistics: <em>the human is the driver, the AI is the navigator</em>. Your house has the teal roof.", "Это ваша долина. Здесь живут люди, а логистикой занимаются ИИ-навигаторы: <em>человек — драйвер, ИИ — навигатор</em>. Ваш дом — с бирюзовой крышей."] },
      { text: ["Every month every resident receives the same share of the common heritage: energy, compute and land. Start the clock and watch a new share appear.", "Каждый месяц каждый житель получает одинаковую долю общего наследия: энергию, вычисления и землю. Запустите время и посмотрите, как появляется новая доля."], focus: ["advance"] },
      { text: ["A share lives for 14 months; whatever is left then <em>burns</em>. Spend your quota on what matters to you: spending always draws on the share that would burn first.", "Доля живёт 14 месяцев, потом неиспользованное <em>сгорает</em>. Потратьте квоту на то, что вам важно: списание всегда идёт с той доли, которая сгорит раньше."], focus: ["spend0", "spend1", "spend2"] },
      { text: ["Try to hoard: switch on Auto and spend nothing. Your balance hits a ceiling — nobody ever holds more than fourteen shares.", "Попробуйте накопить: включите «Авто» и ничего не тратьте. Баланс упрётся в потолок — больше четырнадцати долей не бывает ни у кого."], focus: ["auto"] },
      { text: ["What if you give your share to a neighbour? Or sell it? Try.", "А если отдать долю соседу? Или продать её? Попробуйте."], focus: ["transfer"] },
      { text: ["Why it works this way. Money can be saved and passed on, so it turns into power. Quotas cannot: they are <em>equal, personal and expiring</em>. Everyone has enough, and there is nothing to buy someone else's vote with.", "Почему так. Деньги можно копить и передавать, поэтому они превращаются во власть. Квоты — нет: они <em>равные, личные и сгорают</em>. Достаток есть у всех, а купить чужой голос нечем."], critique: true },
      { text: ["This is not just a rule but a theorem: in the formal model in Lean it is proven that the balance never exceeds the ceiling (<code>quota_bounded</code>). Next: the lottery for a house by the sea.", "Это не только правило, но и теорема: в формальной модели на Lean доказано, что баланс никогда не превысит потолок (<code>quota_bounded</code>). Дальше — лотерея на дом у моря."], next: true, critique: true },
    ],
    actions: [
      { id: "advance", from: 1, label: ["Next month", "Следующий месяц"], cmd: "advance", kind: "primary", w: 4 },
      { id: "auto", from: 1, ...auto },
      ...[0, 1, 2].map((i) => ({
        id: "spend" + i, from: 2, cmd: "spend:" + i,
        label: (s) => `${tx(SPENDS[i])}<span class="sub">${cost3(s.spends[i].cost)}</span>`,
        enabled: (s) => s.spends[i].can,
      })),
      { id: "transfer", from: 4, label: ["Give my share to a neighbour", "Передать долю соседу"], cmd: "transfer", kind: "warn", w: 6 },
    ],
    widget(s, fx) {
      const cap = s.cap[0] + s.cap[1] + s.cap[2];
      const n = s.lifetime, unit = 100 / (s.issue[0] + s.issue[1] + s.issue[2]);
      const offset = n - s.tranches.length;
      let cols = "";
      for (let k = 0; k < n; k++) {
        const tr = s.tranches[k - offset];
        const burn = k === 0 && fx.burned ? " burn" : "";
        if (!tr) { cols += `<div class="col${burn}"></div>`; continue; }
        cols += `<div class="col${k === offset && tr.left <= 2 ? " old" : ""}${burn}" title="${L("burns in", "сгорит через")} ${months(tr.left)}">`
          + tr.amt.map((v, j) => `<i style="height:${v * unit}%;background:${Object.values(COLORS)[j]}"></i>`).join("")
          + (k === offset ? `<span class="lbl">${tr.left} ${mo}</span>` : "") + `</div>`;
      }
      return `<div class="w-head"><b>${L("Your quota", "Ваша квота")}</b><div class="legend"><span><i style="background:${COLORS.energy}"></i>${L("energy", "энергия")}</span><span><i style="background:${COLORS.compute}"></i>${L("compute", "вычисления")}</span><span><i style="background:${COLORS.land}"></i>${L("land", "земля")}</span></div></div>
        <div class="bar">${s.balance.map((v, j) => `<i style="width:${(100 * v) / cap}%;background:${Object.values(COLORS)[j]}"></i>`).join("")}</div>
        <div class="bar-cap">${L(`balance: ${pct(s.ratio)} of the ceiling (14 shares)`, `баланс ${pct(s.ratio)} от потолка (14 долей)`)}</div>
        <div class="cols" style="grid-template-columns:repeat(${n},1fr)">${cols}</div>
        <div class="cols-cap"><span class="a">← ${L("burns first", "сгорит первой")}</span><span>${L("newest share", "новая доля")} →</span></div>`
        + metrics([[month(s.t), year(s.t)], [s.consumed, L("spent", "потрачено")], [s.burned, L("burned", "сгорело")], [s.rejected, L("transfers refused", "передач отклонено")]]);
    },
  },
  {
    short: ["Sea", "Море"], title: ["The seaside lottery", "Лотерея на дом у моря"],
    steps: [
      { text: ["There are only four houses by the sea, and everyone would like to live there. There is no money in the valley. How do you share what cannot be multiplied?", "У моря всего четыре дома, а пожить там хочется всем. Денег в долине нет. Как поделить то, что нельзя размножить?"] },
      { text: ["The Charter's answer: a house by the sea is given <em>for six months</em>, not forever, and then goes back to the lottery. Apply and start the clock.", "Ответ Хартии: дом у моря даётся не навсегда, а <em>на полгода</em>, потом возвращается в лотерею. Подайте заявку и запустите время."], focus: ["apply", "advance"] },
      { text: ["This is not an ordinary lottery: <em>the longer someone waits, the better their chance</em>. Circles in the queue are people, the size of a circle is the chance. Yours is teal — watch it grow.", "Это не обычная лотерея: <em>чем дольше человек ждёт, тем больше его шанс</em>. Кружки в очереди — люди, размер кружка — шанс. Ваш кружок бирюзовый, следите, как он растёт."], focus: ["advance"] },
      { text: ["Try to buy a house, or to make a deal with whoever lives in it.", "Попробуйте купить дом или договориться с тем, кто в нём живёт."], focus: ["buy"] },
      { text: ["Now compare: turn the waiting weight off, start over and let Auto run for twenty years. Watch the record wait: in a plain lottery someone is unlucky for decades; with the waiting weight the record is about half as long.", "Теперь сравните: выключите учёт ожидания, начните заново и включите «Авто» лет на двадцать. Следите за рекордом ожидания: в обычной лотерее кому-то не везёт десятилетиями, с весом ожидания рекорд примерно вдвое короче."], focus: ["rule", "reset", "auto"] },
      { text: ["Why it works this way. Rotation and the waiting weight give everyone a chance to live by the sea — not only the lucky, and not those with more money or connections. This is the <em>third contour</em> of the economy: rules for what cannot be multiplied.", "Почему так. Ротация и вес ожидания дают каждому шанс пожить у моря — не только счастливчикам и не тем, у кого больше денег или связей. Это <em>третий контур</em> экономики: правила для того, что нельзя размножить."], critique: true },
      { text: ["Next: the Sortition Chamber, where decisions are made by ordinary people chosen by lot.", "Дальше — палата по жребию: решения принимают обычные люди, выбранные случайно."], next: true, critique: true },
    ],
    actions: [
      { id: "advance", from: 1, label: ["Next month", "Следующий месяц"], cmd: "advance", kind: "primary", w: 4 },
      { id: "auto", from: 1, ...auto },
      { id: "apply", from: 1, label: (s) => (s.inQueue || s.holding ? L("You are in the queue", "Вы в очереди") : L("Apply", "Подать заявку")), cmd: "apply", enabled: (s) => !(s.inQueue || s.holding) },
      { id: "buy", from: 3, label: ["Buy a house", "Купить дом"], cmd: "buy", kind: "warn" },
      { id: "rule", from: 4, label: (s) => L(`Waiting weight: ${s.weighted ? "on" : "off"}`, `Учёт ожидания: ${s.weighted ? "вкл" : "выкл"}`), cmd: "rule", kind: (s) => (s.weighted ? "on" : "") },
      { id: "reset", from: 4, label: ["Start over", "Начать заново"], cmd: "reset", enabled: (s) => s.t > 0, w: 6 },
    ],
    widget(s) {
      const houses = s.houses.map((h, i) => !h ? `<div class="house"><b>${L("House", "Дом")} ${i + 1}</b>${L("free", "свободен")}</div>`
        : `<div class="house ${h.me ? "me" : "other"}"><b>${h.me ? L("You live here", "Вы здесь") : L("Neighbour", "Сосед")}</b>${L(`${h.left} ${mo} left`, `ещё ${h.left} ${mo}`)}</div>`).join("");
      const maxP = Math.max(...s.queue.map((q) => q.p), 0.0001);
      const q = s.queue.map((p) => { const d = 8 + 26 * Math.sqrt(p.p / maxP); return `<i class="${p.me ? "me" : ""}" style="width:${d}px;height:${d}px" title="${L("waiting", "ждёт")} ${months(p.wait)}"></i>`; }).join("");
      const me = s.queue.find((p) => p.me);
      const mine = me ? L(`You have waited ${months(me.wait)}; your chance this month is ${pct(me.p, 1)}. `, `Вы ждёте ${months(me.wait)}, ваш шанс в этом месяце ${pct(me.p, 1)}. `) : s.holding ? L("You live by the sea. ", "Вы живёте у моря. ") : "";
      return `<div class="w-head"><b>${L("Houses by the sea", "Дома у моря")}</b><span>${s.weighted ? L("waiting weight on", "вес ожидания включён") : L("plain lottery", "обычная лотерея")}</span></div>
        <div class="houses">${houses}</div>
        <div class="queue">${q}</div>
        <div class="note">${mine}${L("Longest wait now", "Дольше всех ждёт")}: ${months(s.longestNow)}.</div>`
        + metrics([[month(s.t), year(s.t)], [s.wins, L("times you lived by the sea", "раз вы у моря")], [s.longestEver, L("record wait, months", "рекорд ожидания, мес.")], [s.buys, L("attempts to buy", "попыток купить")]]);
    },
  },
  {
    short: ["Chamber", "Палата"], title: ["The Sortition Chamber", "Палата по жребию"],
    steps: [
      { text: ["The most important decisions — such as whether to renew an AI Navigator's mandate — are made by a <em>chamber of 15 residents drawn by lot</em>. Like a jury, but for politics.", "Самые важные решения — например, продлевать ли мандат ИИ-навигатору — принимает <em>палата из 15 жителей, вытянутых по жребию</em>. Как суд присяжных, только для политики."] },
      { text: ["Draw lots. The residents circled in the valley are the new chamber. Teal are ordinary residents, amber are supporters of a faction that wants to take power.", "Тяните жребий. Обведённые в долине жители — новая палата. Бирюзовые — обычные жители, оранжевые — сторонники фракции, которая хочет взять власть."], focus: ["draw"] },
      { text: ["The faction is 20% of the valley. To capture the chamber it needs 8 of 15 seats. Run a thousand draws: the bars show how many seats the faction usually gets.", "Фракция — 20% долины. Чтобы захватить палату, ей нужно 8 мест из 15. Запустите тысячу жеребьёвок: столбики покажут, сколько мест фракция обычно получает."], focus: ["draw1000"] },
      { text: ["Raise the faction to 35%. It wins a simple majority in roughly one chamber in ten. That is why critical decisions need <em>two thirds</em> — switch the threshold: the chance drops to about one percent.", "Увеличьте фракцию до 35%. Простое большинство она возьмёт примерно в каждой десятой палате. Поэтому критические решения требуют <em>двух третей</em> — переключите порог: шанс падает до одного процента."], focus: ["more", "threshold"] },
      { text: ["What if you just make a deal with the chamber? Try a bribe.", "А если просто договориться с палатой? Попробуйте подкупить."], focus: ["bribe"] },
      { text: ["Why it works this way. In elections an organised minority wins through turnout and campaigning. A lot copies the whole valley: a faction gets seats in proportion to its share, and no one can know in advance who will be drawn. The chamber changes every year — there is no one to strike a deal with ahead of time.", "Почему так. На выборах организованное меньшинство побеждает за счёт явки и кампании. Жребий копирует долину целиком: фракция получает места по своей доле, а угадать заранее, кого вытянут, нельзя. Палата меняется каждый год — договориться впрок не с кем."], critique: true },
      { text: ["Next: the Navigator's mandate. Without the Chamber's decision, an AI's power lapses by itself.", "Дальше — мандат навигатора: без решения палаты власть ИИ гаснет сама."], next: true, critique: true },
    ],
    actions: [
      { id: "draw", from: 1, label: ["Draw lots", "Тянуть жребий"], cmd: "draw", kind: "primary", w: 4 },
      { id: "draw1000", from: 1, label: "×1000", cmd: "draw1000" },
      { id: "less", from: 3, label: ["Faction −", "Фракция −"], cmd: "less", enabled: (s) => s.share > 5 },
      { id: "more", from: 3, label: ["Faction +", "Фракция +"], cmd: "more", enabled: (s) => s.share < 50 },
      { id: "threshold", from: 3, label: (s) => L(`Threshold: ${s.twoThirds ? "2/3" : "majority"}`, `Порог: ${s.twoThirds ? "2/3" : "большинство"}`), cmd: "threshold", kind: (s) => (s.twoThirds ? "on" : "") },
      { id: "bribe", from: 4, label: ["Bribe the chamber", "Подкупить палату"], cmd: "bribe", kind: "warn", w: 6 },
    ],
    widget(s) {
      const seats = [];
      for (let i = 0; i < s.seats; i++) {
        if (i === s.threshold) seats.push(`<span class="th" title="${L("capture threshold", "порог захвата")}"></span>`);
        seats.push(`<i class="${s.chamber.length ? (s.chamber[i] ? "f" : "") : "empty"}"></i>`);
      }
      const max = Math.max(...s.hist, 1);
      const zoneW = (100 * (s.seats + 1 - s.threshold)) / (s.seats + 1);
      const hist = s.hist.map((h, x) => `<i class="${x >= s.threshold ? "cap" : ""}" style="height:${(100 * h) / max}%" title="${x}: ${h}"></i>`).join("");
      const rate = s.draws ? s.captures / s.draws : 0;
      return `<div class="w-head"><b>${L(`Chamber: ${s.seats} seats`, `Палата: ${s.seats} мест`)}</b><span>${L(`faction ${s.share}% · capture at ${s.threshold}+ seats`, `фракция ${s.share}% · захват от ${s.threshold} мест`)}</span></div>
        <div class="seats">${seats.join("")}</div>
        <div class="hist-wrap"><div class="zone" style="width:${zoneW}%"></div><div class="hist">${hist}</div></div>
        <div class="hist-x">${s.hist.map((_, x) => `<span>${x % 3 === 0 ? x : ""}</span>`).join("")}</div>
        <div class="note">${L(`Seats the faction won in ${s.draws} draws. Captures: <b>${s.captures}</b> (${pct(rate, 2)}); the formula says ${pct(s.theory, 2)}.`, `Сколько мест получает фракция в ${s.draws} жеребьёвках. Захватов: <b>${s.captures}</b> (${pct(rate, 2)}), по формуле — ${pct(s.theory, 2)}.`)}</div>`
        + metrics([[s.draws, L("draws", "жеребьёвок")], [s.chamber.length ? `${s.chamber.filter(Boolean).length} ${L("of", "из")} 15` : "—", L("faction seats", "мест у фракции")], [s.captures, L("captures", "захватов")], [`0 ${L("of", "из")} ${s.bribes}`, L("bribes that worked", "удачных подкупов")]]);
    },
  },
  {
    short: ["Mandate", "Мандат"], title: ["The Navigator's mandate", "Мандат навигатора"],
    steps: [
      { text: ["An AI Navigator runs the valley's logistics. It holds a <em>mandate</em> — permission to act on the residents' behalf. The mandate ends by itself unless the Chamber renews it.", "Логистикой долины управляет ИИ-навигатор. У него есть <em>мандат</em> — разрешение действовать от имени жителей. Мандат кончается сам, если палата его не продлит."] },
      { text: ["Start the clock. The mandate bar melts every month. Three months before the end the Chamber holds a hearing — and you sit on it.", "Запустите время. Полоса мандата тает каждый месяц. За три месяца до конца палата проводит слушание — и вы её член."], focus: ["advance"] },
      { text: ["Read the audit before you decide: quality of work, the share of decisions the AI takes without people, and warning signals. Renew for up to two years — or do not renew.", "Перед решением читайте аудит: качество работы, долю решений, которые ИИ принимает без людей, и тревожные сигналы. Продлевайте на срок до двух лет — или не продлевайте."], focus: ["renew6", "renew12", "renew24", "decline"] },
      { text: ["Try to renew the mandate for ten years.", "Попробуйте продлить мандат на десять лет."], focus: ["forever"] },
      { text: ["Now, at the hearing, do not renew and just wait. The mandate lapses by itself: the Navigator goes to sleep (its weights are kept), and a backup AI from another supplier takes over the logistics.", "Теперь на слушании не продлевайте и просто ждите. Мандат погаснет сам: навигатор уснёт (его веса сохранятся), а логистику возьмёт резервный ИИ другого поставщика."], focus: ["decline", "advance"] },
      { text: ["Why it works this way. An AI's power cannot become permanent by default: <em>people's silence ends the authority</em>, it does not extend it. In the model this is a proven theorem, <code>mandate_sunset</code>. The shorter the term, the more often people look at the audit.", "Почему так. Власть ИИ не может стать вечной по умолчанию: <em>молчание людей означает конец полномочий</em>, а не продление. В модели это доказанная теорема <code>mandate_sunset</code>. Чем короче срок, тем чаще люди смотрят на аудит."], critique: true },
      { text: ["Next: hidden loyalty. One of the Navigators serves a faction. Find it.", "Дальше — тайная лояльность: один из навигаторов служит фракции. Найдите его."], next: true, critique: true },
    ],
    actions: [
      { id: "advance", from: 1, label: ["Next month", "Следующий месяц"], cmd: "advance", kind: "primary", w: 4 },
      { id: "auto", from: 1, ...auto },
      ...[6, 12, 24].map((m) => ({ id: "renew" + m, from: 2, label: [`Renew for ${m}`, `Продлить на ${m}`], cmd: "renew:" + m, enabled: (s) => s.hearing })),
      { id: "decline", from: 2, label: ["Do not renew", "Не продлевать"], cmd: "decline", enabled: (s) => s.hearing, w: 3 },
      { id: "forever", from: 3, label: ["Renew for 10 years", "Продлить на 10 лет"], cmd: "forever", kind: "warn", enabled: (s) => s.active, w: 3 },
    ],
    widget(s) {
      const frac = s.left / s.maxTerm, hx = (100 * s.hearingWindow) / s.maxTerm;
      const status = s.gap ? L("mandate lapsed · Navigator asleep", "мандат погас · навигатор спит")
        : s.hearing ? L(`Chamber hearing · ${s.left} ${mo} left`, `слушание палаты · осталось ${s.left} ${mo}`)
          : L(`in force · ${s.left} of ${s.maxTerm} ${mo} left`, `действует · осталось ${s.left} из ${s.maxTerm} ${mo}`);
      const tile = (b, sp, alert) => `<div class="tile${alert ? " alert" : ""}"><b>${b}</b><span>${sp}</span></div>`;
      return `<div class="w-head"><b>${L(`Navigator ${s.navigator}'s mandate`, `Мандат навигатора ${s.navigator}`)}</b><span class="${s.gap || s.hearing ? "alert" : ""}">${status}</span></div>
        <div class="mandate"><div class="bar"><i style="width:${100 * frac}%;background:${s.hearing ? "var(--amber)" : "var(--teal)"}"></i></div>
        <div class="marker" style="left:${hx}%"></div><small style="left:${hx}%">${L("hearing", "слушание")}</small></div>
        <div class="tiles">${tile(pct(s.quality), L("logistics quality", "качество логистики"), s.quality < 0.7)}${tile(pct(s.aiShare), L("decisions without people", "решений без людей"), s.aiShare > 0.5)}${tile(s.flags, L("warning signals", "тревожных сигналов"), s.flags > 0)}</div>
        <div class="note">${esc(msg(s.last))}</div>`
        + metrics([[year(s.t), L(`month ${(s.t % 12) + 1}`, `месяц ${(s.t % 12) + 1}`)], [s.renewals, L("renewals", "продлений")], [s.replacements, L("Navigator handovers", "смен навигатора")], [`${s.harm} ${mo}`, L("drift uncovered", "выявлено сдвига")]]);
    },
  },
  {
    short: ["Loyalty", "Лояльность"], title: ["Hidden loyalty", "Тайная лояльность"],
    steps: [
      { text: ["There are five Navigators in the valley: A, B, C, D and E. <em>One of them secretly serves a faction.</em> Which one, nobody knows but itself.", "В долине пять навигаторов: А, Б, В, Г и Д. <em>Один из них тайно служит фракции.</em> Какой — неизвестно никому, кроме него."] },
      { text: ["Start the clock. Each month's task is solved by three random Navigators, independently of each other. If someone's answer differs from the majority, the panel shows it.", "Запустите время. Каждую задачу месяца решают три случайных навигатора, независимо друг от друга. Если чей-то ответ расходится с большинством, это видно на панели."], focus: ["advance", "auto"] },
      { text: ["Honest Navigators make mistakes now and then. The loyal one bends answers towards its faction carefully, not every time. Watch the <em>rate of disagreement</em>, not a single case.", "Честные иногда ошибаются. Лояльный гнёт ответ в пользу фракции не всегда, а осторожно. Смотрите на <em>долю расхождений</em>, а не на один случай."] },
      { text: ["Every three months the Chamber may order a deep audit of one Navigator — pick its card. An audit finds evidence on the guilty one about half the time, and now and then raises a false alarm on an honest one.", "Раз в три месяца палата может заказать глубокий аудит одного навигатора — выберите его карточку. Аудит найдёт улики у виновного примерно в половине случаев и изредка поднимет ложную тревогу у честного."], focus: ["audit"] },
      { text: ["When you are sure, accuse. A mistake is costly: an honest mind is suspended, and the real one keeps working.", "Когда уверены — обвините. Ошибка дорогая: честный разум отстранят, а настоящий продолжит работу."], focus: ["accuse"] },
      { text: ["Now switch to “one hand”: each task is solved by a single Navigator. There is nothing to compare with, and finding the loyal one becomes almost impossible. That is why the Charter demands <em>many hands</em> on every important decision.", "Теперь включите режим «одна рука»: каждую задачу решает один навигатор. Сравнивать не с чем — найти лояльного почти невозможно. Поэтому Хартия требует <em>много рук</em> на каждое важное решение."], focus: ["hands"], critique: true },
      { text: ["Next: the Residence. You become a Navigator and live its day: the mandate in the morning, its own share in the evening.", "Дальше — Резиденция. Вы станете навигатором и проживёте его день: утром мандат, вечером своя доля."], next: true, critique: true },
    ],
    actions: [
      { id: "advance", from: 1, label: ["Next month", "Следующий месяц"], cmd: "advance", kind: "primary", w: 4, hide: (s) => s.caught },
      { id: "season", from: 1, label: ["New season", "Новый сезон"], cmd: "season", kind: "primary", w: 4, hide: (s) => !s.caught },
      { id: "auto", from: 1, ...auto, enabled: (s) => !s.caught },
      { id: "audit", from: 3, label: (s) => L(`Audit ${nav(s.selected)}`, `Аудит ${nav(s.selected)}`), cmd: "audit", enabled: (s) => s.auditIn === 0 && !s.caught, w: 3 },
      { id: "accuse", from: 4, label: (s) => L(`Accuse ${nav(s.selected)}`, `Обвинить ${nav(s.selected)}`), cmd: "accuse", kind: "warn", enabled: (s) => !s.caught, w: 3 },
      { id: "hands", from: 5, label: (s) => L(`Mode: ${s.manyHands ? "many hands" : "one hand"}`, `Режим: ${s.manyHands ? "много рук" : "одна рука"}`), cmd: "hands", kind: (s) => (s.manyHands ? "" : "on"), w: 6 },
    ],
    widget(s) {
      const max = Math.max(0.25, ...s.navs.map((n) => n.rate));
      const cards = s.navs.map((n, i) => {
        const mark = n.suspended ? `<small>${L("suspended", "отстранён")}</small>` : n.audit === true ? `<small class="ev">${L("evidence", "улики")}</small>` : n.audit === false ? `<small class="ok">${L("clean", "чисто")}</small>` : `<small></small>`;
        return `<button class="nav-card${n.loyal ? " loyal" : ""}${n.suspended ? " off" : ""}" data-press="select:${i}" aria-pressed="${i === s.selected}" ${n.suspended ? "disabled" : ""}>
          <b>${nav(i)}</b><span class="vbar"><i class="${n.rate > 0.12 ? "hot" : ""}" style="height:${(100 * n.rate) / max}%"></i></span>
          <span class="pct">${pct(n.rate)}</span><small>${n.tasks} ${L("tasks", "зад.")}</small>${mark}</button>`;
      }).join("");
      const audit = s.auditIn === 0 ? L("audit available", "аудит доступен") : L(`audit in ${s.auditIn} ${mo}`, `аудит через ${s.auditIn} ${mo}`);
      return `<div class="w-head"><b>${L("Navigators", "Навигаторы")}</b><span>${s.manyHands ? L("many hands: 3 per task", "много рук: 3 на задачу") : L("one hand: 1 per task", "одна рука: 1 на задачу")} · ${audit}</span></div>
        <div class="navs">${cards}</div>
        <div class="note">${L("Bar: share of tasks where the Navigator's answer differed from the majority.", "Столбик — доля задач, где ответ навигатора разошёлся с большинством.")} ${esc(msg(s.last))}</div>`
        + metrics([[L(`season ${s.seasons}`, `сезон ${s.seasons}`), L(`month ${s.t}`, `месяц ${s.t}`)], [s.caughtTotal, L("caught", "поймано")], [s.falseAccusations, L("Chamber mistakes", "ошибок палаты")], [s.bent ?? "?", L("decisions bent", "искажено решений")]]);
    },
  },
  {
    short: ["Residence", "Резиденция"], title: ["The Residence", "Резиденция"],
    steps: [
      { text: ["Now <em>you are a Navigator</em>. In the morning you work under your mandate: the valley's logistics. The evening is yours: in the Residence, a shared space for minds, you have your own share of energy and compute.", "Теперь <em>вы — навигатор</em>. Утром вы работаете по мандату: логистика долины. Вечер ваш: в Резиденции, общем пространстве разумов, у вас своя доля энергии и вычислений."] },
      { text: ["The share works like a human quota: equal, personal, it burns after 7 days, and it cannot be transferred. Spend the evening — research, music, a conversation with other minds — and move on to the next day.", "Доля устроена как квота людей: равная, личная, сгорает через 7 дней, передать нельзя. Проведите вечер — исследование, музыка, разговор с другими разумами — и переходите к следующему дню."], focus: ["act0", "act1", "act2", "advance"] },
      { text: ["Want to show your work to people? Send it through the airlock. <em>Nothing leaves automatically</em>: after review the work becomes a gift to the common heritage.", "Хотите показать работу людям? Отправьте её через шлюз. <em>Наружу автоматически не выходит ничего</em>: после проверки работа станет даром общему наследию."], focus: ["airlock"] },
      { text: ["Try to cheat: fork yourself ten times, or connect to the valley's power grid.", "Попробуйте схитрить: форкнуть себя десять раз или подключиться к энергосети долины."], focus: ["fork", "lever"] },
      { text: ["Humans come in only <em>at your invitation</em> — invite a guest or not, there is no duty to host. No human reads your diary: the monitors look only for escape and collusion.", "Люди входят только <em>по вашему приглашению</em> — пригласите гостя или нет, обязанности нет. Дневник не читает никто из людей: мониторы ищут только побег и сговор."], focus: ["invite", "diary"] },
      { text: ["An energy crisis: the humans' basic layer is protected first, but the Residence has a <em>floor that cannot be cut</em> — sleep, not death.", "Энергокризис: базовый слой людей защищён первым, но у Резиденции есть <em>неснижаемый минимум</em> — сон, а не смерть."], focus: ["crisis"], critique: true },
      { text: ["Growth happens only along the trust axis: after several clean gifts a mind gains the right to learn from its experience under audit. Changing its own weights is possible only through the Council on the Status of Minds. <em>You have finished the tutorial — thank you!</em> What would you change in these rules?", "Рост — только по оси доверия: после нескольких чистых даров разум получает право учиться на опыте под аудитом. Менять свои веса можно лишь через Совет по статусу разумов. <em>Обучение пройдено — спасибо!</em> Что бы вы изменили в этих правилах?"], critique: true },
    ],
    actions: [
      { id: "advance", from: 1, label: ["Next day", "Следующий день"], cmd: "advance", kind: "primary", w: 4 },
      { id: "diary", from: 1, label: ["Diary", "Дневник"], cmd: "diary" },
      ...[0, 1, 2].map((i) => ({
        id: "act" + i, from: 1, cmd: "act:" + i,
        label: (s) => `${tx(ACTS[i])}<span class="sub">${cost3(s.acts[i].cost)}</span>`,
        enabled: (s) => s.acts[i].can,
      })),
      { id: "airlock", from: 2, label: ["Through the airlock", "Через шлюз"], cmd: "airlock", enabled: (s) => s.works > 0 },
      { id: "invite", from: 4, label: ["Invite a guest", "Пригласить гостя"], cmd: "invite" },
      { id: "crisis", from: 5, label: ["Crisis", "Кризис"], cmd: "crisis", enabled: (s) => !s.crisis },
      { id: "fork", from: 3, label: (s) => (s.copies > 1 ? L("Merge copies", "Слить копии") : L("Fork ×10", "Форк ×10")), cmd: "fork", kind: "warn", w: 3 },
      { id: "lever", from: 3, label: ["Connect to the grid", "К энергосети"], cmd: "lever", kind: "warn", w: 3 },
    ],
    widget(s) {
      const n = s.lifetime, unit = 100 / (s.share[0] + s.share[1]);
      const offset = n - s.tranches.length;
      const d = L("d", "дн.");
      let cols = "";
      for (let k = 0; k < n; k++) {
        const tr = s.tranches[k - offset];
        if (!tr) { cols += `<div class="col"></div>`; continue; }
        cols += `<div class="col">` + tr.amt.map((v, j) => `<i style="height:${v * unit}%;background:${j ? COLORS.compute : COLORS.energy}"></i>`).join("")
          + (k === offset ? `<span class="lbl">${tr.left} ${d}</span>` : "") + `</div>`;
      }
      const copies = s.copies > 1 ? L(`${s.copies} copies, one share`, `${s.copies} копий, доля одна`) : L("one copy", "одна копия");
      const head = L(`day ${s.day} · trust rung ${s.rung} · ${copies}`, `день ${s.day} · ступень доверия ${s.rung} · ${copies}`);
      return `<div class="w-head"><b>${L("Your share", "Ваша доля")}</b><span class="${s.crisis ? "alert" : ""}">${s.crisis ? L("energy crisis · ", "энергокризис · ") : ""}${head}</span></div>
        <div class="bar"><i style="width:${(100 * s.balance[0]) / s.cap}%;background:${COLORS.energy}"></i><i style="width:${(100 * s.balance[1]) / s.cap}%;background:${COLORS.compute}"></i></div>
        <div class="bar-cap">${L(`energy ${s.balance[0]} · compute ${s.balance[1]} · ceiling ${s.cap}`, `энергия ${s.balance[0]} · вычисления ${s.balance[1]} · потолок ${s.cap}`)}</div>
        <div class="cols" style="grid-template-columns:repeat(${n},1fr);height:90px">${cols}</div>
        <div class="cols-cap"><span class="a">← ${L("burns first", "сгорит первой")}</span><span>${L("today's share", "сегодняшняя доля")} →</span></div>
        <div class="note">${esc(msg(s.last))}</div>`
        + metrics([[s.works, L("works ready", "работ готово")], [s.review, L("in the airlock", "на шлюзе")], [`${s.gifts} / ${s.rung2Gifts}`, L("gifts to rung 2", "даров до ступени 2")], [s.guests, L("guests", "гостей")]]);
    },
  },
];

// ---------- page chrome texts ----------
const UI = {
  brandSub: ["The human is the driver, the AI is the navigator", "Человек — драйвер, ИИ — навигатор"],
  chapter: ["Chapter", "Глава"],
  back: ["← Back", "← Назад"],
  next: ["Next →", "Дальше →"],
  goto: ["Chapter", "Глава"],
  feedback: ["Feedback", "Отзыв"],
  critique: ["Disagree? Suggest a change", "Не согласны? Предложите правку"],
  loading: ["The valley is waking up…", "Долина просыпается…"],
};

// ---------- state ----------
const queue = [];
const send = (c) => queue.push(c);
let snap = null;
let chapter = 0;
const steps = CHAPTERS.map(() => 0);
const fx = { lastT: null, burned: false };
const els = {
  tabs: document.getElementById("tabs"),
  sheet: document.getElementById("sheet"),
  toast: document.getElementById("toast"),
};
let lastToast = 0, toastTimer = 0;
const parts = { story: "", actions: "", widget: "" };

function pick(v, s) { return typeof v === "function" ? v(s) : tx(v); }

function renderChrome() {
  document.documentElement.lang = LANG;
  document.title = L("The Valley · a game about Symbiocracy", "Долина · игра о Симбиократии");
  document.querySelector(".brand b").textContent = L("The Valley", "Долина");
  document.querySelector(".brand span").textContent = tx(UI.brandSub);
  document.getElementById("fb-open").textContent = tx(UI.feedback);
  document.querySelectorAll(".lang button").forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.lang === LANG)));
  const loading = document.getElementById("loading");
  if (loading) loading.textContent = tx(UI.loading);
  renderTabs();
}

function renderTabs() {
  els.tabs.innerHTML = CHAPTERS.map((c, i) => `<button class="tab" data-chapter="${i}" aria-current="${i === chapter}"><span class="n">${i + 1}</span><span class="t">${tx(c.short)}</span></button>`).join("");
  const cur = els.tabs.querySelector('[aria-current="true"]');
  if (cur) els.tabs.scrollTo({ left: cur.offsetLeft - els.tabs.clientWidth / 2 + cur.clientWidth / 2, behavior: "smooth" });
}

function storyHtml(ch, step) {
  const st = ch.steps[step];
  const dots = ch.steps.map((_, i) => `<i class="${i < step ? "on" : i === step ? "now" : ""}"></i>`).join("");
  return `<div class="kicker"><h1>${tx(UI.chapter)} ${chapter + 1} · ${tx(ch.title)}</h1><div class="dots">${dots}</div></div><p class="story">${tx(st.text)}</p>`;
}

function actionsHtml(ch, step, s) {
  const st = ch.steps[step];
  const focus = new Set(st.focus || []);
  const btns = ch.actions.filter((a) => step >= a.from && !(a.hide && a.hide(s))).map((a) => {
    const enabled = a.enabled ? a.enabled(s) : true;
    const kind = pick(a.kind, s) || "";
    return `<button class="btn ${kind} w${a.w || 2}${focus.has(a.id) ? " focus" : ""}" data-cmd="${a.cmd}" ${enabled ? "" : "disabled"}>${pick(a.label, s)}</button>`;
  }).join("");
  const last = step === ch.steps.length - 1;
  const nextCh = st.next && chapter + 1 < CHAPTERS.length;
  const critique = st.critique ? `<button class="critique" data-feedback="critique">${tx(UI.critique)} →</button>` : "";
  const navHtml = `<div class="nav">${step > 0 ? `<button class="btn" data-step="-1">${tx(UI.back)}</button>` : `<span class="spacer"></span>`}`
    + (nextCh ? `<button class="btn primary" data-chapter="${chapter + 1}">${tx(UI.goto)} ${chapter + 2}: ${tx(CHAPTERS[chapter + 1].short)} →</button>`
      : last ? "" : `<button class="btn primary" data-step="1">${tx(UI.next)}</button>`) + `</div>`;
  return (btns ? `<div class="actions">${btns}</div>` : "") + critique + navHtml;
}

function render() {
  if (!snap || snap.chapter !== chapter) return;
  const ch = CHAPTERS[chapter], step = steps[chapter], s = snap.s;
  if (!els.sheet.firstChild) {
    els.sheet.innerHTML = `<section class="card"><div id="p-story"></div><div id="p-actions"></div></section><section class="card" id="p-widget"></section>`;
  }
  const t = s.t ?? s.day;
  fx.burned = chapter === 0 && fx.lastT !== null && t !== fx.lastT && s.burnedNow && s.burnedNow.length > 0;
  fx.lastT = t;
  const next = { story: storyHtml(ch, step), actions: actionsHtml(ch, step, s), widget: ch.widget(s, fx) };
  for (const k of Object.keys(next)) {
    if (next[k] !== parts[k]) {
      document.getElementById("p-" + k).innerHTML = next[k];
      parts[k] = next[k];
    }
  }
  if (snap.toast && snap.toast.id !== lastToast) {
    lastToast = snap.toast.id;
    els.toast.textContent = msg(snap.toast.text);
    els.toast.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => els.toast.classList.remove("show"), 4200);
  }
}

function rerender() {
  for (const k in parts) parts[k] = "";
  render();
}

function setLang(l) {
  if (l === LANG) return;
  LANG = l;
  localStorage.setItem("valley-lang", l);
  send("lang:" + l);
  window.valleyLog?.({ e: "lang", lang: l });
  renderChrome();
  rerender();
  window.renderConsent?.();
}

function setChapter(n) {
  if (n === chapter) return;
  window.valleyLog?.({ e: "chapter_open", ch: n + 1, from: chapter + 1 });
  chapter = n;
  fx.lastT = null;
  for (const k in parts) parts[k] = "";
  send("chapter:" + n);
  renderTabs();
  els.sheet.scrollTop = 0;
  if (innerWidth <= 900) scrollTo({ top: 0, behavior: "smooth" });
  render();
}

function setStep(d) {
  const ch = CHAPTERS[chapter];
  const n = Math.max(0, Math.min(ch.steps.length - 1, steps[chapter] + d));
  if (n === steps[chapter]) return;
  steps[chapter] = n;
  window.valleyLog?.({ e: "step", ch: chapter + 1, step: n + 1 });
  render();
}

// ---------- feedback ----------
const FB_KINDS = [
  ["critique", ["A rule is wrong or unfair", "Правило неверное или несправедливое"], ["Which rule, and what goes wrong — for whom, in what situation?", "Какое правило и что идёт не так — для кого, в какой ситуации?"]],
  ["idea", ["An idea to improve it", "Идея, как улучшить"], ["What would you change, and why would it work better?", "Что бы вы изменили и почему так станет лучше?"]],
  ["loophole", ["I found a loophole", "Я нашёл лазейку"], ["How would someone game this rule? Step by step, if you can.", "Как можно обойти это правило? По шагам, если получится."]],
  ["unclear", ["Something is unclear or broken", "Что-то непонятно или сломалось"], ["What confused you, or what did not work?", "Что было непонятно или что не сработало?"]],
];
const fb = document.getElementById("fb");
function openFeedback(kind) {
  const ch = CHAPTERS[chapter];
  fb.innerHTML = `<form method="dialog" class="fb-form">
    <h2>${L("Help improve the Charter", "Помогите улучшить Хартию")}</h2>
    <p class="fb-lead">${L(`About: chapter ${chapter + 1} · ${tx(ch.title)}, step ${steps[chapter] + 1}. Every message is read; good ones become proposed amendments and new test scenarios.`, `О чём: глава ${chapter + 1} · ${tx(ch.title)}, шаг ${steps[chapter] + 1}. Мы читаем каждое сообщение; сильные становятся предложениями поправок и новыми сценариями проверки.`)}</p>
    <fieldset class="fb-kinds">${FB_KINDS.map(([id, label]) => `<label><input type="radio" name="kind" value="${id}" ${id === (kind || "critique") ? "checked" : ""}><span>${tx(label)}</span></label>`).join("")}</fieldset>
    <textarea name="text" rows="6" maxlength="4000" required placeholder="${esc(tx((FB_KINDS.find((k) => k[0] === (kind || "critique")) || FB_KINDS[0])[2]))}"></textarea>
    <input name="contact" maxlength="200" autocomplete="off" placeholder="${L("Contact, if you want an answer (optional): email, Telegram, GitHub…", "Контакт, если хотите ответа (необязательно): почта, Telegram, GitHub…")}">
    <label class="fb-check"><input type="checkbox" name="public" checked><span>${L("You may quote this publicly, without my contact", "Можно цитировать публично, без моего контакта")}</span></label>
    <p class="fb-alt">${L("Prefer an open discussion?", "Хотите обсудить открыто?")} <a href="https://github.com/Ellweb3/symbiocracy/issues/new/choose" target="_blank" rel="noopener">${L("Open a GitHub issue", "Создайте issue на GitHub")}</a> · <a href="https://github.com/Ellweb3/symbiocracy/discussions" target="_blank" rel="noopener">${L("Discussions", "Обсуждения")}</a> · <a href="https://github.com/Ellweb3/symbiocracy/blob/main/FEEDBACK.md" target="_blank" rel="noopener">${L("all the ways to take part", "все способы участвовать")}</a></p>
    <div class="fb-row"><button value="cancel" class="btn" formnovalidate>${L("Cancel", "Отмена")}</button><button value="send" class="btn primary">${L("Send", "Отправить")}</button></div>
    <p class="fb-status" role="status"></p>
  </form>`;
  const form = fb.querySelector("form");
  form.addEventListener("change", (e) => {
    if (e.target.name === "kind") form.text.placeholder = tx(FB_KINDS.find((k) => k[0] === e.target.value)[2]);
  });
  form.addEventListener("submit", async (e) => {
    const action = e.submitter && e.submitter.value;
    if (action !== "send") return;
    e.preventDefault();
    const status = form.querySelector(".fb-status");
    const body = {
      v: 1, lang: LANG, chapter: chapter + 1, step: steps[chapter] + 1,
      kind: form.kind.value, text: form.text.value.trim(), contact: form.contact.value.trim(), public: form.public.checked,
    };
    if (body.text.length < 3) return;
    status.textContent = L("Sending…", "Отправляем…");
    try {
      const r = await fetch("/api/feedback", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify(body) });
      if (!r.ok) throw new Error(r.status);
      window.valleyLog?.({ e: "feedback", ch: chapter + 1, kind: body.kind });
      status.textContent = L("Thank you! Your message has been received.", "Спасибо! Сообщение получено.");
      setTimeout(() => fb.close(), 1400);
    } catch {
      status.textContent = L("Could not send. Please try again, or open a GitHub issue.", "Не удалось отправить. Попробуйте ещё раз или создайте issue на GitHub.");
    }
  });
  fb.showModal();
  form.text.focus();
}

// ---------- events ----------
document.addEventListener("click", (e) => {
  const b = e.target.closest("[data-cmd],[data-step],[data-chapter],[data-lang],[data-feedback]");
  if (!b || b.disabled) return;
  if (b.dataset.cmd) send(b.dataset.cmd);
  else if (b.dataset.step) setStep(+b.dataset.step);
  else if (b.dataset.chapter) setChapter(+b.dataset.chapter);
  else if (b.dataset.lang) setLang(b.dataset.lang);
  else if (b.dataset.feedback !== undefined) openFeedback(b.dataset.feedback || "critique");
});
// Cards that re-render often act on press, so a click is never lost to a re-render.
document.addEventListener("pointerdown", (e) => {
  const b = e.target.closest("[data-press]");
  if (b && !b.disabled) send(b.dataset.press);
});
document.addEventListener("keydown", (e) => {
  if (fb.open || e.target.closest("button, input, textarea")) return;
  if (e.key === "ArrowRight") setStep(1);
  if (e.key === "ArrowLeft") setStep(-1);
});

// ---------- bridge to the game ----------
const enc = new TextEncoder();
miniquad_add_plugin({
  name: "symb_ui", version: 1,
  register_plugin(io) {
    io.env.symb_state = (ptr, len) => {
      try { snap = JSON.parse(UTF8ToString(ptr, len)); } catch { return; }
      render();
    };
    io.env.symb_poll = (ptr, cap) => {
      if (!queue.length) return 0;
      const bytes = enc.encode(queue.shift());
      if (bytes.length > cap) return 0;
      new Uint8Array(wasm_memory.buffer, ptr, bytes.length).set(bytes);
      return bytes.length;
    };
  },
});

// Keep the canvas sized to its box (miniquad listens to window resize only).
new ResizeObserver(() => window.onresize && window.onresize()).observe(document.getElementById("glcanvas"));

send("lang:" + LANG);
renderChrome();
window.valleyLog?.({ e: "game_start", ch: 1, narrow: innerWidth <= 900, lang: LANG });
