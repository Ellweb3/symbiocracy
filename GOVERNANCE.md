# Governance

A project about preventing concentration of power should not concentrate power itself.
This document is deliberately written to make the founder replaceable.

## Phase 1 — bootstrap (now)

- The repository owner is the sole maintainer.
- All decisions about the Charter go through RFCs (see `CONTRIBUTING.md`) and are recorded with
  written reasons, including rejections.

## Phase 2 — maintainer council

Trigger: at least 5 people with 3+ merged non-trivial contributions each.

- A council of 3–7 maintainers replaces the single maintainer.
- Charter-level RFCs need a 2/3 majority of the council.
- Maintainer terms last 12 months and **expire automatically** unless renewed (the sunset principle).

## Phase 3 — sortition

Trigger: at least 20 active contributors in the last 12 months.

- Part of the council (at least one third) is **drawn by lot**, with a published random seed,
  from active contributors who opt in. Drawn members serve one term and cannot be re-drawn
  immediately.
- Any contributor may call for a review of a council decision; a randomly drawn panel of
  contributors decides whether to reopen it.

## Always

- No person, company or AI system may hold a veto over the project.
- Forking is a feature: the license guarantees the right to exit.
- AI-generated contributions are welcome and must be labelled as such in the PR description;
  a human contributor remains accountable for them.
