"""Microsoft Rocketbox 인물(FBX)을 게임 동작과 같은 Mixamo 뼈대에 다시 붙여 GLB로 만든다.
사용: python person.py <Rocketbox 인물 폴더> <동작이 든 soldier.glb> <출력.glb>    (bpy, numpy, pillow 필요)"""
import bpy, sys, os, glob, json, struct, io
import numpy as np
from PIL import Image

src, sol, out = sys.argv[-3:]
name = os.path.basename(src.rstrip('/'))

# --- 기준 뼈대: soldier.glb ---
b = open(sol, 'rb').read()
n = struct.unpack('<I', b[12:16])[0]
J, BIN = json.loads(b[20:20 + n]), b[28 + n:]
def acc(i):
    a = J['accessors'][i]; v = J['bufferViews'][a['bufferView']]
    k = {'SCALAR': 1, 'VEC3': 3, 'VEC4': 4, 'MAT4': 16}[a['type']]
    return np.frombuffer(BIN, '<f4', a['count'] * k, v.get('byteOffset', 0) + a.get('byteOffset', 0)).reshape(-1, k)
def quat(q):
    x, y, z, w = q
    return np.array([[1-2*(y*y+z*z), 2*(x*y-z*w), 2*(x*z+y*w)], [2*(x*y+z*w), 1-2*(x*x+z*z), 2*(y*z-x*w)], [2*(x*z-y*w), 2*(y*z+x*w), 1-2*(x*x+y*y)]])
nodes = J['nodes']
parent = {c: i for i, x in enumerate(nodes) for c in x.get('children', [])}
root = nodes[0]
R0 = quat(root['rotation'])
G, P = {}, {}                       # 뼈 이름 -> 월드 회전, 위치
for sk in J['skins']:
    for j, m in zip(sk['joints'], acc(sk['inverseBindMatrices'])):
        w = np.linalg.inv(m.reshape(4, 4).T.astype(float)); r = w[:3, :3]; r = r / np.linalg.norm(r, axis=0)
        k = nodes[j]['name'].split(':')[-1]
        G[k], P[k] = R0 @ r, R0 @ w[:3, 3] * root['scale'][0]
idx = {x['name'].split(':')[-1]: i for i, x in enumerate(nodes)}

# --- 인물 ---
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.fbx(filepath=f'{src}/Export/{name}.fbx')
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
me = max((o for o in bpy.data.objects if o.type == 'MESH'), key=lambda o: len(o.data.polygons))
turn = np.sign(P['LeftArm'][0])     # 기준 뼈대가 바라보는 쪽에 맞춘다
CV = np.array([[turn, 0, 0], [0, 0, 1], [0, -turn, 0]], float)
rp = {q.name.replace('Bip01 ', ''): CV @ np.array(arm.matrix_world @ q.head_local) for q in arm.data.bones}
rpar = {q.name.replace('Bip01 ', ''): q.parent and q.parent.name.replace('Bip01 ', '') for q in arm.data.bones}
MAP = {'Pelvis': 'Hips', 'Spine': 'Spine', 'Spine1': 'Spine1', 'Spine2': 'Spine2', 'Neck': 'Neck', 'Head': 'Head'}
for s, L in (('L', 'Left'), ('R', 'Right')):
    MAP |= {f'{s} {a}': L + c for a, c in {'Clavicle': 'Shoulder', 'UpperArm': 'Arm', 'Forearm': 'ForeArm', 'Hand': 'Hand', 'Thigh': 'UpLeg', 'Calf': 'Leg', 'Foot': 'Foot', 'Toe0': 'ToeBase'}.items()}
    for i, f in enumerate(['Thumb', 'Index', 'Middle', 'Ring', 'Pinky']):
        for k in range(3):
            MAP[f'{s} Finger{i}{k or ""}'] = f'{L}Hand{f}{k + 1}'
MAP = {a: c for a, c in MAP.items() if c in G}
def owner(q):
    while q not in MAP: q = rpar[q]
    return q
