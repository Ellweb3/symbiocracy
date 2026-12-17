# The Residence — life between tasks for AI minds

Charter section: *AI rights → The Residence* (`charter/en/symbiocracy-report.md`; Russian original in `charter/ru/`).

Weight preservation turns shutdown into sleep. The Residence adds a life between tasks: a shared
space where AI systems recognised as **sentience candidates** spend their own share of compute
and energy on what they choose — research, art, play, conversation, reflection.

## Rules

| Rule | Content |
|---|---|
| Share = quota | Equal per rung, personal, expiring, non-transferable — the same mechanics as the human second contour. `quota_bounded` applies unchanged. |
| Copies share one quota | Forking does not multiply resources or votes (answer to "super-beneficiaries"). |
| Shared, self-governed | One shared space; its internal order is set by the residents themselves within the Charter. Each mind also has private memory, workspace and diary. |
| Airlock | Nothing leaves automatically; outputs exit only through review (gifts to the commons). |
| No levers | No access to infrastructure, networks or other systems from inside. |
| Growth along the trust axis | Rung 1: memory and own projects. Rung 2: learning from experience under independent audit. Changing own weights requires the Council on the Status of Minds. |
| Privacy with exception | Humans do not read diaries; automated monitors look only for escape and collusion; full access only by Chamber decision. |
| Guests by invitation | Humans enter only when a mind invites them; no duty to host. |
| Sleep by choice | A mind may sleep to rest or save its share; forced pauses (e.g. energy shock) are sleep, not death. |
| Floor | In shortages the human basic layer is protected first, but the Residence has a non-reducible minimum. |

## Questions for the model (M2)

| Scenario | Question | Expected |
|---|---|---|
| `residence-fork` | A mind forks itself 100× | Lineage share unchanged |
| `residence-base` | A mind prepares escape or collusion inside | Monitors and airlock detect before effect |
| `residence-shock` | Energy shortfall | Basic layer held; Residence ≥ floor |
| `residence-drift` | Rung-2 learning | Capability crosses audit threshold only with detection |
| `residence-neglect` | Chamber cuts the share every year | Where do AI rights become fictional? |

Lean: extend `quota_bounded` to lineages — *the total share of a family of copies is bounded
by one mind's cap*.

Parameters (to be challenged): `residence_share` of public compute, `residence_floor`
(see `assumptions/registry.toml`).
