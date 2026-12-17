# How to criticize Symbiocracy and propose improvements

*Русская версия: [FEEDBACK.ru.md](FEEDBACK.ru.md)*

The Charter is a draft. It improves only when it meets objections, so criticism is the most useful
thing you can give it. You do not need to know Rust, Lean or economics: a clear story about one
person in one situation is often worth more than a long essay.

## Eight ways to take part

| # | What you can do | Where | What makes it useful |
|---|---|---|---|
| 1 | **Criticize a section** — a rule is wrong, unfair or will not work | The *Disagree?* button under every section of the [site](https://simbiokratiya.netlify.app), or a [Critique issue](https://github.com/Ellweb3/symbiocracy/issues/new?template=critique.yml) | Name the rule, then say for whom and in what situation it fails |
| 2 | **Find a loophole** — a way to buy influence, hoard, or capture the Chamber or a Navigator | *I found a loophole* in any feedback form, or a [Loophole issue](https://github.com/Ellweb3/symbiocracy/issues/new?template=loophole.yml) | Step by step: who does what, with which resources, and what they end up with |
| 3 | **Propose an idea or amendment** — new wording, a new mechanism, a new game chapter | *An idea to improve it* in any form, or an [Idea issue](https://github.com/Ellweb3/symbiocracy/issues/new?template=idea.yml) | The problem it solves, and how it could be abused |
| 4 | **Play and test** | [The Valley](https://simbiokratiya.netlify.app/valley/) — the *Feedback* button and the *Disagree?* buttons inside chapters | Say what surprised you, and what you tried that the rules did not allow |
| 5 | **Share your moves** (anonymous, opt-in) | Answer *Yes* when the game asks | Your choices calibrate the model; see [what is recorded](docs/telemetry.md) |
| 6 | **Challenge the evidence** — a study contradicts a claim, or we misread a source | Any form, or a [Challenge a parameter](https://github.com/Ellweb3/symbiocracy/issues/new?template=challenge-parameter.yml) issue | A link and the sentence it contradicts |
| 7 | **Break the model formally** — a scenario where a metric crosses its threshold | A [Failure scenario](https://github.com/Ellweb3/symbiocracy/issues/new?template=failure-scenario.yml) issue, ideally with a TOML file for `scenarios/` | Parameters, shocks and the metric that breaks |
| 8 | **Argue in the open** — broad objections, questions, half-formed ideas | [Discussions](https://github.com/Ellweb3/symbiocracy/discussions) | Anything goes; good threads become issues |

Bigger changes to the Charter itself go through an RFC — see [CONTRIBUTING.md](CONTRIBUTING.md).

## Questions that help you criticize

If you are not sure where to start, pick one of these and answer it honestly:

- **Who loses?** Think of a specific person — elderly, disabled, a newcomer, someone who disagrees
  with the majority. Where do the rules leave them worse off than today?
- **How would I cheat?** If you wanted more than your share, or more power than your neighbours,
  what would you try first? Quotas cannot be transferred — but can favours be?
- **What if the AI is wrong — or lying?** Which decision would a Navigator with a hidden loyalty
  bend first, and would anyone notice?
- **What if people stop caring?** Sortition and mandate hearings need people to show up and read
  audits. What happens after ten calm years?
- **What does the transition break?** Which institutions, jobs or communities collapse before the
  new ones are ready?
- **What about AI minds?** Is the Residence too much, too little, or the wrong idea entirely?
- **What is missing?** Which part of real life — family, religion, art, conflict, crime, borders —
  does the design not mention at all?

## What a strong piece of feedback looks like

> **Rule:** houses by the sea are allocated by a waiting-weighted lottery for six months.
> **Who loses:** families with school-age children — six months by the sea means changing school twice a year.
> **What I suggest:** let households choose a 12-month term with a proportionally longer wait.
> **How it could be abused:** a household could claim to be a family; it would need the same check as housing.

Short is fine. One concrete case beats ten general objections.

## What happens to your feedback

1. **Every message is read.** Messages from the site and the game land in a private inbox;
   issues and discussions are public.
2. **Grouped by section and kind** — critique, idea, loophole, unclear — every week
   (`scripts/feedback_digest.py`).
3. **Strong points become work:** a scenario in `scenarios/`, a new situation in The Valley,
   a change to `assumptions/registry.toml`, or an RFC that amends the Charter.
4. **You get credit** if you want it — by GitHub name or the name you give. Messages sent from the
   forms are quoted publicly only if you left *You may quote this publicly* checked, and never with
   your contact.
5. **Rejections get reasons.** If an idea is not taken, the reason is written down in the issue or
   in the RFC.

## Privacy

The feedback form stores the text, the kind, the chapter or section, the language, the date and —
only if you type it — a contact. No IP address, no user agent, no account. To have a message
deleted, open an issue that quotes a few words of it (not your contact).
