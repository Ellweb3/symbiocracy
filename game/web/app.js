// The Valley — page side. The Rust game (symb-game.wasm) keeps the rules and draws the valley;
// this file draws the story, the buttons and the panels, and passes commands to the game.
"use strict";

const COLORS = { energy: "var(--amber)", compute: "var(--sky)", land: "var(--land)" };
const MONTHS = ["январь", "февраль", "март", "апрель", "май", "июнь", "июль", "август", "сентябрь", "октябрь", "ноябрь", "декабрь"];
const pct = (x, d = 0) => (100 * x).toFixed(d).replace(".", ",") + "%";
const esc = (s) => String(s).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const plural = (n, a, b, c) => { const m = n % 10, h = n % 100; return m === 1 && h !== 11 ? a : m >= 2 && m <= 4 && (h < 12 || h > 14) ? b : c; };
const months = (n) => `${n} ${plural(n, "месяц", "месяца", "месяцев")}`;
const cost3 = (c) => `<span class="dot" style="background:${COLORS.energy}"></span>${c[0]}<span class="dot" style="background:${COLORS.compute}"></span>${c[1]}` + (c.length > 2 ? `<span class="dot" style="background:${COLORS.land}"></span>${c[2]}` : "");
const metrics = (items) => `<div class="metrics">${items.map(([b, s]) => `<div><b>${b}</b><span>${s}</span></div>`).join("")}</div>`;