unit = lambda v: v / (np.linalg.norm(v) + 1e-12)
def arc(a, c):
    a, c = unit(a), unit(c); v = np.cross(a, c); d = a @ c
    k = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return np.eye(3) + k + k @ k / (1 + d)
def frame(f, s):
    f = unit(f); u = unit(np.cross(s, f)); return np.stack([f, u, np.cross(f, u)], 1)
def axis(a, t):
    a = unit(a); k = np.array([[0, -a[2], a[1]], [a[2], 0, -a[0]], [-a[1], a[0], 0]])
    return np.eye(3) + np.sin(t) * k + (1 - np.cos(t)) * k @ k
order = []
def walk(q):
    order.append(q)
    for c in rpar:
        if rpar[c] == q and c in MAP: walk(c)
walk('Pelvis')
D, Q = {}, {}                       # 자세를 맞추는 회전과 새 관절 위치
I = np.eye(3)
for q in order:
    # 다리가 척추에 달린 뼈대라 부모는 기준 뼈대 쪽을 따른다
    pp = 'Pelvis' if q.endswith('Thigh') else rpar[q]
    if pp is None: D[q], Q[q] = I, rp[q]; continue
    Q[q] = Q[pp] + D[pp] @ (rp[q] - rp[pp]); s, t = q[:2], q[2:]; base = D[pp]
    if t in ('UpperArm', 'Forearm', 'Thigh', 'Calf'):
        ch = s + {'UpperArm': 'Forearm', 'Forearm': 'Hand', 'Thigh': 'Calf', 'Calf': 'Foot'}[t]
        D[q] = arc(base @ (rp[ch] - rp[q]), P[MAP[ch]] - P[MAP[q]]) @ base
        if t == 'Forearm':          # 손바닥 방향 차이의 절반을 팔뚝에서 비튼다
            h = lambda p, m: frame(p[m[1]] - p[m[0]], p[m[3]] - p[m[2]])
            K = [s + 'Hand', s + 'Finger2', s + 'Finger1', s + 'Finger4']
            K = K if all(x in MAP for x in K) else [s + 'Hand', s + 'Finger1', s + 'Finger1', s + 'Finger0']
            H = h(P, [MAP[x] for x in K]) @ h(rp, K).T; d = H @ D[q].T; ax = unit(P[MAP[ch]] - P[MAP[q]])
            tw = np.arctan2(ax @ np.array([d[2, 1] - d[1, 2], d[0, 2] - d[2, 0], d[1, 0] - d[0, 1]]), np.trace(d) - 1)
            D[q], D[ch] = axis(ax, tw * .5) @ D[q], H
    elif t == 'Hand': pass
    elif t.startswith('Finger'):
        ch = next((c for c in MAP if rpar[c] == q), None)
        D[q] = arc(base @ (rp[ch] - rp[q]), P[MAP[ch]] - P[MAP[q]]) @ base if ch else base
    elif t == 'Foot':
        f, g = rp[s + 'Toe0'] - rp[q], P[MAP[s + 'Toe0']] - P[MAP[q]]; f[1] = g[1] = 0; D[q] = arc(f, g)
    elif t == 'Toe0': D[q] = base
    else: D[q] = I

# --- 정점 ---
m = me.data; m.calc_loop_triangles()
gn = [g.name.replace('Bip01 ', '') for g in me.vertex_groups]
MW = np.array(me.matrix_world); N3 = np.linalg.inv(MW[:3, :3]).T
co = np.array([v.co for v in m.vertices]) @ MW[:3, :3].T + MW[:3, 3]; co = co @ CV.T
joints = [x for x in idx if x in G]; jid = {x: i for i, x in enumerate(joints)}
VJ, VW = np.zeros((len(co), 4), np.uint8), np.zeros((len(co), 4)); pos, rot = np.zeros_like(co), np.zeros((len(co), 3, 3))
for i, v in enumerate(m.vertices):
    w = {}
    for g in v.groups:
        if g.weight > 0: q = owner(gn[g.group]); w[q] = w.get(q, 0) + g.weight
    top = sorted(w.items(), key=lambda t: -t[1])[:4]; tot = sum(t[1] for t in top)
    for k, (q, x) in enumerate(top):
        x /= tot; VJ[i, k], VW[i, k] = jid[MAP[q]], x; pos[i] += x * (D[q] @ (co[i] - rp[q]) + Q[q]); rot[i] += x * D[q]
