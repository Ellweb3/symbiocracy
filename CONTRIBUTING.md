# Contributing to Symbiocracy

Thank you for wanting to improve — or break — this model. Both are equally welcome.

No code needed? See [FEEDBACK.md](FEEDBACK.md) — eight ways to criticize the Charter and propose ideas,
from a one-line comment on the site to a formal failure scenario.

## Ground rules

1. **Critique comes with a scenario.** "This will never work" is not actionable. "Under parameters
   X and shock Y, metric Z crosses its threshold, because …" is. If you can, add the scenario as a
   TOML file in `scenarios/` that fails.
2. **Steelman first.** When you criticise a mechanism, state the strongest version of the argument
   for it in one or two sentences, then show where it fails.
3. **Sources for numbers.** Every parameter lives in `assumptions/registry.toml` with a source and a
   confidence level. To change a number, change the registry entry and cite a better source.
4. **The core model doc comes first.** Any change to the state machine starts as an edit to
   `docs/core-model.md`, then Lean, then Rust. A PR that changes Rust semantics without the doc
   will be asked to update the doc.
5. **No sorry.** Lean proofs must build with no `sorry`, `admit` or new axioms.

## Types of contribution

| You want to… | Do this |
|---|---|
| Criticize a rule, report a loophole, suggest an idea | Use the **Critique**, **Loophole** or **Idea** issue templates, or the feedback buttons on the site and in the game |
| Show the model fails | Open a **Failure scenario** issue, ideally with a failing TOML scenario |
| Dispute a number | Open a **Challenge a parameter** issue or PR to `assumptions/registry.toml` |
| Propose a new mechanism or change the Charter | Write an RFC (copy `rfcs/0000-template.md`) |
| Prove something | PR to `spec/` with the theorem and a plain-English statement in `spec/README.md` |
| Improve the simulator | PR to `sim/`; keep `cargo fmt`, `clippy -D warnings` and tests green |
| Translate | PRs to `charter/<lang>/` are very welcome; `charter/en/` is the reference translation of `charter/ru/` |

## Development

```bash
cd spec && lake build                 # Lean 4 toolchain via elan
cd sim  && cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
cargo run -p symb-cli -- check ../scenarios/
```

CI runs all of the above on every pull request.

## RFC process (how the Charter changes)

The project follows its own rules:

1. **Proposal.** Copy `rfcs/0000-template.md`, open a PR. Discussion stays open at least 14 days.
2. **Evidence.** The RFC must say which theorems and scenarios it affects. If it breaks a theorem,
   it must either replace it with a justified new one or explain why the property should go.
3. **Decision.** Maintainers merge when there is rough consensus and the evidence holds. Rejections
   must give reasons in writing.
4. **Sunset.** Accepted RFCs that add a mechanism include a review date. Unreviewed mechanisms are
   flagged for re-examination, just like AI mandates in the Charter.

## Language

English is the main language of code, issues and docs. Russian is welcome in discussions and in
`charter/ru/`.