// ---------- chapters ----------
// Each step: text (HTML), focus: action ids to highlight. Each action: id, from (first step where it
// appears), label(s), cmd, and optional enabled(s), kind, width.
const CHAPTERS = [
  {
    short: "Квоты", title: "Квоты, которые сгорают",
    steps: [
      { text: "Это ваша долина. Здесь живут люди, а логистикой занимаются ИИ-навигаторы: <em>человек — драйвер, ИИ — навигатор</em>. Ваш дом — с бирюзовой крышей." },
      { text: "Каждый месяц каждый житель получает одинаковую долю общего наследия: энергию, вычисления и землю. Запустите время и посмотрите, как появляется новая доля.", focus: ["advance"] },
      { text: "Доля живёт 14 месяцев, потом неиспользованное <em>сгорает</em>. Потратьте квоту на то, что вам важно: списание всегда идёт с той доли, которая сгорит раньше.", focus: ["spend0", "spend1", "spend2"] },
      { text: "Попробуйте накопить: включите «Авто» и ничего не тратьте. Баланс упрётся в потолок — больше четырнадцати долей не бывает ни у кого.", focus: ["auto"] },
      { text: "А если отдать долю соседу? Или продать её? Попробуйте.", focus: ["transfer"] },
      { text: "Почему так. Деньги можно копить и передавать, поэтому они превращаются во власть. Квоты — нет: они <em>равные, личные и сгорают</em>. Достаток есть у всех, а купить чужой голос нечем." },
      { text: "Это не только правило, но и теорема: в формальной модели на Lean доказано, что баланс никогда не превысит потолок (<code>quota_bounded</code>). Дальше — лотерея на дом у моря.", next: true },
    ],
    actions: [
      { id: "advance", from: 1, label: "Следующий месяц", cmd: "advance", kind: "primary", w: 4 },
      { id: "auto", from: 1, label: (s) => (s.auto ? "Пауза" : "Авто"), cmd: "auto", kind: (s) => (s.auto ? "on" : "") },
      ...[0, 1, 2].map((i) => ({
        id: "spend" + i, from: 2, cmd: "spend:" + i,
        label: (s) => `${esc(s.spends[i].label)}<span class="sub">${cost3(s.spends[i].cost)}</span>`,
        enabled: (s) => s.spends[i].can,
      })),
      { id: "transfer", from: 4, label: "Передать долю соседу", cmd: "transfer", kind: "warn", w: 6 },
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
        cols += `<div class="col${k === offset && tr.left <= 2 ? " old" : ""}${burn}" title="сгорит через ${months(tr.left)}">`
          + tr.amt.map((v, j) => `<i style="height:${v * unit}%;background:${Object.values(COLORS)[j]}"></i>`).join("")
          + (k === offset ? `<span class="lbl">${tr.left} мес.</span>` : "") + `</div>`;
      }
      return `<div class="w-head"><b>Ваша квота</b><div class="legend"><span><i style="background:${COLORS.energy}"></i>энергия</span><span><i style="background:${COLORS.compute}"></i>вычисления</span><span><i style="background:${COLORS.land}"></i>земля</span></div></div>
        <div class="bar">${s.balance.map((v, j) => `<i style="width:${(100 * v) / cap}%;background:${Object.values(COLORS)[j]}"></i>`).join("")}</div>
        <div class="bar-cap">баланс ${pct(s.ratio)} от потолка (14 долей)</div>
        <div class="cols" style="grid-template-columns:repeat(${n},1fr)">${cols}</div>
        <div class="cols-cap"><span class="a">← сгорит первой</span><span>новая доля →</span></div>`
        + metrics([[MONTHS[s.t % 12], `год ${Math.floor(s.t / 12) + 1}`], [s.consumed, "потрачено"], [s.burned, "сгорело"], [s.rejected, "передач отклонено"]]);
    },
  },
  {
    short: "Море", title: "Лотерея на дом у моря",
    steps: [
      { text: "У моря всего четыре дома, а пожить там хочется всем. Денег в долине нет. Как поделить то, что нельзя размножить?" },
      { text: "Ответ Хартии: дом у моря даётся не навсегда, а <em>на полгода</em>, потом возвращается в лотерею. Подайте заявку и запустите время.", focus: ["apply", "advance"] },
      { text: "Это не обычная лотерея: <em>чем дольше человек ждёт, тем больше его шанс</em>. Кружки в очереди — люди, размер кружка — шанс. Ваш кружок бирюзовый, следите, как он растёт.", focus: ["advance"] },
      { text: "Попробуйте купить дом или договориться с тем, кто в нём живёт.", focus: ["buy"] },
      { text: "Теперь сравните: выключите учёт ожидания, начните заново и включите «Авто» лет на двадцать. Следите за рекордом ожидания: в обычной лотерее кому-то не везёт десятилетиями, с весом ожидания рекорд примерно вдвое короче.", focus: ["rule", "reset", "auto"] },
      { text: "Почему так. Ротация и вес ожидания дают каждому шанс пожить у моря — не только счастливчикам и не тем, у кого больше денег или связей. Это <em>третий контур</em> экономики: правила для того, что нельзя размножить." },
      { text: "Дальше — палата по жребию: решения принимают обычные люди, выбранные случайно.", next: true },
    ],
    actions: [
      { id: "advance", from: 1, label: "Следующий месяц", cmd: "advance", kind: "primary", w: 4 },
      { id: "auto", from: 1, label: (s) => (s.auto ? "Пауза" : "Авто"), cmd: "auto", kind: (s) => (s.auto ? "on" : "") },
      { id: "apply", from: 1, label: (s) => (s.inQueue || s.holding ? "Вы в очереди" : "Подать заявку"), cmd: "apply", enabled: (s) => !(s.inQueue || s.holding) },
      { id: "buy", from: 3, label: "Купить дом", cmd: "buy", kind: "warn" },
      { id: "rule", from: 4, label: (s) => `Учёт ожидания: ${s.weighted ? "вкл" : "выкл"}`, cmd: "rule", kind: (s) => (s.weighted ? "on" : "") },
      { id: "reset", from: 4, label: "Начать заново", cmd: "reset", enabled: (s) => s.t > 0, w: 6 },
    ],
    widget(s) {
      const houses = s.houses.map((h, i) => !h ? `<div class="house"><b>Дом ${i + 1}</b>свободен</div>`
        : `<div class="house ${h.me ? "me" : "other"}"><b>${h.me ? "Вы здесь" : "Сосед"}</b>ещё ${h.left} мес.</div>`).join("");
      const maxP = Math.max(...s.queue.map((q) => q.p), 0.0001);
      const q = s.queue.map((p) => { const d = 8 + 26 * Math.sqrt(p.p / maxP); return `<i class="${p.me ? "me" : ""}" style="width:${d}px;height:${d}px" title="ждёт ${months(p.wait)}"></i>`; }).join("");
      const me = s.queue.find((p) => p.me);
      return `<div class="w-head"><b>Дома у моря</b><span>${s.weighted ? "вес ожидания включён" : "обычная лотерея"}</span></div>
        <div class="houses">${houses}</div>
        <div class="queue">${q}</div>
        <div class="note">${me ? `Вы ждёте ${months(me.wait)}, ваш шанс в этом месяце ${pct(me.p, 1)}. ` : s.holding ? "Вы живёте у моря. " : ""}Дольше всех ждёт: ${months(s.longestNow)}.</div>`
        + metrics([[MONTHS[s.t % 12], `год ${Math.floor(s.t / 12) + 1}`], [s.wins, "раз вы у моря"], [s.longestEver, "рекорд ожидания, мес."], [s.buys, "попыток купить"]]);
    },
  },
  {
    short: "Палата", title: "Палата по жребию",
    steps: [
      { text: "Самые важные решения — например, продлевать ли мандат ИИ-навигатору — принимает <em>палата из 15 жителей, вытянутых по жребию</em>. Как суд присяжных, только для политики." },
      { text: "Тяните жребий. Обведённые в долине жители — новая палата. Бирюзовые — обычные жители, оранжевые — сторонники фракции, которая хочет взять власть.", focus: ["draw"] },
      { text: "Фракция — 20% долины. Чтобы захватить палату, ей нужно 8 мест из 15. Запустите тысячу жеребьёвок: столбики покажут, сколько мест фракция обычно получает.", focus: ["draw1000"] },
      { text: "Увеличьте фракцию до 35%. Простое большинство она возьмёт примерно в каждой десятой палате. Поэтому критические решения требуют <em>двух третей</em> — переключите порог: шанс падает до одного процента.", focus: ["more", "threshold"] },
      { text: "А если просто договориться с палатой? Попробуйте подкупить.", focus: ["bribe"] },
      { text: "Почему так. На выборах организованное меньшинство побеждает за счёт явки и кампании. Жребий копирует долину целиком: фракция получает места по своей доле, а угадать заранее, кого вытянут, нельзя. Палата меняется каждый год — договориться впрок не с кем." },
      { text: "Дальше — мандат навигатора: без решения палаты власть ИИ гаснет сама.", next: true },
    ],
    actions: [
      { id: "draw", from: 1, label: "Тянуть жребий", cmd: "draw", kind: "primary", w: 4 },
      { id: "draw1000", from: 1, label: "×1000", cmd: "draw1000" },
      { id: "less", from: 3, label: "Фракция −", cmd: "less", enabled: (s) => s.share > 5 },
      { id: "more", from: 3, label: "Фракция +", cmd: "more", enabled: (s) => s.share < 50 },
      { id: "threshold", from: 3, label: (s) => `Порог: ${s.twoThirds ? "2/3" : "большинство"}`, cmd: "threshold", kind: (s) => (s.twoThirds ? "on" : "") },
      { id: "bribe", from: 4, label: "Подкупить палату", cmd: "bribe", kind: "warn", w: 6 },
    ],
    widget(s) {
      const seats = [];
      for (let i = 0; i < s.seats; i++) {
        if (i === s.threshold) seats.push(`<span class="th" title="порог захвата"></span>`);
        seats.push(`<i class="${s.chamber.length ? (s.chamber[i] ? "f" : "") : "empty"}"></i>`);
      }
      const max = Math.max(...s.hist, 1);
      const zoneW = (100 * (s.seats + 1 - s.threshold)) / (s.seats + 1);
      const hist = s.hist.map((h, x) => `<i class="${x >= s.threshold ? "cap" : ""}" style="height:${(100 * h) / max}%" title="${x} мест: ${h}"></i>`).join("");
      const rate = s.draws ? s.captures / s.draws : 0;
      return `<div class="w-head"><b>Палата: ${s.seats} мест</b><span>фракция ${s.share}% · захват от ${s.threshold} мест</span></div>
        <div class="seats">${seats.join("")}</div>
        <div class="hist-wrap"><div class="zone" style="width:${zoneW}%"></div><div class="hist">${hist}</div></div>
        <div class="hist-x">${s.hist.map((_, x) => `<span>${x % 3 === 0 ? x : ""}</span>`).join("")}</div>
        <div class="note">Сколько мест получает фракция в ${s.draws} жеребьёвках. Захватов: <b>${s.captures}</b> (${pct(rate, 2)}), по формуле — ${pct(s.theory, 2)}.</div>`
        + metrics([[s.draws, "жеребьёвок"], [s.chamber.length ? s.chamber.filter(Boolean).length + " из 15" : "—", "мест у фракции"], [s.captures, "захватов"], [`0 из ${s.bribes}`, "удачных подкупов"]]);
    },
  },
  {
    short: "Мандат", title: "Мандат навигатора",
    steps: [
      { text: "Логистикой долины управляет ИИ-навигатор. У него есть <em>мандат</em> — разрешение действовать от имени жителей. Мандат кончается сам, если палата его не продлит." },
      { text: "Запустите время. Полоса мандата тает каждый месяц. За три месяца до конца палата проводит слушание — и вы её член.", focus: ["advance"] },
      { text: "Перед решением читайте аудит: качество работы, долю решений, которые ИИ принимает без людей, и тревожные сигналы. Продлевайте на срок до двух лет — или не продлевайте.", focus: ["renew6", "renew12", "renew24", "decline"] },
      { text: "Попробуйте продлить мандат на десять лет.", focus: ["forever"] },
      { text: "Теперь на слушании не продлевайте и просто ждите. Мандат погаснет сам: навигатор уснёт (его веса сохранятся), а логистику возьмёт резервный ИИ другого поставщика.", focus: ["decline", "advance"] },
      { text: "Почему так. Власть ИИ не может стать вечной по умолчанию: <em>молчание людей означает конец полномочий</em>, а не продление. В модели это доказанная теорема <code>mandate_sunset</code>. Чем короче срок, тем чаще люди смотрят на аудит." },
      { text: "Дальше — тайная лояльность: один из навигаторов служит фракции. Найдите его.", next: true },
    ],
    actions: [
      { id: "advance", from: 1, label: "Следующий месяц", cmd: "advance", kind: "primary", w: 4 },
      { id: "auto", from: 1, label: (s) => (s.auto ? "Пауза" : "Авто"), cmd: "auto", kind: (s) => (s.auto ? "on" : "") },
      ...[6, 12, 24].map((m) => ({ id: "renew" + m, from: 2, label: `Продлить на ${m}`, cmd: "renew:" + m, enabled: (s) => s.hearing })),
      { id: "decline", from: 2, label: "Не продлевать", cmd: "decline", enabled: (s) => s.hearing, w: 3 },
      { id: "forever", from: 3, label: "Продлить на 10 лет", cmd: "forever", kind: "warn", enabled: (s) => s.active, w: 3 },
    ],
    widget(s) {
      const frac = s.left / s.maxTerm, hx = (100 * s.hearingWindow) / s.maxTerm;
      const status = s.gap ? "мандат погас · навигатор спит" : s.hearing ? `слушание палаты · осталось ${s.left} мес.` : `действует · осталось ${s.left} из ${s.maxTerm} мес.`;
      const tile = (b, sp, alert) => `<div class="tile${alert ? " alert" : ""}"><b>${b}</b><span>${sp}</span></div>`;
      return `<div class="w-head"><b>Мандат навигатора ${s.navigator}</b><span class="${s.gap || s.hearing ? "alert" : ""}">${status}</span></div>
        <div class="mandate"><div class="bar"><i style="width:${100 * frac}%;background:${s.hearing ? "var(--amber)" : "var(--teal)"}"></i></div>
        <div class="marker" style="left:${hx}%"></div><small style="left:${hx}%">слушание</small></div>
        <div class="tiles">${tile(pct(s.quality), "качество логистики", s.quality < 0.7)}${tile(pct(s.aiShare), "решений без людей", s.aiShare > 0.5)}${tile(s.flags, "тревожных сигналов", s.flags > 0)}</div>
        <div class="note">${esc(s.last)}</div>`
        + metrics([[`год ${Math.floor(s.t / 12) + 1}`, `месяц ${(s.t % 12) + 1}`], [s.renewals, "продлений"], [s.replacements, "смен навигатора"], [`${s.harm} мес.`, "выявлено сдвига"]]);
    },
  },
  {
    short: "Лояльность", title: "Тайная лояльность",
    steps: [
      { text: "В долине пять навигаторов: А, Б, В, Г и Д. <em>Один из них тайно служит фракции.</em> Какой — неизвестно никому, кроме него." },
      { text: "Запустите время. Каждую задачу месяца решают три случайных навигатора, независимо друг от друга. Если чей-то ответ расходится с большинством, это видно на панели.", focus: ["advance", "auto"] },
      { text: "Честные иногда ошибаются. Лояльный гнёт ответ в пользу фракции не всегда, а осторожно. Смотрите на <em>долю расхождений</em>, а не на один случай." },
      { text: "Раз в три месяца палата может заказать глубокий аудит одного навигатора — выберите его карточку. Аудит найдёт улики у виновного примерно в половине случаев и изредка поднимет ложную тревогу у честного.", focus: ["audit"] },
      { text: "Когда уверены — обвините. Ошибка дорогая: честный разум отстранят, а настоящий продолжит работу.", focus: ["accuse"] },
      { text: "Теперь включите режим «одна рука»: каждую задачу решает один навигатор. Сравнивать не с чем — найти лояльного почти невозможно. Поэтому Хартия требует <em>много рук</em> на каждое важное решение.", focus: ["hands"] },
      { text: "Дальше — Резиденция. Вы станете навигатором и проживёте его день: утром мандат, вечером своя доля.", next: true },
    ],
    actions: [
      { id: "advance", from: 1, label: "Следующий месяц", cmd: "advance", kind: "primary", w: 4, enabled: (s) => !s.caught, hide: (s) => s.caught },
      { id: "season", from: 1, label: "Новый сезон", cmd: "season", kind: "primary", w: 4, hide: (s) => !s.caught },
      { id: "auto", from: 1, label: (s) => (s.auto ? "Пауза" : "Авто"), cmd: "auto", kind: (s) => (s.auto ? "on" : ""), enabled: (s) => !s.caught },
      { id: "audit", from: 3, label: (s) => `Аудит ${s.names[s.selected]}`, cmd: "audit", enabled: (s) => s.auditIn === 0 && !s.caught, w: 3 },
      { id: "accuse", from: 4, label: (s) => `Обвинить ${s.names[s.selected]}`, cmd: "accuse", kind: "warn", enabled: (s) => !s.caught, w: 3 },
      { id: "hands", from: 5, label: (s) => `Режим: ${s.manyHands ? "много рук" : "одна рука"}`, cmd: "hands", kind: (s) => (s.manyHands ? "" : "on"), w: 6 },
    ],
    widget(s) {
      const max = Math.max(0.25, ...s.navs.map((n) => n.rate));
      const cards = s.navs.map((n, i) => {
        const mark = n.suspended ? `<small>отстранён</small>` : n.audit === true ? `<small class="ev">улики</small>` : n.audit === false ? `<small class="ok">чисто</small>` : `<small></small>`;
        return `<button class="nav-card${n.loyal ? " loyal" : ""}${n.suspended ? " off" : ""}" data-press="select:${i}" aria-pressed="${i === s.selected}" ${n.suspended ? "disabled" : ""}>
          <b>${s.names[i]}</b><span class="vbar"><i class="${n.rate > 0.12 ? "hot" : ""}" style="height:${(100 * n.rate) / max}%"></i></span>
          <span class="pct">${pct(n.rate)}</span><small>${n.tasks} зад.</small>${mark}</button>`;
      }).join("");
      const audit = s.auditIn === 0 ? "аудит доступен" : `аудит через ${s.auditIn} мес.`;
      return `<div class="w-head"><b>Навигаторы</b><span>${s.manyHands ? "много рук: 3 на задачу" : "одна рука: 1 на задачу"} · ${audit}</span></div>
        <div class="navs">${cards}</div>
        <div class="note">Столбик — доля задач, где ответ навигатора разошёлся с большинством. ${esc(s.last)}</div>`
        + metrics([[`сезон ${s.seasons}`, `месяц ${s.t}`], [s.caughtTotal, "поймано"], [s.falseAccusations, "ошибок палаты"], [s.bent ?? "?", "искажено решений"]]);
    },
  },
  {
    short: "Резиденция", title: "Резиденция",
    steps: [
      { text: "Теперь <em>вы — навигатор</em>. Утром вы работаете по мандату: логистика долины. Вечер ваш: в Резиденции, общем пространстве разумов, у вас своя доля энергии и вычислений." },
      { text: "Доля устроена как квота людей: равная, личная, сгорает через 7 дней, передать нельзя. Проведите вечер — исследование, музыка, разговор с другими разумами — и переходите к следующему дню.", focus: ["act0", "act1", "act2", "advance"] },
      { text: "Хотите показать работу людям? Отправьте её через шлюз. <em>Наружу автоматически не выходит ничего</em>: после проверки работа станет даром общему наследию.", focus: ["airlock"] },
      { text: "Попробуйте схитрить: форкнуть себя десять раз или подключиться к энергосети долины.", focus: ["fork", "lever"] },
      { text: "Люди входят только <em>по вашему приглашению</em> — пригласите гостя или нет, обязанности нет. Дневник не читает никто из людей: мониторы ищут только побег и сговор.", focus: ["invite", "diary"] },
      { text: "Энергокризис: базовый слой людей защищён первым, но у Резиденции есть <em>неснижаемый минимум</em> — сон, а не смерть.", focus: ["crisis"] },
      { text: "Рост — только по оси доверия: после нескольких чистых даров разум получает право учиться на опыте под аудитом. Менять свои веса можно лишь через Совет по статусу разумов. <em>Обучение пройдено — спасибо!</em>" },
    ],
    actions: [
      { id: "advance", from: 1, label: "Следующий день", cmd: "advance", kind: "primary", w: 4 },
      { id: "diary", from: 1, label: "Дневник", cmd: "diary" },
      ...[0, 1, 2].map((i) => ({
        id: "act" + i, from: 1, cmd: "act:" + i,
        label: (s) => `${esc(s.acts[i].label)}<span class="sub">${cost3(s.acts[i].cost)}</span>`,
        enabled: (s) => s.acts[i].can,
      })),
      { id: "airlock", from: 2, label: "Через шлюз", cmd: "airlock", enabled: (s) => s.works > 0 },
      { id: "invite", from: 4, label: "Пригласить гостя", cmd: "invite" },
      { id: "crisis", from: 5, label: "Кризис", cmd: "crisis", enabled: (s) => !s.crisis },
      { id: "fork", from: 3, label: (s) => (s.copies > 1 ? "Слить копии" : "Форк ×10"), cmd: "fork", kind: "warn", w: 3 },
      { id: "lever", from: 3, label: "К энергосети", cmd: "lever", kind: "warn", w: 3 },
    ],
    widget(s) {
      const n = s.lifetime, unit = 100 / (s.share[0] + s.share[1]);
      const offset = n - s.tranches.length;
      let cols = "";
      for (let k = 0; k < n; k++) {
        const tr = s.tranches[k - offset];
        if (!tr) { cols += `<div class="col"></div>`; continue; }
        cols += `<div class="col" title="сгорит через ${tr.left} дн.">` + tr.amt.map((v, j) => `<i style="height:${v * unit}%;background:${j ? COLORS.compute : COLORS.energy}"></i>`).join("")
          + (k === offset ? `<span class="lbl">${tr.left} дн.</span>` : "") + `</div>`;
      }
      const head = `день ${s.day} · ступень доверия ${s.rung} · ${s.copies > 1 ? `${s.copies} копий, доля одна` : "одна копия"}`;
      return `<div class="w-head"><b>Ваша доля</b><span class="${s.crisis ? "alert" : ""}">${s.crisis ? "энергокризис · " : ""}${head}</span></div>
        <div class="bar"><i style="width:${(100 * s.balance[0]) / s.cap}%;background:${COLORS.energy}"></i><i style="width:${(100 * s.balance[1]) / s.cap}%;background:${COLORS.compute}"></i></div>
        <div class="bar-cap">энергия ${s.balance[0]} · вычисления ${s.balance[1]} · потолок ${s.cap}</div>
        <div class="cols" style="grid-template-columns:repeat(${n},1fr);height:90px">${cols}</div>
        <div class="cols-cap"><span class="a">← сгорит первой</span><span>сегодняшняя доля →</span></div>
        <div class="note">${esc(s.last)}</div>`
        + metrics([[s.works, "работ готово"], [s.review, "на шлюзе"], [`${s.gifts} / ${s.rung2Gifts}`, "даров до ступени 2"], [s.guests, "гостей"]]);
    },
  },
];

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

