# Gameplay data — what The Valley records and why

The Valley (`game/`, https://simbiokratiya.netlify.app/valley/) can record players' moves so that
human behaviour, not guesses, calibrates the model. Recording is **opt-in**: the game asks once,
and nothing is sent until the player answers "yes". The answer is stored in the browser
(`localStorage["valley-consent"]`).

## What is recorded

One random id per visit (`sid`, not linked to anything else), the time since the page opened
(`t`, ms), and game events:

| Event | Chapter | Fields |
|---|---|---|
| `session_start` | — | window size, device pixel ratio, 2-letter browser language |
| `game_start`, `chapter_open`, `step` | all | chapter, step of the story |
| `advance` | 1 | month, balance as a share of the cap, auto on/off |
| `spend` | 1 | what was chosen, success, month, balance |
| `transfer_attempt` | 1 | month, balance |
| `auto` | 1 | on/off |
| `advance` | 2 | month, rule, in queue, holding a house, longest wait |
| `apply`, `buy_attempt`, `win`, `rule`, `reset` | 2 | month, wait, rule, record wait |
| `draw`, `draw_1000` | 3 | faction share, threshold, seats / captures |
| `share`, `threshold`, `bribe_attempt` | 3 | faction share, threshold, number of draws |
| `advance` | 4 | month, mandate active, months left, warning signals, share of decisions without people |
| `renew`, `decline`, `long_term_attempt` | 4 | term, accepted, warning signals, whether the Navigator had drifted |
| `lapse` | 4 | Navigator, drifted, months of drift revealed |
| `advance`, `audit`, `accuse`, `hands` | 5 | month, many/one hand, divergence rate of the target and its rank, audit result, right or wrong |
| `advance`, `act`, `airlock`, `diary`, `invite`, `crisis`, `fork`, `lever_attempt` | 6 | day, activity, copies, balance, gifts, trust rung |

## What is not recorded

No name, account, e-mail, IP address, user agent, cookies, free text or location. The server
function stores only the JSON body it receives. (Netlify, as the host, keeps its own standard
request logs; they are not part of this dataset.) The visit id changes on every page load, so
sessions of the same person are not linked.

## Where it goes

`POST /api/log` (Netlify Function, `netlify/functions/log.mjs`) appends each batch to the
`valley-logs` Netlify Blobs store under `YYYY-MM-DD/<sid>/…jsonl`. Maintainers export it with
`GET /api/export` (token-protected); `DELETE /api/export?sid=…` removes a session.

```bash
VALLEY_EXPORT_TOKEN=… python3 scripts/valley_stats.py --save data/valley-$(date +%F).jsonl
```

Aggregated, anonymous summaries may be published in this repository. Raw logs are not committed.

## How the data improves the model

| Observation | Feeds |
|---|---|
| How people spend expiring quotas, how often they hoard | Agent consumption rules in `symb-core::agents`; `assumptions/registry.toml` |
| How many try to transfer, buy or bribe | New failure scenarios in `scenarios/`; priorities for the failure table |
| When people join the seaside queue, how they react to the rule switch | Lottery parameters (`slot_term`, `wait_scale`) |
| Which faction shares people test, whether they choose two thirds | Chamber thresholds; chapter design |
| Which terms people grant, whether warning signals change their vote | Mandate `max_term`, audit design; rubber-stamping as a failure mode |
| How much evidence people need before accusing; how often they accuse the innocent | Accusation threshold and audit rates for the hidden-loyalty mechanic (G3) |
| How players spend an AI's own share, whether they fork or reach for levers | Residence rules and scenarios `residence-fork`, `residence-base` |
| Where people stop reading | Clarity of the Charter's explanations |

Later (M3) the same situations will be posed to decision models (Gemini Decision 2, Jev) and to
rule agents, and the gap between their choices and human choices becomes a calibration target.

## Feedback messages

Separately from gameplay events, the site and the game have a feedback form (critique, ideas, loopholes;
see [FEEDBACK.md](../FEEDBACK.md)). It is sent only when a person presses *Send*. `POST /api/feedback`
stores the text, its kind, the chapter or site section, the language, the date, the "may quote" flag and —
only if typed in — a contact, in the Netlify Blobs store `valley-feedback`. No IP address or user agent is
stored. Maintainers read it with `scripts/feedback_digest.py` (contacts are hidden unless `--contacts`).

