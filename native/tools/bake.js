// 웹 버전을 브라우저로 띄워 총, 물건, 동작, 하늘, 소리를 뽑아 native/assets에 저장한다. 1장 맵은 생성기 비교용이다.
// 사용: node tools/bake.js   (playwright 필요)
const { chromium } = require('playwright'), fs = require('fs'), path = require('path'), http = require('http');
const WEB = path.join(__dirname, '../..'), OUT = path.join(__dirname, '../assets');
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.jpg': 'image/jpeg', '.png': 'image/png' };
(async () => {
  const srv = http.createServer((q, r) => { const f = path.normalize(path.join(WEB, decodeURIComponent(q.url.split('?')[0]))); if (!f.startsWith(WEB) || !fs.existsSync(f) || !fs.statSync(f).isFile()) { r.writeHead(404); return r.end(); } r.writeHead(200, { 'content-type': TYPES[path.extname(f)] || 'application/octet-stream' }); if (/game\.js$/.test(f)) return r.end(fs.readFileSync(f, 'utf8').replace('window.game = {', 'window.game = { itemModel, planeModel,')); fs.createReadStream(f).pipe(r); }).listen(0);
  await new Promise(ok => srv.once('listening', ok));
  for (const d of ['world', 'tex', 'models', 'sounds', 'fonts', 'shaders']) fs.mkdirSync(path.join(OUT, d), { recursive: true });
  const save = (n, b64) => fs.writeFileSync(path.join(OUT, n), Buffer.from(b64, 'base64'));
  for (const f of fs.readdirSync(path.join(WEB, 'assets/tex'))) if (!/^sky/.test(f)) fs.copyFileSync(path.join(WEB, 'assets/tex', f), path.join(OUT, 'tex', f));
  for (const f of fs.readdirSync(path.join(WEB, 'assets/models'))) if (f !== 'moves.js') { const m = fs.readFileSync(path.join(WEB, 'assets/models', f), 'utf8').match(/["'`]([A-Za-z0-9+/=]{100,})/); save(`models/${path.basename(f, '.js')}.glb`, m[1]); }
  for (const d of ['fonts', 'shaders']) for (const f of fs.readdirSync(path.join(__dirname, '..', d))) fs.copyFileSync(path.join(__dirname, '..', d, f), path.join(OUT, d, f));
  const b = await chromium.launch({ args: ['--use-gl=swiftshader', '--enable-webgl', '--ignore-gpu-blocklist'] }), p = await b.newPage(); p.on('pageerror', e => console.log('page error', e.message));
  await p.addInitScript(() => localStorage.setItem('trigger-opt', '{"low":true}')); await p.goto(`http://localhost:${srv.address().port}/index.html`); await p.waitForSelector('#go:not([hidden])', { timeout: 90000 }); await p.evaluate('HOLD=1');
  await p.evaluate(() => {
    window.b64 = u8 => { let s = ''; for (let i = 0; i < u8.length; i += 32768) s += String.fromCharCode.apply(null, u8.subarray(i, i + 32768)); return btoa(s); };
    // 숫자 배열을 한 덩어리로 모으고 [시작, 개수]만 JSON에 남긴다
    window.Pack = class { constructor() { this.a = []; this.n = 0; } f(v) { const x = Float32Array.from(v), r = [this.n, x.length]; this.a.push(new Uint8Array(x.buffer)); this.n += x.length; return r; } u(v) { const x = Uint32Array.from(v), r = [this.n, x.length]; this.a.push(new Uint8Array(x.buffer)); this.n += x.length; return r; } out() { const o = new Uint8Array(this.n * 4); let k = 0; for (const x of this.a) { o.set(x, k); k += x.length; } return b64(o); } };
    window.geoOut = (P, g) => ({ p: P.f(g.attributes.position.array), n: P.f(g.attributes.normal.array), u: g.attributes.uv ? P.f(g.attributes.uv.array) : null, i: g.index ? P.u(g.index.array) : null });
  });
  const world = await p.evaluate(() => {
    const ch = CHAPTERS[0], P = new Pack(); World.build(ch, false); const J = { h: P.f(World.H), splat: P.f(World.W), solids: World.solids.map(s => ({ r: s.r || 0, x: s.x || 0, z: s.z || 0, a: [s.x0, s.y0, s.z0], b: [s.x1, s.y1, s.z1], wood: !!s.wood, tree: !!s.tree })), houses: World.houses.map(h => [h.x, h.z, h.w, h.d]) };
    const G = new Pack(), geos = {}; for (const k in TREE) geos[k] = geoOut(G, TREE[k]);
    // 배와 낙하산, 수송기
    const flat = (r, col) => { r.updateMatrixWorld(true); const o = []; r.traverse(m => { if (!m.isMesh) return; const g = m.geometry.clone(); g.applyMatrix4(m.matrixWorld); const c = m.material.color; o.push({ c: [c.r, c.g, c.b, m.material.roughness, m.material.metalness], col: col && g.attributes.color ? G.f(g.attributes.color.array) : null, ...geoOut(G, g) }); }); return o; };
    World.dispose(); World.build(CHAPTERS[2], true); const bg = World.boatG; bg.parent.remove(bg); bg.position.set(0, 0, 0); const chute = makeChute(), things = { boat: flat(bg), plane: flat(game.planeModel()), chute: flat(chute, 1) }, lines = G.f(chute.children[1].geometry.attributes.position.array); return { g: { geos, things, lines }, gb: G.out(), j: J, b: P.out() };
  });
  fs.writeFileSync(OUT + '/world/ch1.json', JSON.stringify(world.j)); save('world/ch1.bin', world.b); fs.writeFileSync(OUT + '/world/things.json', JSON.stringify(world.g)); save('world/things.bin', world.gb); console.log('things');
  const guns = await p.evaluate(() => {
    const P = new Pack(), M = GunKit.mats(), nm = new Map(Object.entries(M).map(([k, v]) => [v, k])), parts = g => { const r = []; g.updateMatrixWorld(true); g.traverse(m => { if (!m.isMesh || !nm.has(m.material)) return; const q = m.geometry.clone(); q.applyMatrix4(m.matrixWorld); r.push({ m: nm.get(m.material), ...geoOut(P, q) }); }); return r; };
    const mats = {}, out = {}, scopes = {}, items = {}; for (const k in M) mats[k] = [M[k].color.r, M[k].color.g, M[k].color.b, M[k].roughness, M[k].metalness];
    for (const id of ['m416', 'akm', 'ump45', 'mutant', 'kar98']) {
      const g = GunKit.make(id), U = g.userData, gear = {}; for (const k in PARTS) if (RIG[id].includes(PARTS[k].slot) && (!PARTS[k].guns || PARTS[k].guns.includes(id))) { const q = GunKit.make(id); GunKit.gear(q, { [PARTS[k].slot]: k }); gear[k] = parts(q.userData.gear); }
      out[id] = { parts: parts(g), gear, r: U.R.map(v => v.toArray()), l: U.L.map(v => v.toArray()), mz: U.mz[0].toArray(), mount: U.mount.map(m => m.position.toArray()) };
    }
    for (const k in SCOPES) { const g = GunKit.scope(k); scopes[k] = { parts: parts(g), y: g.userData.y, eye: g.userData.eye }; }
    for (const k of [...Object.keys(PARTS), ...Object.keys(ITEMS)]) if (!/^[.\d]|^nade/.test(k)) items[k] = parts(game.itemModel(k));
    return { j: { mats, guns: out, scopes, items }, b: P.out() };
  });
  fs.writeFileSync(OUT + '/world/guns.json', JSON.stringify(guns.j)); save('world/guns.bin', guns.b);
  const sol = await p.evaluate(() => {
    const P = new Pack(), g = THREE.SkeletonUtils.clone(MODEL.moves.scene), anims = MODEL.moves.animations, bones = [], clips = {}, rests = []; g.updateMatrixWorld(true);
    MODEL.p0.traverse(b => { if (!b.isMesh && b !== MODEL.p0 && !b.isGroup && b.name !== 'person' && b.name !== 'Scene') bones.push(b.name); else if (b.name === 'Character') bones.push(b.name); });
    const get = (r, n) => { let q = null; r.traverse(o => { if (o.name === n) q = q || o; }); return q; }, list = bones.map(n => get(g, n));
    const first = bones.map(n => get(MODEL.p0, n)), id = new Map(first.map((b, i) => [b, i]));
    const J = first.map(b => ({ name: b.name, parent: id.has(b.parent) ? id.get(b.parent) : -1, p: b.position.toArray(), q: b.quaternion.toArray(), s: b.scale.toArray() }));
    for (let i = 0; i < 8; i++) rests.push(bones.map(n => get(MODEL['p' + i], n).position.toArray()));
    const hip0 = get(MODEL.moves.scene, bones.find(n => /Hips$/.test(n))).position.length();
    for (const n of ['Idle', 'Walk', 'Run']) { const mix = new THREE.AnimationMixer(g), c = THREE.AnimationClip.findByName(anims, n); mix.clipAction(c).play(); const N = Math.max(2, Math.round(c.duration * 30)), d = []; for (let i = 0; i < N; i++) { mix.setTime(i / N * c.duration); for (const b of list) d.push(...b.quaternion.toArray(), ...b.position.toArray()); } clips[n] = { frames: N, dur: c.duration, d: P.f(d) }; mix.stopAllAction(); mix.uncacheRoot(g); }
    return { j: { bones: J, clips, rests, hip0 }, b: P.out() };
  });
  fs.writeFileSync(OUT + '/world/people.json', JSON.stringify(sol.j)); save('world/people.bin', sol.b); console.log('bones', sol.j.bones.length);
  // 하늘: 파노라마를 정육면체 6면으로. Bevy는 큐브맵을 z가 뒤집힌 좌표로 읽는다
  for (const sky of ['sky1', 'sky2', 'sky3', 'sky4']) save(`tex/${sky}.png`, await p.evaluate(sky => {
    const im = TEX[sky].image, c = document.createElement('canvas'); c.width = im.width; c.height = im.height; const x = c.getContext('2d'); x.drawImage(im, 0, 0); const s = x.getImageData(0, 0, c.width, c.height).data, S = 1024, o = document.createElement('canvas'); o.width = S; o.height = S * 6; const y = o.getContext('2d'), W = c.width, H = c.height;
    const F = [(a, b) => [1, -b, -a], (a, b) => [-1, -b, a], (a, b) => [a, 1, b], (a, b) => [a, -1, -b], (a, b) => [a, -b, 1], (a, b) => [-a, -b, -1]];
    F.forEach((f, k) => { const d = y.createImageData(S, S); for (let j = 0; j < S; j++) for (let i = 0; i < S; i++) { let [dx, dy, dz] = f((i + .5) / S * 2 - 1, (j + .5) / S * 2 - 1); dz = -dz; const l = Math.hypot(dx, dy, dz), th = Math.acos(dy / l); let u = Math.atan2(dz, -dx) / 6.283185; u -= Math.floor(u); const px = u * W - .5, py = Math.min(H - 1.001, Math.max(0, th / Math.PI * H - .5)), x0 = Math.floor(px), y0 = Math.floor(py), fx = px - x0, fy = py - y0, at = (X, Y, q) => s[(Y * W + (X + W) % W) * 4 + q]; for (let q = 0; q < 3; q++) d.data[(j * S + i) * 4 + q] = (at(x0, y0, q) * (1 - fx) + at(x0 + 1, y0, q) * fx) * (1 - fy) + (at(x0, y0 + 1, q) * (1 - fx) + at(x0 + 1, y0 + 1, q) * fx) * fy; d.data[(j * S + i) * 4 + 3] = 255; } y.putImageData(d, 0, k * S); });
    return o.toDataURL('image/png').split(',')[1];
  }, sky));
  save('tex/wave_n.png', await p.evaluate(() => TEX.wave.image.toDataURL('image/png').split(',')[1]));
  for (const n of ['puff', 'flash']) save(`tex/${n}.png`, await p.evaluate(n => TEX[n].image.toDataURL('image/png').split(',')[1], n));
  // 조준경 화면. 6배율과 8배율은 같은 그림을 쓴다
  for (const [id, m] of [['x4', 4], ['x6', 6]]) save(`tex/${id}.png`, await p.evaluate(async ([id, m]) => {
    const S = 1440, c = document.createElement('canvas'); c.width = c.height = S; const x = c.getContext('2d'), v = S / 100, g = x.createRadialGradient(S / 2, S / 2, 0, S / 2, S / 2, S * .7071); const st = (r, col) => g.addColorStop(Math.min(1, r * v / (S * .7071)), col); st(0, 'rgba(0,0,0,0)'); st(40, 'rgba(0,0,0,0)'); st(41.2, 'rgba(0,0,0,.67)'); st(42.4, '#050606'); st(44, '#17191a'); st(46, '#050606'); g.addColorStop(1, '#050606'); x.fillStyle = g; x.fillRect(0, 0, S, S);
    Hud.reticle(id, 0, m, 100); const svg = document.getElementById('ret').innerHTML.replace(/<text.*<\/text>/, ''), im = new Image(); im.src = 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" width="${84 * v}" height="${84 * v}" viewBox="-100 -100 200 200" stroke="#0b0b0b" fill="#0b0b0b">${svg}</svg>`); await im.decode(); x.drawImage(im, 8 * v, 8 * v); return c.toDataURL('image/png').split(',')[1];
  }, [id, m]));
  const SOUNDS = { ar: [1.6, 's.gun("ar")'], ak: [1.6, 's.gun("ak")'], smg: [1.6, 's.gun("smg")'], sr: [2.2, 's.gun("sr")'], hush: [.6, 's.gun("ar",0,0,.35)'], ar_far: [2, 's.gun("ar",90)', 90], ak_far: [2, 's.gun("ak",90)', 90], smg_far: [2, 's.gun("smg",90)', 90], sr_far: [2.4, 's.gun("sr",90)', 90], bolt: [.9, 's.bolt()'], crack: [.4, 's.crack(0)'], boom: [2.6, 's.boom(0,0)'], spot: [.4, 's.spot(0)'], flare: [2, 's.flare(0,0)'], plane: [7.2, 's.plane()'], pick: [.2, 's.pick()'], hit: [.3, 's.hit(0)'], head: [.3, 's.hit(1)'], reload: [2.5, 's.reload(2.3)'], swap: [.4, 's.swap()'], step: [.25, 's.step(0,0,1,0)'], stepw: [.25, 's.step(0,0,1,1)'], tick: [.2, 's.tick()'], money: [.9, 's.money()'], thud: [.4, 's.hurt()'], wind: [11.1, ''] };
  for (const [n, [len, code, far]] of Object.entries(SOUNDS)) save(`sounds/${n}.wav`, await p.evaluate(async ([len, code, far]) => {
    const R = 44100, off = new OfflineAudioContext(2, Math.round(len * R), R), real = off.createBufferSource.bind(off), A = window.AudioContext, s = Object.assign(Object.create(Snd), { ctx: null, on: true, vol: .8 }); if (code) off.createBufferSource = () => { const q = real(); q.start = () => {}; return q; };
    window.AudioContext = function () { return off; }; s.init(); window.AudioContext = A; off.createBufferSource = real; (0, eval)('(s=>{' + code + '})')(s); const b = await off.startRendering(), l = b.getChannelData(0), r = b.getChannelData(1), N = l.length, o = new DataView(new ArrayBuffer(44 + N * 4)), W = (p, t) => [...t].forEach((c, i) => o.setUint8(p + i, c.charCodeAt(0))); if (!code) { const f = R; for (let i = 0; i < f; i++) for (const c of [l, r]) c[i] = c[i] * (i / f) + c[N - f + i] * (1 - i / f); }
    if (far) { const k = 1 + far / 34, q = Math.floor(far / 340 * R); for (const c of [l, r]) { c.copyWithin(0, q); c.fill(0, N - q); for (let i = 0; i < N; i++) c[i] *= k; } } const M = code ? N : N - R; W(0, 'RIFF'); o.setUint32(4, 36 + M * 4, true); W(8, 'WAVEfmt '); o.setUint32(16, 16, true); o.setUint16(20, 1, true); o.setUint16(22, 2, true); o.setUint32(24, R, true); o.setUint32(28, R * 4, true); o.setUint16(32, 4, true); o.setUint16(34, 16, true); W(36, 'data'); o.setUint32(40, M * 4, true); let pk = 0; for (let i = 0; i < M; i++) { o.setInt16(44 + i * 4, Math.max(-1, Math.min(1, l[i])) * 32767, true); o.setInt16(46 + i * 4, Math.max(-1, Math.min(1, r[i])) * 32767, true); }
    return b64(new Uint8Array(o.buffer, 0, 44 + M * 4));
  }, [len, code, far]));
  await b.close(); srv.close(); console.log('done');
})().catch(e => { console.error(e); process.exit(1); });