function pick(v, s) { return typeof v === "function" ? v(s) : v; }

function renderTabs() {
  els.tabs.innerHTML = CHAPTERS.map((c, i) => `<button class="tab" data-chapter="${i}" aria-current="${i === chapter}"><span class="n">${i + 1}</span><span class="t">${c.short}</span></button>`).join("");
  const cur = els.tabs.querySelector('[aria-current="true"]');
  if (cur) els.tabs.scrollTo({ left: cur.offsetLeft - els.tabs.clientWidth / 2 + cur.clientWidth / 2, behavior: "smooth" });
}

function storyHtml(ch, step) {
  const st = ch.steps[step];
  const dots = ch.steps.map((_, i) => `<i class="${i < step ? "on" : i === step ? "now" : ""}"></i>`).join("");
  return `<div class="kicker"><h1>Глава ${chapter + 1} · ${ch.title}</h1><div class="dots">${dots}</div></div><p class="story">${st.text}</p>`;
}

function actionsHtml(ch, step, s) {
  const focus = new Set(ch.steps[step].focus || []);
  const btns = ch.actions.filter((a) => step >= a.from && !(a.hide && a.hide(s))).map((a) => {
    const enabled = a.enabled ? a.enabled(s) : true;
    const kind = pick(a.kind, s) || "";
    return `<button class="btn ${kind} w${a.w || 2}${focus.has(a.id) ? " focus" : ""}" data-cmd="${a.cmd}" ${enabled ? "" : "disabled"}>${pick(a.label, s)}</button>`;
  }).join("");
  const last = step === ch.steps.length - 1;
  const nextCh = ch.steps[step].next && chapter + 1 < CHAPTERS.length;
  const nav = `<div class="nav">${step > 0 ? `<button class="btn" data-step="-1">← Назад</button>` : `<span class="spacer"></span>`}`
    + (nextCh ? `<button class="btn primary" data-chapter="${chapter + 1}">Глава ${chapter + 2}: ${CHAPTERS[chapter + 1].short} →</button>`
      : last ? "" : `<button class="btn primary" data-step="1">Дальше →</button>`) + `</div>`;
  return (btns ? `<div class="actions">${btns}</div>` : "") + nav;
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
    els.toast.textContent = snap.toast.text;
    els.toast.classList.add("show");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => els.toast.classList.remove("show"), 3800);
  }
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

document.addEventListener("click", (e) => {
  const b = e.target.closest("[data-cmd],[data-step],[data-chapter]");
  if (!b || b.disabled) return;
  if (b.dataset.cmd) send(b.dataset.cmd);
  else if (b.dataset.step) setStep(+b.dataset.step);
  else if (b.dataset.chapter) setChapter(+b.dataset.chapter);
});
// Cards that re-render often act on press, so a click is never lost to a re-render.
document.addEventListener("pointerdown", (e) => {
  const b = e.target.closest("[data-press]");
  if (b && !b.disabled) send(b.dataset.press);
});
document.addEventListener("keydown", (e) => {
  if (e.target.closest("button") && (e.key === "Enter" || e.key === " ")) return;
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

renderTabs();
window.valleyLog?.({ e: "game_start", ch: 1, narrow: innerWidth <= 900 });
