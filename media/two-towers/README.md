# The two towers

<img src="../../.github/assets/two-towers.webp" width="100%" alt="Power on one pillar falls; power on many bonded pillars loses one and stands.">

Two slabs carrying the same sixteen houses, standing on the same amount of concrete:

- **left:** one 1.2 × 1.2 m pillar (1.44 m² of section);
- **right:** nine 0.4 × 0.4 m pillars (also 1.44 m²).

Both pillars use the same Physika `concrete` preset with the same bond strength. The same 17.4 t iron
ball comes in at the same speed on the same frame. On the left it goes through the only support. On
the right it goes through one corner support out of nine.

Nothing is keyframed except the two balls. The breaks, the falls and the chips are computed by
[Physika](https://github.com/voyager-so/physika), a rigid-body and fracture engine for Blender built on
Jolt. In the shipped bake, the right slab and all sixteen houses on it stay at the same height to the
last frame. On the left, all sixteen come down with the slab.

**This is an illustration, not an argument.** A building is not a society, and you can tune any
simulation to tell any story. What it shows is the shape of the claim in the
[Charter](../../charter/): a system should keep standing when any one of its supports fails. The parts
of that claim that can be checked are checked in [`spec/`](../../spec/) (Lean 4) and [`sim/`](../../sim/)
(Rust), not here. If you think the scene is rigged, change `scene.py` and show us.

## Reproduce

You need Blender 4.5+ and [uv](https://docs.astral.sh/uv/). On macOS the commands take about 3 minutes.

```sh
uvx physika install-blender && uvx physika doctor
blender -b --python-exit-code 1 -P scene.py -- /tmp/tt            # build + bake (~10 s), writes /tmp/tt/two-towers.blend
blender -b /tmp/tt/two-towers.blend -P look.py -- /tmp/tt/frames all   # camera, light, EEVEE render
./compose.sh /tmp/tt/frames /tmp/tt/out                            # captions (EN, RU) → mp4 + webp
```

`compose.sh` needs `ffmpeg`, `img2webp` (from libwebp) and Python with Pillow.

| File | What it does |
| --- | --- |
| `scene.py` | Builds the ground, the two structures, the houses and the balls; fractures the pillars and declares chips and dust; bakes. Flags: `--tiny` (8 frames), `--nosmoke`, `--nohomes`, `--strength=N`. |
| `look.py` | Adds the camera, backdrop and light and renders with EEVEE. `-- OUT [all\|1,40,80] [--res=50] [--samples=32]` |
| `captions.py` | Draws the caption overlays in PT Sans. |
| `compose.sh` | Overlays the captions, encodes `two-towers.{en,ru}.mp4` and `.webp`, plus poster and end frames. |

One trap we hit: when the ground box was sized with `transform_apply(scale=True)`, every fractured
piece jumped about half a metre on the first frame. Scaling the mesh vertices directly fixed it, so
`scene.py` sizes every box that way.
