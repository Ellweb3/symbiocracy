# Two towers: the same blow against power on one pillar and power spread over many.
# Run: blender -b --python-exit-code 1 -P scene.py -- OUT_DIR [--tiny]
import sys, math, random
from pathlib import Path
import bpy
import physika as v

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
out = Path(argv[0] if argv else "out").resolve()
tiny = "--tiny" in argv
out.mkdir(parents=True, exist_ok=True)
random.seed(4)

bpy.ops.wm.read_homefile(use_empty=True)
s = bpy.context.scene
s.render.fps, s.render.fps_base = 24, 1
s.frame_start, s.frame_end = 1, 8 if tiny else 156
FRAMES = s.frame_end

def srgb(h):
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(((x + 0.055) / 1.055) ** 2.4 if x > 0.04045 else x / 12.92 for x in c) + (1,)

def mat(name, hexcol, rough=0.85, metal=0.0):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    b.inputs["Base Color"].default_value = srgb(hexcol)
    b.inputs["Roughness"].default_value = rough
    b.inputs["Metallic"].default_value = metal
    return m

M_GROUND = mat("ground", "#ece7dc", 0.95)
M_CONCRETE = mat("concrete", "#b9b2a4", 0.9)
M_IRON = mat("iron", "#2a2926", 0.35, 1.0)
M_HOMES = [mat("home_a", "#0e5e5b", 0.7), mat("home_b", "#c46f28", 0.7), mat("home_c", "#e9e2d2", 0.8)]

def box(name, loc, size, material):
    bpy.ops.mesh.primitive_cube_add(size=1, location=loc)
    o = bpy.context.object
    o.name = name
    for vt in o.data.vertices:  # scale the mesh itself: Physika reads applied transforms wrongly
        vt.co.x *= size[0]
        vt.co.y *= size[1]
        vt.co.z *= size[2]
    o.data.materials.append(material)
    return o

def rigid(o, kind="ACTIVE", shape="BOX", mass=None, friction=0.7):
    bpy.context.view_layer.objects.active = o
    o.select_set(True)
    bpy.ops.rigidbody.object_add(type=kind)
    o.select_set(False)
    r = o.rigid_body
    r.collision_shape = shape
    r.friction = friction
    r.restitution = 0.05
    r.use_margin = False
    r.collision_margin = 0
    if mass:
        r.mass = mass
    return r

# ground
g = box("ground", (0, 0, -0.5), (80, 60, 1), M_GROUND)
rigid(g, "PASSIVE", friction=0.8)

H, SLAB, T, GAP = 4.0, 7.0, 0.45, 0.02     # column height, slab size, slab thickness
X = {"one": -6.2, "many": 6.2}  # centres of the two structures
fracture_jobs = []

def structure(key, columns, side):
    cx = X[key]
    cols = []
    for i, (dx, dy) in enumerate(columns):
        c = box(f"{key}_col{i}", (cx + dx, dy, H / 2), (side, side, H), M_CONCRETE)
        cols.append(c)
    slab = box(f"{key}_slab", (cx, 0, H + T / 2 + GAP), (SLAB, SLAB, T), M_CONCRETE)
    # homes on the slab: the common heritage everyone lives on
    n, step = (0 if "--nohomes" in argv else 4), 1.45
    for i in range(n):
        for j in range(n):
            hx = cx + (i - (n - 1) / 2) * step
            hy = (j - (n - 1) / 2) * step
            sz = random.uniform(0.42, 0.6)
            hz = random.uniform(0.45, 0.95)
            h = box(f"{key}_home{i}{j}", (hx, hy, H + T + hz / 2 + 2 * GAP), (sz, sz, hz),
                    random.choice(M_HOMES))
            rigid(h, mass=650 * sz * sz * hz, friction=0.8)
    return cols, slab

# Same concrete in the supports: one 1.2 m column vs nine 0.4 m columns (1.44 m² each way).
one_cols, one_slab = structure("one", [(0, 0)], 1.2)
grid = [(dx, dy) for dx in (-2.8, 0, 2.8) for dy in (-2.8, 0, 2.8)]
many_cols, many_slab = structure("many", grid, 0.4)

# the same blow: an iron ball, same mass, same speed, same frame
def ball(name, x, y_stop, y_hit):
    bpy.ops.mesh.primitive_uv_sphere_add(radius=0.8, segments=64, ring_count=32)
    b = bpy.context.object
    b.name = name
    bpy.ops.object.shade_smooth()
    b.data.materials.append(M_IRON)
    r = rigid(b, mass=17400, shape="SPHERE", friction=0.5)
    r.kinematic = True
    speed, hit_frame = 11.0, 36
    for f in range(1, FRAMES + 1):
        y = y_hit + speed * (f - hit_frame) / 24
        if y > y_stop:
            y = y_stop + 1.2 * (1 - math.exp(-(y - y_stop) / 1.2))
        b.location = (x, y, 0.8)
        b.keyframe_insert("location", frame=f)
    return b

ball("blow_one", X["one"], 0.4, -1.4)                 # through the single pillar
ball("blow_many", X["many"] + 2.8, -2.4, -3.0)        # through one corner pillar of nine

w = s.rigidbody_world
w.substeps_per_frame = 10
w.solver_iterations = 20
w.point_cache.frame_start, w.point_cache.frame_end = 1, FRAMES

bpy.ops.object.select_all(action="DESELECT")
k = 0.25 if tiny else 1
STRENGTH = float(next((a.split("=")[1] for a in argv if a.startswith("--strength=")), 12))
v.fracture(one_cols[0], material="concrete", count=max(8, int(90 * k)), seed=1, detail=0, strength=STRENGTH)
for i, c in enumerate(many_cols):
    v.fracture(c, material="concrete", count=max(4, int(12 * k)), seed=10 + i, detail=0, strength=STRENGTH)
for slab in (one_slab, many_slab):
    v.fracture(slab, mode="impact", material="concrete", min_size=0.25)
sources = [one_cols[0], one_slab, many_slab] + many_cols
v.debris(sources, name="chips")
if not tiny and "--nosmoke" not in argv:
    v.smoke(sources, name="dust", material="concrete_dust")

blend = out / "two-towers.blend"
bpy.ops.wm.save_as_mainfile(filepath=str(blend))
report = v.bake()
print("BAKE", report)
bpy.ops.wm.save_mainfile()
v.preview([1, 20, 35, 42, 55, 80, 120, FRAMES] if not tiny else [1, FRAMES], str(out / "stills"))