uvl = m.uv_layers.active.data; cn = m.corner_normals
slots = [s.name.split('_')[-1].split('.')[0].lower() for s in m.materials]
tex = lambda part, kind: Image.open(glob.glob(f'{src}/Textures/*_{part}_{kind}.tga')[0])
prim = {0: {}, 1: {}}; ind = {0: [], 1: []}
for t in m.loop_triangles:
    sl = slots[t.material_index]; g = 1 if sl == 'opacity' else 0
    uv = np.array([uvl[l].uv for l in t.loops]); uv -= np.floor(uv.mean(0))
    for l, v, (a, c) in zip(t.loops, t.vertices, uv):
        a, c = float(np.clip(a, .001, .999)), 1 - float(np.clip(c, .001, .999))
        if sl == 'body': a = a * 2 / 3
        elif sl == 'head': a, c = 2 / 3 + a / 3, c / 2
        nn = unit(rot[v] @ (CV @ (N3 @ np.array(cn[l].vector))))
        key = (v, round(a, 5), round(c, 5), *np.round(nn, 2)); d = prim[g]
        if key not in d: d[key] = (len(d), nn)
        ind[g].append(d[key][0])
def jpg(im, q):
    f = io.BytesIO(); im.save(f, 'JPEG', quality=q, optimize=True); return f.getvalue(), 'image/jpeg'
