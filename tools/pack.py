"""soldier.glb에서 걷기 동작만 뽑아 moves.js로, 인물 GLB는 p0.js부터 차례로 저장한다. 사용: python pack.py <soldier.glb> <인물 폴더> <assets/models>"""
import sys, json, struct, base64, glob, os
sol, ppl, out = sys.argv[1:]
b = open(sol, 'rb').read(); n = struct.unpack('<I', b[12:16])[0]; J, BIN = json.loads(b[20:20 + n]), b[28 + n:]
B, views, accs, seen = bytearray(), [], [], {}
def put(i):
    if i not in seen:
        a = dict(J['accessors'][i]); v = J['bufferViews'][a['bufferView']]; k = {'SCALAR': 4, 'VEC3': 12, 'VEC4': 16}[a['type']]; o = v.get('byteOffset', 0) + a.pop('byteOffset', 0)
        views.append({'buffer': 0, 'byteOffset': len(B), 'byteLength': a['count'] * k}); B.extend(BIN[o:o + a['count'] * k]); a['bufferView'] = len(views) - 1; accs.append(a); seen[i] = len(accs) - 1
    return seen[i]
nodes = [{k: v for k, v in x.items() if k not in ('mesh', 'skin')} for x in J['nodes']]; anims = []
for a in J['animations']:
    if a['name'] not in ('Idle', 'Walk', 'Run'): continue
    ch, sa = [], []
    for c in a['channels']:
        t = c['target']; s = a['samplers'][c['sampler']]
        if t['path'] == 'rotation' or t['path'] == 'translation' and nodes[t['node']]['name'].endswith('Hips'): ch.append({'sampler': len(sa), 'target': t}); sa.append(s | {'input': put(s['input']), 'output': put(s['output'])})
    anims.append({'name': a['name'], 'channels': ch, 'samplers': sa})
h = json.dumps({'asset': J['asset'], 'scene': 0, 'scenes': J['scenes'], 'nodes': nodes, 'animations': anims, 'accessors': accs, 'bufferViews': views, 'buffers': [{'byteLength': len(B)}]}, separators=(',', ':')).encode(); h += b' ' * (-len(h) % 4)
g = struct.pack('<4sII', b'glTF', 2, 28 + len(h) + len(B)) + struct.pack('<I4s', len(h), b'JSON') + h + struct.pack('<I4s', len(B), b'BIN\0') + B
for k, d in [('moves', g)] + [(os.path.basename(p)[:-4], open(p, 'rb').read()) for p in sorted(glob.glob(ppl + '/p*.glb'))]:
    open(f'{out}/{k}.js', 'w').write('(window.GLB = window.GLB || {}).%s = "%s";\n' % (k, base64.b64encode(d).decode())); print(k, len(d) // 1024, 'KB')
