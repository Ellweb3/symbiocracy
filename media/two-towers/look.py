# Camera, light and render. Run on a baked blend:
# blender -b two-towers.blend -P look.py -- OUT_DIR [frames|all] [--res=50] [--samples=64]
import sys, math
from pathlib import Path
import bpy
from mathutils import Vector

argv = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []
out = Path(argv[0]).resolve()
which = argv[1] if len(argv) > 1 else "all"
res = int(next((a.split("=")[1] for a in argv if a.startswith("--res=")), 100))
samples = int(next((a.split("=")[1] for a in argv if a.startswith("--samples=")), 64))
s = bpy.context.scene

def srgb(h):
    h = h.lstrip("#")
    c = [int(h[i:i + 2], 16) / 255 for i in (0, 2, 4)]
    return tuple(((x + 0.055) / 1.055) ** 2.4 if x > 0.04045 else x / 12.92 for x in c) + (1,)

# camera: low and frontal, both structures in frame
cd = bpy.data.cameras.new("cam")
cd.lens = 30
cam = bpy.data.objects.new("cam", cd)
s.collection.objects.link(cam)
cam.location = (0, -23, 5.2)
cam.rotation_euler = (Vector((0, 0, 2.6)) - cam.location).to_track_quat("-Z", "Y").to_euler()

# cyclorama behind the scene so there is no horizon line
import bmesh
bm = bmesh.new()
rows = []
R, Y0 = 6.0, 9.0
prof = [(Y0 - 40, 0.0)] + [(Y0 + R * math.sin(a / 16 * math.pi / 2), R - R * math.cos(a / 16 * math.pi / 2)) for a in range(17)] + [(Y0 + R, 40.0)]
for y, z in prof:
    rows.append([bm.verts.new((x, y, z + 0.001)) for x in (-60, 60)])
for a_, b_ in zip(rows[:-1], rows[1:]):
    bm.faces.new((a_[0], a_[1], b_[1], b_[0]))
me = bpy.data.meshes.new("cyc")
bm.to_mesh(me)
bm.free()
for p in me.polygons:
    p.use_smooth = True
cyc = bpy.data.objects.new("cyc", me)
s.collection.objects.link(cyc)
cyc.data.materials.append(bpy.data.materials["ground"])
s.objects["ground"].hide_render = True
s.camera = cam

# paper world + soft sun
w = bpy.data.worlds.new("paper")
s.world = w
w.use_nodes = True
bg = next(n for n in w.node_tree.nodes if n.type == "BACKGROUND")
bg.inputs["Color"].default_value = srgb("#f6f3ec")
bg.inputs["Strength"].default_value = 0.75
sun = bpy.data.lights.new("sun", "SUN")
sun.energy = 3.2
sun.angle = math.radians(8)
so = bpy.data.objects.new("sun", sun)
s.collection.objects.link(so)
so.rotation_euler = (math.radians(50), math.radians(-18), math.radians(-35))

r = s.render
for eng in ("BLENDER_EEVEE", "BLENDER_EEVEE_NEXT"):
    try:
        r.engine = eng
        break
    except TypeError:
        pass
try:
    s.eevee.taa_render_samples = samples
    s.eevee.use_shadows = True
except Exception:
    pass
r.resolution_x, r.resolution_y, r.resolution_percentage = 1920, 960, res
r.film_transparent = False
s.view_settings.view_transform = "AgX"
s.view_settings.look = "AgX - Base Contrast" if "AgX - Base Contrast" in [i.identifier for i in s.view_settings.bl_rna.properties["look"].enum_items] else "None"
r.image_settings.file_format = "PNG"
frames = range(s.frame_start, s.frame_end + 1) if which == "all" else [int(x) for x in which.split(",")]
out.mkdir(parents=True, exist_ok=True)
for f in frames:
    s.frame_set(f)
    r.filepath = str(out / f"{f:04d}.png")
    bpy.ops.render.render(write_still=True)