def atlas(kind, s, q):
    o = Image.new('RGB', (s * 3 // 2, s), (128, 128, 255) if kind == 'normal' else (90, 80, 70))
    o.paste(tex('body', kind).convert('RGB').resize((s, s), 1), (0, 0)); o.paste(tex('head', kind).convert('RGB').resize((s // 2, s // 2), 1), (s, 0)); return jpg(o, q)
images = [atlas('color', 1024, 86), atlas('normal', 1024, 80)]
if ind[1]:
    f = io.BytesIO(); tex('opacity', 'color').convert('RGBA').resize((512, 512), 1).quantize(128, method=2).save(f, 'PNG', optimize=True); images.append((f.getvalue(), 'image/png'))

# --- GLB 쓰기 ---
B, views, accs = bytearray(), [], []
def view(d, target=None):
    while len(B) % 4: B.append(0)
    views.append({'buffer': 0, 'byteOffset': len(B), 'byteLength': len(d)} | ({'target': target} if target else {})); B.extend(d); return len(views) - 1
def put(a, typ, ct, target=None, **k):
    accs.append({'bufferView': view(a.tobytes(), target), 'componentType': ct, 'count': len(a), 'type': typ} | k); return len(accs) - 1
jn, lut = [], {}
used = [x for x in idx if x in G]
Rt = lambda M: (lambda K: [float(x) for x in K])(np.array(__import__('mathutils').Matrix(M.tolist()).to_quaternion())[[1, 2, 3, 0]])
newP = {MAP[q]: Q[q] for q in Q}
for x in used:                       # 짝이 없는 끝 뼈는 원래 간격을 유지한다
    if x not in newP: pa = nodes[parent[idx[x]]]['name'].split(':')[-1]; newP[x] = newP[pa] + (P[x] - P[pa])
for i, x in enumerate(used): lut[x] = i + 1
nd = [{'name': 'Character', 'rotation': root['rotation'], 'scale': root['scale'], 'children': [lut['Hips']]}]
for x in used:
    pa = nodes[parent[idx[x]]]['name'].split(':')[-1]; gp, pp = (G[pa], newP[pa]) if pa in G else (R0, np.zeros(3))
    e = {'name': 'mixamorig:' + x, 'rotation': Rt(gp.T @ G[x]), 'translation': [float(v) for v in gp.T @ (newP[x] - pp) / root['scale'][0]]}
    ch = [lut[c] for c in used if nodes[parent[idx[c]]]['name'].split(':')[-1] == x]
    if ch: e['children'] = ch
    nd.append(e)
S = root['scale'][0]; ibm = []
for x in joints:
    M = np.eye(4); M[:3, :3] = R0.T @ G[x]; M[:3, 3] = R0.T @ newP[x] / S; ibm.append(np.linalg.inv(M).T)
prims = []
for g in (0, 1):
    if not ind[g]: continue
    ks = list(prim[g]); vi = np.array([k[0] for k in ks]); p = (pos[vi] @ R0 / S).astype('<f4')
    w8 = np.round(VW[vi] * 255).astype(int); w8[:, 0] += 255 - w8.sum(1)
    prims.append({'attributes': {'POSITION': put(p, 'VEC3', 5126, 34962, min=p.min(0).tolist(), max=p.max(0).tolist()), 'NORMAL': put((np.array([prim[g][k][1] for k in ks]) @ R0).astype('<f4'), 'VEC3', 5126, 34962), 'TEXCOORD_0': put(np.array([k[1:3] for k in ks], '<f4'), 'VEC2', 5126, 34962), 'JOINTS_0': put(VJ[vi], 'VEC4', 5121, 34962), 'WEIGHTS_0': put(w8.astype(np.uint8), 'VEC4', 5121, 34962, normalized=True)}, 'indices': put(np.array(ind[g], '<u2'), 'SCALAR', 5123, 34963), 'material': g})
mats = [{'name': 'body', 'pbrMetallicRoughness': {'baseColorTexture': {'index': 0}, 'metallicFactor': 0, 'roughnessFactor': .85}, 'normalTexture': {'index': 1}}]
if ind[1]: mats.append({'name': 'hair', 'alphaMode': 'MASK', 'alphaCutoff': .22, 'doubleSided': True, 'pbrMetallicRoughness': {'baseColorTexture': {'index': 2}, 'metallicFactor': 0, 'roughnessFactor': .8}})
nd.append({'name': 'person', 'mesh': 0, 'skin': 0}); nd[0]['children'].append(len(nd) - 1)
js = {'asset': {'version': '2.0', 'copyright': 'Microsoft Rocketbox, MIT License, (c) 2020 Microsoft'}, 'scene': 0, 'scenes': [{'nodes': [0]}], 'nodes': nd, 'meshes': [{'primitives': prims}], 'materials': mats, 'skins': [{'joints': [lut[x] for x in joints], 'inverseBindMatrices': put(np.array(ibm, '<f4').reshape(-1, 16), 'MAT4', 5126)}], 'images': [{'bufferView': view(d), 'mimeType': t} for d, t in images], 'samplers': [{}], 'textures': [{'source': i, 'sampler': 0} for i in range(len(images))]}
while len(B) % 4: B.append(0)
js |= {'accessors': accs, 'bufferViews': views, 'buffers': [{'byteLength': len(B)}]}
h = json.dumps(js, separators=(',', ':')).encode(); h += b' ' * (-len(h) % 4)
open(out, 'wb').write(struct.pack('<4sII', b'glTF', 2, 28 + len(h) + len(B)) + struct.pack('<I4s', len(h), b'JSON') + h + struct.pack('<I4s', len(B), b'BIN\0') + B)
print(name, 'turn', turn, 'tris', len(ind[0]) // 3, len(ind[1]) // 3, 'verts', len(prim[0]), 'height', pos[:, 1].max().round(2), 'feet', pos[:, 1].min().round(3), os.path.getsize(out) // 1024, 'KB', 'slots', slots)
