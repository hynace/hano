// 게임 진행
{
const $ = i => document.getElementById(i), V = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z), pick = a => a[Math.random() * a.length | 0], R = Math.random;
const won = n => '₩' + n.toLocaleString('ko-KR');
const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
let touch = matchMedia('(pointer: coarse)').matches; document.body.classList.toggle('touch', touch);

const ren = new THREE.WebGLRenderer({ canvas: $('c'), antialias: true });
ren.setPixelRatio(Math.min(devicePixelRatio || 1, touch ? 1.5 : 1.75)); ren.shadowMap.enabled = true; ren.shadowMap.type = THREE.PCFSoftShadowMap;
const scene = new THREE.Scene(), cam = new THREE.PerspectiveCamera(72, 1, .08, 900);
const sun = new THREE.DirectionalLight('#fff', 1), amb = new THREE.HemisphereLight('#fff', '#fff', .6); scene.add(sun, sun.target, amb);
sun.castShadow = true; sun.shadow.mapSize.set(touch ? 1024 : 2048, touch ? 1024 : 2048); Object.assign(sun.shadow.camera, { left: -45, right: 45, top: 45, bottom: -45, near: 1, far: 160 }); sun.shadow.bias = -.0012; sun.shadow.normalBias = .04;
function fit() { const w = innerWidth, h = innerHeight; ren.setSize(w, h, false); cam.aspect = w / h; cam.updateProjectionMatrix(); } addEventListener('resize', fit); fit();

// 줄어드는 원
const wall = new THREE.Mesh(new THREE.CylinderGeometry(1, 1, 90, 64, 1, true), new THREE.MeshBasicMaterial({ color: '#4aa3d8', transparent: true, opacity: .24, side: 2, depthWrite: false, fog: false })); scene.add(wall);
// 입자: 깃털, 연기, 먼지
const PN = 700, parts = [], pm = new THREE.InstancedMesh(flat(new THREE.OctahedronGeometry(1, 0)), new THREE.MeshLambertMaterial({ color: '#fff' }), PN); pm.frustumCulled = false; scene.add(pm);
const od = new THREE.Object3D(), tc = new THREE.Color(); let pi = 0;
for (let i = 0; i < PN; i++) { parts.push({ t: 0 }); od.scale.setScalar(0); od.updateMatrix(); pm.setMatrixAt(i, od.matrix); pm.setColorAt(i, tc.set('#fff')); }
function puff(p, v, life, size, color, kind) { const q = parts[pi]; q.p = p.clone(); q.v = v; q.t = q.life = life; q.size = size; q.kind = kind; q.a = R() * 6; pm.setColorAt(pi, tc.set(color)); pm.instanceColor.needsUpdate = true; pi = (pi + 1) % PN; }
const feathers = (p, n) => { for (let i = 0; i < n; i++) puff(V(p.x + R() * .6 - .3, p.y + .3 + R() * 1.3, p.z + R() * .6 - .3), V(R() * 4 - 2, 1.5 + R() * 3, R() * 4 - 2), 2.5 + R() * 2.5, .1 + R() * .08, R() < .85 ? '#ffffff' : '#f3d9c4', 'f'); };
const dust = (p, c, n = 5) => { for (let i = 0; i < n; i++) puff(p, V(R() * 3 - 1.5, R() * 3, R() * 3 - 1.5), .5, .06, c, 'd'); };
function stepParts(dt) {
  for (let i = 0; i < PN; i++) { const q = parts[i]; if (q.t <= 0) continue; q.t -= dt; const k = Math.max(0, q.t / q.life);
    if (q.kind === 'f') { q.v.multiplyScalar(1 - 1.8 * dt); q.v.y -= 1.9 * dt; q.p.x += Math.sin(q.a + q.t * 3) * dt * .6; const g = World.h(q.p.x, q.p.z) + .04; if (q.p.y < g) { q.p.y = g; q.v.set(0, 0, 0); } }
    else if (q.kind === 's') { q.v.x += .5 * dt; } else q.v.y -= 9 * dt;
    q.p.addScaledVector(q.v, dt); od.position.copy(q.p); const near = q.kind === 'f' ? smooth(.8, 3.5, q.p.distanceTo(cam.position)) : 1, s = near * (q.kind === 's' ? q.size * Math.sin(Math.min(1, (1 - k) * 1.1 + .1) * Math.PI) : q.size * Math.min(1, k * 4));
    q.kind === 'f' ? od.scale.set(s * .45, s * .2, s * 1.9) : od.scale.setScalar(s); od.rotation.set(q.a + q.t * (q.kind === 'f' ? 1.4 : .4), q.a * 2, q.t); od.updateMatrix(); pm.setMatrixAt(i, od.matrix); }
  pm.instanceMatrix.needsUpdate = true;
}
const tracers = Array.from({ length: 24 }, () => { const m = new THREE.Mesh(new THREE.BoxGeometry(.03, .03, 1), new THREE.MeshBasicMaterial({ color: '#fff3c4', fog: false })); m.visible = false; m.userData.t = 0; scene.add(m); return m; }); let ti = 0;
function tracer(a, b) { const m = tracers[ti++ % 24], d = a.distanceTo(b); m.position.copy(a).lerp(b, .5); m.lookAt(b); m.scale.z = Math.max(.1, d); m.visible = true; m.userData.t = .05; }
const flash = new THREE.PointLight('#ffd08a', 0, 9); scene.add(flash);

// 상태
const fresh = () => ({ ch: 0, money: 0, foe: 0, pal: 0, spared: 0, up: { dmg: 0, mag: 0, vest: 0, quiet: 0, shoes: 0, heal: 1 }, reserve: 60 });
let S = fresh(), mode = 'title', ch = CHAPTERS[0], P, npcs = [], flares = [], notes = [], tm = 0, zoneR = 200, lastCall = 0, last = null, dawn = 0, kills = 0, bumped = 0, noAmmo = 0;
const store = { get() { try { return JSON.parse(localStorage.getItem('sorry-save')); } catch (e) { return null; } }, set(v) { try { v ? localStorage.setItem('sorry-save', JSON.stringify(v)) : localStorage.removeItem('sorry-save'); } catch (e) {} } };
const key = {}, inp = { mx: 0, my: 0, fire: false, aim: false, jump: false };
const magSize = () => 30 + S.up.mag * 10;

function setLook(c) {
  document.body.classList.toggle('pale', !!c.survive);
  scene.fog = new THREE.Fog(c.sky[1], ...c.fog); scene.background = new THREE.Color(c.sky[1]); sun.color.set(c.sun); sun.intensity = c.light; amb.color.set('#ffffff'); amb.groundColor.set(c.ground[1]); amb.intensity = c.amb;
}
function clearNpcs() { npcs.forEach(n => { scene.remove(n.g); n.b && n.b.remove(); }); flares.forEach(f => scene.remove(f.m)); notes.forEach(n => scene.remove(n.m)); npcs = []; flares = []; notes = []; }
const CL = ['#7a8b6a', '#a8674a', '#4f6d7a', '#c9a35c', '#8a5a5f', '#5d6b52'], PT = ['#4a4c44', '#5f5140', '#39484d', '#6b6552'], HM = ['#4b5548', '#6e6a5a', '#38474b', '#8b7a55'], SK = ['#e8b98f', '#c98f66', '#f0cba6', '#99643f'];
function npc(kind, x, z, extra = {}) {
  const g = kind === 'last' ? person('#c8503c', '#39484d', '#f4efe6', '#e8b98f') : person(pick(CL), pick(PT), pick(HM), pick(SK));
  const n = { kind, g, p: V(x, World.h(x, z), z), yaw: R() * 6.28, st: 'idle', hp: 100, aware: 0, see: false, cd: R() * .3, t: 0, wait: R() * 3, home: [x, z], to: null, sp: 0, call: kind === 'foe', gift: kind === 'pal', ...extra };
  g.position.copy(n.p); scene.add(g); npcs.push(n); return n;
}
function dropPair(x, z, delay = 0) {
  Snd.plane(); const far = Math.hypot(x, z); if (far > 92) { x *= 92 / far; z *= 92 / far; }
  for (let i = 0; i < 2; i++) { const a = R() * 6.28, px = x + Math.cos(a) * (3 + i * 3), pz = z + Math.sin(a) * (3 + i * 3), n = npc('foe', px, pz, { st: 'drop', call: false }); n.p.y = World.h(px, pz) + 36 + i * 5 + delay * 7; n.chute = chute(n.g); n.g.position.copy(n.p); }
}
function begin(i) {
  S.ch = i; ch = CHAPTERS[i]; store.set(S); clearNpcs(); scene.add(World.build(ch)); setLook(ch); tm = 0; last = null; dawn = 0; noAmmo = 0; lastCall = 0; zoneR = ch.zone[0];
  if (P) scene.remove(P.g);
  const s = World.start; P = { g: person('#c8503c', '#39484d', '#f4efe6', '#e8b98f'), p: V(s.x, World.h(s.x, s.z), s.z), v: V(), yaw: 0, pitch: 0, hp: 100, mag: magSize(), reserve: Math.max(S.reserve, 60), cd: 0, rel: 0, crouch: false, ground: true, spread: 0, rec: 0, hurtT: 9, aimK: 0, dist: 3, heals: S.up.heal, h: 1.62, notes: 0 };
  holdGun(P.g, true); scene.add(P.g); P.run = { ...S, up: { ...S.up } };
  const used = [], spot = min => { for (let k = 0; k < 300; k++) { const a = R() * 6.28, d = Math.sqrt(R()) * (ch.survive ? 38 : 90), x = Math.cos(a) * d, z = Math.sin(a) * d; const q = V(x, World.h(x, z), z), o = q.clone(); World.push(q, .8); if (q.distanceTo(o) > .01 || Math.hypot(x - s.x, z - s.z) < min || used.some(u => Math.hypot(u[0] - x, u[1] - z) < (ch.survive ? 10 : 17) - k * .04)) continue; used.push([x, z]); return [x, z]; } return [0, -30]; };
  for (let k = 0; k < ch.foes; k++) npc('foe', ...spot(ch.survive ? 26 : 42));
  for (let k = 0; k < ch.pals; k++) npc('pal', ...spot(ch.survive ? 18 : 26));
  (ch.notes || []).forEach(([x, z]) => { const m = new THREE.Group(), pg = new THREE.Mesh(new THREE.BoxGeometry(.7, .95, .05), mat('#fffbe8')), bm = new THREE.Mesh(new THREE.CylinderGeometry(.16, .16, 40, 6), new THREE.MeshBasicMaterial({ color: '#fffbe8', transparent: true, opacity: .4, depthWrite: false })); bm.position.y = 20; m.add(pg, bm); m.position.set(x, World.h(x, z) + 1.3, z); scene.add(m); notes.push({ m, p: V(x, World.h(x, z), z) }); });
}
function show(id) { for (const k of ['title', 'card']) $(k).hidden = k !== id; const pl = !id; $('hud').hidden = !pl; $('pbtn').hidden = !pl; $('touch').hidden = !pl || !touch; if (!pl) { inp.fire = inp.aim = false; inp.mx = inp.my = 0; for (const k in key) key[k] = false; } }
function lock() { if (touch || document.pointerLockElement) return; try { const r = $('c').requestPointerLock(); r && r.catch && r.catch(() => {}); } catch (e) {} }
function unlock() { try { document.exitPointerLock && document.pointerLockElement && document.exitPointerLock(); } catch (e) {} }
function card(html, btns) { unlock(); show('card'); const c = $('cardin'); c.innerHTML = html + '<div class="row"></div>'; const r = c.querySelector(':scope > .row:last-child'); btns.forEach(([t, f, q], i) => { const b = document.createElement('button'); b.textContent = t; b.id = 'cb' + i; if (q) b.className = 'q'; b.onclick = () => { Snd.init(); Snd.click(); f(); }; r.append(b); if (!i) b.focus({ preventScroll: true }); }); $('card').scrollTop = 0; }
const play = () => { mode = 'play'; quietTill = performance.now() + 150; show(null); lock(); };
function intro(i) {
  begin(i); mode = 'card';
  card(`<small>${i + 1}장, ${ch.time}</small><h2>${ch.name}</h2>` + ch.card.map(t => `<p>${t}</p>`).join(''), [['눈을 뜬다', () => { play(); say(ch.goalText, 5); if (!i) setTimeout(() => mode === 'play' && S.ch === 0 && say(touch ? '앉으면 늦게 들킨다. 손을 드는 사람을 잘 볼 것.' : 'C로 앉으면 늦게 들킨다. 손을 드는 사람을 잘 볼 것.', 6), 5500); }]]);
}
function shop(next) {
  mode = 'shop'; store.set({ ...S, ch: next });
  const draw = () => {
    card(`<small>자판기만 불이 켜져 있다</small><h2>${won(S.money)}</h2>${next === 2 ? '<p>라디오가 말한다. "다음엔 뱃삯이 필요할 거야."</p>' : ''}<div class="shop">` + SHOP.map(i => `<button data-i="${i.id}" ${S.money < i.cost || S.up[i.id] >= i.max ? 'disabled' : ''}>${i.name}<span>${i.desc}</span><i>${S.up[i.id] >= i.max ? '다 샀다' : won(i.cost)}${S.up[i.id] ? ' · ' + S.up[i.id] + '개 있음' : ''}</i></button>`).join('') + '</div>', [['다음 꿈으로', () => intro(next)]]);
    document.querySelectorAll('[data-i]').forEach(b => b.onclick = () => { const i = SHOP.find(q => q.id === b.dataset.i); S.money -= i.cost; S.up[i.id]++; store.set({ ...S, ch: next }); Snd.gift(); draw(); });
  }; draw();
}
function pause() { if (mode !== 'play') return; mode = 'pause'; card('<h2>뒤척이는 중</h2><p>꿈은 잠시 멈춰 있다.</p>', [['계속 꾸기', play], ['이 장 다시', () => { S = P.run; intro(S.ch); }, 1], [Snd.on ? '소리 끄기' : '소리 켜기', () => { Snd.toggle(); mode = 'play'; pause(); }, 1]]); }
function die() { mode = 'dead'; Snd.tone(300, 60, 1.4, .3); feathers(P.p, 60); P.g.visible = false; const run = P.run; setTimeout(() => card('<h2>꿈에서는 죽지 않는다</h2><p>베개를 뒤집고 다시 눈을 감는다. 이 장의 처음으로 돌아간다.</p>', [['다시 잠든다', () => { S = run; intro(S.ch); }]]), 1500); }
function clearCh() {
  const fr = npcs.filter(n => n.st === 'follow').length; S.spared += fr; S.reserve = P.reserve; S.up.heal = P.heals;
  if (fr) { mode = 'card'; card(`<h2>${fr}명이 배웅했다</h2><p>"먼저 가. 우리는 여기까지야." 다들 손을 흔들었다. 이번에는 확실히, 흔드는 쪽이었다.</p>`, [['돌아보지 않고 간다', () => shop(S.ch + 1)]]); } else shop(S.ch + 1);
}
function finish(shot) {
  mode = 'end'; store.set(null); const e = endingFor(S, shot); Snd.gift(); if (!shot) $('sorry').style.opacity = 0;
  setTimeout(() => card(`<h2>${e.t}</h2>` + e.p.map(t => `<p>${t}</p>`).join('') + `<div class="tally"><span>신호탄을 던지던 사람</span><b>${S.foe}명, ${won(S.foe * 100)}</b><span>손을 흔들던 사람</span><b>${S.pal}명, ${won(S.pal * 100)}</b><span>끝까지 같이 걸은 사람</span><b>${S.spared}명</b></div>`, [['다시 잠들기', () => { S = fresh(); intro(0); }]]), shot ? 1800 : 900);
}

let msgT = 0, sorryT = 0;
function say(t, s = 3) { $('msg').textContent = t; $('msg').style.opacity = 1; msgT = s; }
function sorry(t, g) { $('sorry').textContent = t; $('sorry').style.opacity = 1; $('gain').textContent = g; $('gain').style.opacity = 1; sorryT = 2.2; }
function bubble(n, t, s = 2.6) { if (!n.b) { n.b = document.createElement('div'); n.b.className = 'bub'; $('bubs').append(n.b); } n.b.textContent = t; n.bt = s; }

// 쏘기
const o1 = V(), d1 = V(), tmp = V();
const fwd = (yaw, pitch, o = V()) => o.set(-Math.sin(yaw) * Math.cos(pitch), Math.sin(pitch), -Math.cos(yaw) * Math.cos(pitch));
function target(o, d, start) {
  let best = World.ray(o1.copy(o).addScaledVector(d, start), d, 220) + start, hit = null, head = false;
  for (const n of npcs) { if (n.st === 'dead') continue; const hd = raySphere(o, d, n.p.x, n.p.y + 1.66, n.p.z, .27), bd = rayCyl(o, d, n.p.x, n.p.z, .38, n.p.y, n.p.y + 1.48), t = Math.min(hd, bd); if (t > start && t < best) { best = t; hit = n; head = hd <= bd; } }
  return { t: best, n: hit, head };
}
function reload() { if (P.rel > 0 || P.mag >= magSize() || P.reserve <= 0) return; P.rel = 1.5; Snd.reload(); }
function heal() { if (P.heals < 1 || P.hp >= 100) return; P.heals--; P.hp = Math.min(100, P.hp + 50); Snd.gift(); }
function shoot() {
  if (P.rel > 0) return; if (P.mag < 1) { P.cd = .25; Snd.click(); reload(); return; }
  P.mag--; P.cd = .115; const sp = P.spread * (P.aimK > .5 ? .35 : 1) + (P.aimK > .5 ? .001 : .011), d = fwd(P.yaw + (R() - .5) * sp * 2, P.pitch + (R() - .5) * sp * 2, d1).clone();
  // 카메라 중심 방향이 곧 조준선
  const h = target(cam.position, d, P.dist * .9), end = cam.position.clone().addScaledVector(d, h.t), mz = P.p.clone().add(V(0, P.h - .25, 0)).addScaledVector(fwd(P.yaw, P.pitch, tmp), .9).add(V(Math.cos(P.yaw) * .25, 0, -Math.sin(P.yaw) * .25));
  P.spread = Math.min(.045, P.spread + .009); P.pitch = Math.min(1.2, P.pitch + .008); P.yaw += (R() - .5) * .007; tracer(mz, end); flash.position.copy(mz); flash.intensity = 2; Snd.shot(S.up.quiet);
  if (h.n) hurtNpc(h.n, (h.head ? 110 : 34) * (1 + S.up.dmg * .25), h.head, end); else if (h.t < 215) dust(end, '#e9dcc0');
  const hear = S.up.quiet ? 22 : 48;
  for (const n of npcs) if (n.st === 'idle' && n.p.distanceTo(P.p) < hear) { n.aware = Math.max(n.aware, .55); n.look = 3; }
}
function hurtNpc(n, d, head, at) {
  n.hp -= d; Snd.hit(head); $('x').lastElementChild.style.opacity = 1; bumped = .12; feathers(V(at.x, at.y - .8, at.z), 3);
  if (n.hp > 0) { if (n.kind === 'foe') { if (n.st === 'idle') { n.aware = 1; } } else { bubble(n, pick(SAY.palHurt)); if (n.st === 'idle') n.aware = 1; n.stop = 1.6; } return; }
  n.st = 'dead'; n.t = 0; if (n.b) n.bt = 0; if (n.hold) { n.hold = false; n.g.userData.flare.visible = false; say(SAY.dud, 2.6); }
  if (n.chute) { n.g.remove(n.chute); n.chute = null; }
  // 누구였든 똑같이 들어온다
  S.money += REWARD.money; P.reserve += REWARD.ammo; if (n.kind === 'foe') S.foe++; else if (n.kind === 'pal') S.pal++;
  sorry(SORRY[kills++ % SORRY.length], `+${won(REWARD.money)}   탄약 +${REWARD.ammo}`); Snd.kill(); feathers(n.p, 34);
  if (n.kind === 'last') finish(true);
}
function hurtMe(d, from) {
  if (mode !== 'play' || last) return; P.hp -= d * (1 - S.up.vest * .25); P.hurtT = 0; $('hurt').style.opacity = .85; Snd.hurt();
  if (from) { const a = Math.atan2(from.x - P.p.x, -(from.z - P.p.z)) + P.yaw; $('dir').style.transform = `rotate(${a}rad)`; $('dir').style.opacity = 1; }
  if (P.hp <= 0) die();
}

// 사람들
const eye = V(), me = V();
const turn = (n, yaw, dt, s = 7) => { let d = (yaw - n.yaw) % 6.2832; if (d > Math.PI) d -= 6.2832; if (d < -Math.PI) d += 6.2832; n.yaw += d * Math.min(1, dt * s); };
const yawTo = (a, b) => Math.atan2(a.x - b.x, a.z - b.z);
function walk(n, x, z, sp, dt) { const dx = x - n.p.x, dz = z - n.p.z, d = Math.hypot(dx, dz); if (d < .4) return true; n.p.x += dx / d * sp * dt; n.p.z += dz / d * sp * dt; const bx = n.p.x, bz = n.p.z; World.push(n.p, .4); if (Math.hypot(n.p.x - bx, n.p.z - bz) > .001) { const s = n.side || (n.side = R() < .5 ? 1 : -1); n.p.x += -dz / d * sp * dt * s; n.p.z += dx / d * sp * dt * s; World.push(n.p, .4); } n.p.y = World.groundAt(n.p.x, n.p.z, n.p.y); n.sp = sp; return false; }
function throwFlare(n) {
  n.hold = false; n.g.userData.flare.visible = false; Snd.flare(); const a = n.p.clone().add(V(0, 2.1, 0)), k = 9 / Math.max(9, n.p.distanceTo(P.p)), b = n.p.clone().lerp(P.p, Math.min(.6, k)); b.x += R() * 6 - 3; b.z += R() * 6 - 3; b.y = World.h(b.x, b.z) + .1;
  const m = new THREE.Mesh(new THREE.CylinderGeometry(.09, .09, .45, 6), new THREE.MeshBasicMaterial({ color: '#ff3b2f' })); scene.add(m); flares.push({ m, a, b, t: 0, e: 0 });
}
function stepFlares(dt) {
  for (const f of flares) { f.t += dt; const k = Math.min(1, f.t / 1.2); f.m.position.lerpVectors(f.a, f.b, k); f.m.position.y += Math.sin(k * Math.PI) * 6; if (k < 1) f.m.rotation.x += dt * 14;
    f.e -= dt; if (f.e < 0 && f.t < 9) { f.e = k < 1 ? .035 : .07; puff(f.m.position.clone(), V(R() * .8 - .4, k < 1 ? .3 : 3 + R(), R() * .8 - .4), k < 1 ? .7 : 2.8, k < 1 ? .16 : .55 + R() * .4, pick(['#e2402f', '#ef6a4c', '#c8321f']), 's'); }
    if (k >= 1 && !f.done && f.t > 2) { f.done = true; if (!last && mode === 'play') { dropPair(f.b.x, f.b.z); say('비행기 소리. 두 명이 내려온다.', 2.6); } } }
  flares = flares.filter(f => f.t < 9 || (scene.remove(f.m), false));
}
function stepNpc(n, dt) {
  const g = n.g; n.t += dt; n.sp = 0; let act = '';
  if (n.st === 'dead') { g.rotation.x = Math.min(1.5, g.rotation.x + dt * 5); g.position.y = n.p.y = Math.max(World.h(n.p.x, n.p.z), n.p.y - 12 * dt); if (n.t > .9) { const s = Math.max(0, 1 - (n.t - .9) * 2.4); g.scale.setScalar(s); if (!s) { feathers(n.p, 16); scene.remove(g); n.b && n.b.remove(); n.gone = true; } } return; }
  const d = n.p.distanceTo(P.p), toMe = yawTo(n.p, P.p);
  eye.copy(n.p); eye.y += 1.6; me.copy(P.p); me.y += P.h - .2;
  if ((n.cd -= dt) < 0) { n.cd = .2; const range = P.crouch ? 23 : P.sprint ? 50 : 40, f = -Math.sin(n.yaw) * (P.p.x - n.p.x) - Math.cos(n.yaw) * (P.p.z - n.p.z); n.los = d < 90 && World.sees(eye, me); n.see = n.los && d < range && (f > d * .25 || d < 5); }
  if (n.st === 'drop') { n.p.y -= 7 * dt; act = 'hang'; turn(n, toMe, dt, 2); if (n.chute) n.chute.rotation.z = Math.sin(n.t * 1.7) * .07; const y = World.groundAt(n.p.x, n.p.z, n.p.y); if (n.p.y <= y) { n.p.y = y; n.st = 'fight'; n.t = 0; World.push(n.p, .4); g.remove(n.chute); n.chute = null; holdGun(g, true); dust(n.p, '#e9dcc0', 8); } }
  else if (n.st === 'idle') {
    if (n.aware < 1) n.aware = clamp(n.aware + (n.see ? dt / (.35 + d / 26) : -dt * .12), 0, 1.01); if (n.look > 0) { n.look -= dt; turn(n, toMe, dt, 4); }
    else if (n.see) turn(n, toMe, dt, 3);
    else if (n.wait > 0) n.wait -= dt; else { if (!n.to) { const a = R() * 6.28, q = 5 + R() * 12; n.to = [n.home[0] + Math.cos(a) * q, n.home[1] + Math.sin(a) * q]; n.tw = 9; } turn(n, yawTo(n.p, { x: n.to[0], z: n.to[1] }), dt); if (walk(n, n.to[0], n.to[1], 1.5, dt) || (n.tw -= dt) < 0) { n.to = null; n.wait = 1 + R() * 4; } }
    if (n.aware > .3 && n.see && !(n.bt > 0)) bubble(n, '?', .4);
    if (n.aware >= 1) { n.t = 0; if (n.kind === 'foe') { n.st = 'wind'; bubble(n, pick(SAY.foeSee), 1.8); n.hold = n.call; g.userData.flare.visible = n.call; } else { n.st = 'come'; bubble(n, pick(SAY.palSee), 2.4); } }
  } else if (n.st === 'wind') {   // 손을 든다: 던지는 쪽
    act = 'wind'; turn(n, toMe, dt); if (n.t > 1.25) { if (n.hold) throwFlare(n); n.st = 'fight'; n.t = 0; holdGun(g, true); }
  } else if (n.st === 'come') {   // 손을 든다: 흔드는 쪽
    turn(n, toMe, dt); if (n.stop > 0) n.stop -= dt; else if (n.t < 2.2) act = 'wave'; else { walk(n, P.p.x, P.p.z, d > 12 ? 4 : 2.8, dt); if (d > 14 && n.t % 6 < 2) act = 'wave'; }
    if (d < 2.6) { n.st = 'follow'; n.t = 0; n.off = [R() * 5 - 2.5, 2 + R() * 2.5]; if (n.gift) { n.gift = false; P.heals++; bubble(n, pick(SAY.palNear), 3.6); say('붕대를 받았다.', 2.4); Snd.gift(); } }
  } else if (n.st === 'follow') {
    const x = P.p.x + Math.cos(P.yaw) * n.off[0] + Math.sin(P.yaw) * n.off[1], z = P.p.z - Math.sin(P.yaw) * n.off[0] + Math.cos(P.yaw) * n.off[1], q = Math.hypot(x - n.p.x, z - n.p.z);
    if (n.stop > 0) { n.stop -= dt; turn(n, toMe, dt); } else if (q > 1.2) { turn(n, yawTo(n.p, { x, z }), dt); walk(n, x, z, q > 9 ? 7 : q > 3 ? 4.6 : 2.4, dt); } else turn(n, toMe, dt, 3);
    if (n.t > 14 + n.off[1] * 4) { n.t = 0; if (d < 12) bubble(n, pick(SAY.palWalk), 3); }
  } else if (n.st === 'fight') {
    act = 'aim'; turn(n, toMe, dt); if (n.los) n.lost = 0; else n.lost = (n.lost || 0) + dt;
    if (n.lost > 1.5 || d > 34) walk(n, P.p.x, P.p.z, 3.6, dt); else { if ((n.str = (n.str || 0) - dt) < 0) { n.str = .8 + R() * 1.6; n.sd = pick([-1, 0, 1]); } if (n.sd) walk(n, n.p.x + Math.cos(n.yaw) * n.sd * 3, n.p.z - Math.sin(n.yaw) * n.sd * 3, 2.2, dt); if (d < 9) walk(n, n.p.x * 2 - P.p.x, n.p.z * 2 - P.p.z, 1.8, dt); }
    n.fire = (n.fire ?? 1.1 + R() * .8) - dt;
    if (n.fire < 0 && n.los && !last) { n.burst = (n.burst ?? 3) - 1; n.fire = n.burst > 0 ? .15 : (n.burst = 3, 1.3 + R() * 1.3); const a = n.p.clone().add(V(-Math.sin(n.yaw) * .8, 1.4, -Math.cos(n.yaw) * .8)), pr = clamp(.62 - d / 85, .07, .55) * (P.crouch ? .65 : 1) * (P.sprint ? .6 : 1), ok = R() < pr, b = me.clone(); if (!ok) b.add(V(R() * 3 - 1.5, R() * 1.4, R() * 3 - 1.5)); tracer(a, b); Snd.far(d); if (ok) hurtMe(7, n.p); }
  } else if (n.st === 'last') {
    turn(n, toMe, dt); if (n.stop > 0) n.stop -= dt; else { if (d > 2.4) walk(n, P.p.x, P.p.z, 2.5, dt); if (d > 9 && n.t % 5 < 2.4) act = 'wave'; } if (d < 2.6 && mode === 'play') { bubble(n, '미안하다.', 9); finish(false); }
  }
  g.position.copy(n.p); g.rotation.y = n.yaw; pose(g, dt, n.sp, act);
}

// 나
function look(dx, dy) { const s = P.aimK > .5 ? .55 : 1; P.yaw -= dx * s; P.pitch = clamp(P.pitch - dy * s, -1.1, 1.2); }
function stepMe(dt) {
  let x = inp.mx + (key.KeyD || key.ArrowRight ? 1 : 0) - (key.KeyA || key.ArrowLeft ? 1 : 0), z = inp.my + (key.KeyS || key.ArrowDown ? 1 : 0) - (key.KeyW || key.ArrowUp ? 1 : 0); const l = Math.hypot(x, z); if (l > 1) { x /= l; z /= l; }
  const aim = inp.aim; P.sprint = (key.ShiftLeft || key.ShiftRight || (touch && inp.my < -.92)) && z < -.3 && !aim && !P.crouch && !inp.fire;
  const sp = (P.crouch ? 2.5 : P.sprint ? 7.4 : aim ? 3 : 4.8) * (S.up.shoes ? 1.12 : 1), c = Math.cos(P.yaw), s = Math.sin(P.yaw), k = 1 - Math.exp(-dt * (P.ground ? 12 : 3));
  P.v.x = lerp(P.v.x, (x * c + z * s) * sp, k); P.v.z = lerp(P.v.z, (-x * s + z * c) * sp, k);
  if (inp.jump && P.ground) { P.v.y = 6.3; P.ground = false; P.crouch = false; } inp.jump = false;
  P.v.y -= 17 * dt; P.p.x += P.v.x * dt; P.p.z += P.v.z * dt; P.p.y += P.v.y * dt; World.push(P.p, .38); const gy = World.groundAt(P.p.x, P.p.z, P.p.y + .3); if (P.p.y <= gy || (P.ground && P.p.y - gy < .35 && P.v.y <= 0)) { P.p.y = gy; P.v.y = 0; P.ground = true; } else P.ground = false;
  P.h = lerp(P.h, P.crouch ? 1.12 : 1.62, 1 - Math.exp(-dt * 12)); P.aimK = lerp(P.aimK, aim ? 1 : 0, 1 - Math.exp(-dt * 14));
  P.cd -= dt; P.spread = Math.max(Math.min(.03, l * .008 + (P.ground ? 0 : .03)), P.spread - dt * .07);
  if (P.rel > 0 && (P.rel -= dt) <= 0) { const n = Math.min(magSize() - P.mag, P.reserve); P.mag += n; P.reserve -= n; }
  if (inp.fire && P.cd <= 0) shoot(); if (mode !== 'play') return;
  P.hurtT += dt; if (P.hurtT > 6 && P.hp < 45) P.hp = Math.min(45, P.hp + 6 * dt);
  if (P.mag + P.reserve < 1) { if ((noAmmo += dt) > 4) { noAmmo = 0; P.reserve = 30; say('주머니에 탄창이 하나 더 있었다. 꿈이니까.', 3); } }
  const m = P.g; m.position.copy(P.p); m.rotation.y = P.yaw; const cr = (1.62 - P.h); m.userData.up.position.y = -cr; m.userData.up.rotation.x = -cr * .25; m.userData.rl.position.y = m.userData.ll.position.y = .82 - cr * .75; m.userData.rl.scale.y = m.userData.ll.scale.y = 1 - cr * .85;
  pose(m, dt, l > .1 ? Math.hypot(P.v.x, P.v.z) : 0, P.sprint || P.rel > 0 ? '' : 'aim', P.pitch); m.visible = P.dist > .7;
  if (touch && inp.fire) assist(dt);
}
function assist(dt) { let b = null, bd = .11; const f = fwd(P.yaw, P.pitch, V()); for (const n of npcs) { if (n.st === 'dead' || !n.los) continue; const t = n.p.clone().add(V(0, 1.2, 0)).sub(cam.position).normalize(), a = f.angleTo(t); if (a < bd) { bd = a; b = t; } } if (b) { let dy = Math.atan2(-b.x, -b.z) - P.yaw; dy = Math.atan2(Math.sin(dy), Math.cos(dy)); P.yaw += dy * dt * 5; P.pitch += (Math.asin(b.y) - P.pitch) * dt * 5; } }
function stepCam(dt) {
  const f = fwd(P.yaw, P.pitch, V()), a = P.aimK, piv = P.p.clone(); piv.y += P.h + .12; const side = V(Math.cos(P.yaw), 0, -Math.sin(P.yaw)), sd = Math.min(lerp(.68, .5, a), World.ray(piv, side, 1) - .15); piv.addScaledVector(side, sd);
  const want = lerp(cam.aspect < 1 ? 3.6 : 3.1, 1.35, a), d = Math.max(.25, World.ray(piv, f.clone().negate(), want + .3) - .3); P.dist = d < P.dist ? d : lerp(P.dist, d, 1 - Math.exp(-dt * 8)); cam.position.copy(piv).addScaledVector(f, -P.dist); const gy = World.h(cam.position.x, cam.position.z) + .2; if (cam.position.y < gy) cam.position.y = gy;
  cam.rotation.set(P.pitch, P.yaw, 0, 'YXZ'); const fov = lerp(cam.aspect < 1 ? 82 : 70, 42, a) + (P.sprint && !calm ? 5 : 0); if (Math.abs(cam.fov - fov) > .05) { cam.fov = lerp(cam.fov, fov, Math.min(1, dt * 12)); cam.updateProjectionMatrix(); }
}
function stepRules(dt) {
  tm += dt; const z = ch.zone; zoneR = lerp(z[0], z[1], Math.min(1, tm / z[2]));
  const out = Math.hypot(P.p.x - World.goal.x, P.p.z - World.goal.z) > zoneR; if (out && !last) { P.hp -= 3 * dt; P.hurtT = 0; $('hurt').style.opacity = .4; if (msgT <= 0) say('원 밖이다. 숨이 막힌다.', 1.5); if (P.hp <= 0) return die(); }
  const gd = Math.hypot(P.p.x - World.goal.x, P.p.z - World.goal.z), fr = npcs.filter(n => n.st === 'follow').length;
  notes = notes.filter(n => { n.m.rotation.y += dt; if (Math.hypot(n.p.x - P.p.x, n.p.z - P.p.z) > 2) return true; scene.remove(n.m); say(ch.noteLines[P.notes++], 6); Snd.gift(); return false; });
  if (ch.survive) {
    const left = ch.survive - tm;
    if (!last) {
      if (left > 6 && tm - lastCall > 17) { lastCall = tm; const a = R() * 6.28; dropPair(Math.cos(a) * 16, Math.sin(a) * 16); say('비행기 소리. 두 명이 내려온다.', 2.4); if (R() < .6) { const n = npc('pal', Math.cos(a + 2.5) * 34, Math.sin(a + 2.5) * 34); n.aware = 1; } }
      if (left <= 0) { S.spared += npcs.filter(n => n.st === 'follow').length; npcs.forEach(n => { if (n.st !== 'dead') { feathers(n.p, 24); scene.remove(n.g); n.b && n.b.remove(); n.gone = true; } }); flares.forEach(f => { f.done = true; }); const a = P.yaw; let x = P.p.x - Math.sin(a) * 34, zz = P.p.z - Math.cos(a) * 34; last = npc('last', x, zz, { st: 'last', call: false }); World.push(last.p, .5); say('조용해졌다. 저쪽에서 한 사람이 걸어온다.', 5); }
    }
  } else if (ch.fare) {
    const have = S.money + fr * ch.share;
    if (gd < 5) { if (have >= ch.fare) { const own = Math.max(0, ch.fare - fr * ch.share); S.money -= own; return clearCh(); } if (msgT <= 0) say(`뱃사공이 고개를 젓는다. ${won(ch.fare - have)} 모자라다.`, 2); }
    if (have < ch.fare && !npcs.some(n => n.kind === 'foe' && n.st !== 'dead' && (gd > 25 || n.p.distanceTo(P.p) < 45)) && tm - lastCall > 14) { lastCall = tm; dropPair(P.p.x + R() * 30 - 15, P.p.z + R() * 30 - 15); say('부르지도 않았는데 두 명이 내려온다.', 2.6); }
  } else if (gd < 3.4) { if (!notes.length) return clearCh(); if (msgT <= 0) say(`문이 열리지 않는다. 수첩이 ${notes.length}장 남았다.`, 2); }
}
const txt = (el, h) => { if (el._h !== h) { el._h = h; el.innerHTML = h; } };
function project(p, el, up, clampIt) { tmp.copy(p); tmp.y += up; const dz = tmp.clone().applyMatrix4(cam.matrixWorldInverse).z; tmp.project(cam); let x = tmp.x, y = tmp.y; if (dz > -.1) { if (!clampIt) { el.style.display = 'none'; return; } x = -x > 0 ? 1 : -1; y = 0; } if (clampIt) { x = clamp(x, -.88, .88); y = clamp(y, -.5, .66); } el.style.display = ''; el.style.transform = `translate(${(x * .5 + .5) * innerWidth}px,${(-y * .5 + .5) * innerHeight}px) translate(-50%,-100%)`; }
function hud(dt) {
  const fr = npcs.filter(n => n.st === 'follow').length, left = Math.max(0, Math.ceil((ch.survive || 0) - tm));
  txt($('obj'), ch.goalText + `<span>${ch.notes ? `수첩 ${P.notes} / ${ch.notes.length}` : ch.fare ? `모인 돈 ${won(S.money + fr * ch.share)}${fr ? ` (동행 ${fr}명이 ${won(ch.share)}씩 보탠다)` : ''}` : ch.survive ? (last ? '아침' : `아침까지 ${left}초`) : ''}${fr && !ch.fare ? ` 동행 ${fr}명` : ''}</span>`);
  txt($('cash'), won(S.money)); txt($('ammo'), `${P.mag} <small>${P.reserve}</small><span>${P.rel > 0 ? '장전 중' : '붕대 ' + P.heals}</span>`);
  $('hp').firstElementChild.style.transform = `scaleX(${clamp(P.hp / 100, 0, 1)})`; $('hp').firstElementChild.style.background = P.hp < 35 ? '#e2553f' : '';
  $('x').style.setProperty('--g', (4 + P.spread * 420 * (1 - P.aimK * .6)) + 'px');
  const fade = (id, r) => { const o = +$(id).style.opacity; if (o > 0) $(id).style.opacity = Math.max(0, o - dt * r); }; fade('hurt', 1.6); fade('dir', 1); if ((bumped -= dt) < 0) $('x').lastElementChild.style.opacity = 0;
  if ((msgT -= dt) < 0) $('msg').style.opacity = 0; if ((sorryT -= dt) < 0) { $('sorry').style.opacity = 0; $('gain').style.opacity = 0; }
  let gp = World.goal, up = 5; if (notes.length) { gp = notes.reduce((a, b) => a.p.distanceTo(P.p) < b.p.distanceTo(P.p) ? a : b).p; up = 2.6; } const gl = $('goal'); gl.hidden = !!ch.survive; if (!ch.survive) { txt(gl, (notes.length ? '수첩 ' : '') + Math.round(gp.distanceTo(P.p)) + 'm'); project(gp, gl, up, true); }
  for (const n of npcs) if (n.b) { n.bt -= dt; if (n.bt > 0 && !n.gone && n.p.distanceTo(P.p) < 60) project(n.p, n.b, 2.25); else n.b.style.display = 'none'; }
}

// 입력
addEventListener('keydown', e => { if (mode !== 'play') return; if (/^(Key[WASDRCHP]|Arrow|Space|Shift|Escape)/.test(e.code)) e.preventDefault(); key[e.code] = true; if (e.repeat) return; ({ Space: () => inp.jump = true, KeyC: () => P.crouch = !P.crouch, KeyR: reload, KeyH: heal, KeyP: pause, Escape: pause }[e.code] || (() => {}))(); });
addEventListener('keyup', e => { key[e.code] = false; }); addEventListener('blur', () => pause());
const cv = $('c'); let edge = 0, wasLocked = false, quietTill = 0;   // 포인터 잠금 직후의 튀는 이동값은 버린다
document.addEventListener('pointerlockchange', () => { const l = !!document.pointerLockElement; quietTill = performance.now() + 150; if (wasLocked && !l) pause(); wasLocked = l; });
cv.addEventListener('mousedown', e => { if (mode !== 'play' || touch) return; lock(); if (e.button === 0) inp.fire = true; if (e.button === 2) inp.aim = true; });
addEventListener('mouseup', e => { if (touch) return; if (e.button === 0) inp.fire = false; if (e.button === 2) inp.aim = false; }); addEventListener('contextmenu', e => e.preventDefault());
addEventListener('mousemove', e => { if (mode !== 'play' || touch || performance.now() < quietTill) return; if (Math.abs(e.movementX) < 200 && Math.abs(e.movementY) < 200) look(e.movementX * .0022, e.movementY * .0022); const u = e.clientX / innerWidth; edge = document.pointerLockElement ? 0 : u < .06 ? -1 : u > .94 ? 1 : 0; });
// 터치: 왼쪽은 이동, 오른쪽은 시점. 발사 버튼을 누른 채 밀어도 조준된다
let mvId = null, mv0 = null, lk = {};
addEventListener('touchstart', e => { if (!touch) { touch = true; document.body.classList.add('touch'); if (mode === 'play') show(null); } if (mode !== 'play') return; for (const t of e.changedTouches) { const id = t.target.id; if (t.target.closest && t.target.closest('#touch button') || id === 'pbtn') { if (id === 'tf') { inp.fire = true; lk[t.identifier] = [t.clientX, t.clientY, 1]; } continue; } if (t.clientX < innerWidth * .42 && mvId === null) { mvId = t.identifier; const b = $('stick').getBoundingClientRect(), cx = b.left + 62, cy = b.top + 62; mv0 = Math.hypot(t.clientX - cx, t.clientY - cy) < 90 ? [cx, cy] : [t.clientX, t.clientY]; } else lk[t.identifier] = [t.clientX, t.clientY]; } if (e.cancelable && !(e.target.closest && e.target.closest('button'))) e.preventDefault(); }, { passive: false });
addEventListener('touchmove', e => { if (mode !== 'play') return; e.preventDefault(); for (const t of e.changedTouches) { if (t.identifier === mvId) { let x = (t.clientX - mv0[0]) / 48, y = (t.clientY - mv0[1]) / 48; const l = Math.hypot(x, y); if (l > 1) { x /= l; y /= l; } inp.mx = x; inp.my = y; $('stick').firstElementChild.style.transform = `translate(${x * 40}px,${y * 40}px)`; } else if (lk[t.identifier]) { const q = lk[t.identifier]; look((t.clientX - q[0]) * .0062, (t.clientY - q[1]) * .005); q[0] = t.clientX; q[1] = t.clientY; } } }, { passive: false });
const tend = e => { for (const t of e.changedTouches) { if (t.identifier === mvId) { mvId = null; inp.mx = inp.my = 0; $('stick').firstElementChild.style.transform = ''; } else if (lk[t.identifier]) { if (lk[t.identifier][2]) inp.fire = false; delete lk[t.identifier]; } } }; addEventListener('touchend', tend); addEventListener('touchcancel', tend);
const tap = (id, f) => $(id).addEventListener('pointerdown', e => { if (mode === 'play') f(e.currentTarget); });
tap('ta', () => inp.aim = !inp.aim); tap('tr', () => reload()); tap('tj', () => inp.jump = true); tap('tc', () => P.crouch = !P.crouch); tap('th', () => heal());
$('pbtn').onclick = pause; $('go').onclick = () => { Snd.init(); S = fresh(); kills = 0; intro(0); }; $('cont').onclick = () => { Snd.init(); S = { ...fresh(), ...store.get() }; intro(S.ch); };
document.addEventListener('visibilitychange', () => document.hidden && pause());

// 첫 화면
const sv = store.get(); if (sv && sv.ch > 0) $('cont').hidden = false;
begin0(); function begin0() { scene.add(World.build(ch)); setLook(ch); for (let i = 0; i < 5; i++) { const x = -20 + i * 9, z = 58 - (i * 13) % 30, n = npc('foe', x, z, { st: 'show' }); n.p.y = 14 + (i * 11 % 17); n.chute = chute(n.g); } }
let pt = performance.now();
function step(dt) {
  if (mode === 'title') { tm += dt; const a = calm ? 0 : Math.sin(tm * .12) * .25; cam.position.set(3.2 + Math.sin(a) * 7.5, World.h(3.2, 90) + 2.3, 90 + Math.cos(a) * 7.5); cam.lookAt(1, World.h(3.2, 90) + 3.1, 78); for (const n of npcs) { n.p.y -= calm ? 0 : dt * 1.1; if (n.p.y < 4) n.p.y = 34; n.g.position.copy(n.p); n.g.rotation.y = 2.8 + Math.sin(tm * .4 + n.p.x) * .4; pose(n.g, dt, 0, 'hang'); } if (!calm && R() < dt * 5) puff(V(R() * 14 - 4, 12, 78 + R() * 12), V(0, -.3, 0), 9, .12, '#fff', 'f'); wall.visible = false; stepParts(dt); }
  else if (mode === 'play' || mode === 'dead' || mode === 'end') {
    if (mode === 'play') { if (edge) look(edge * dt * 1.6, 0); stepMe(dt); }
    for (const n of [...npcs]) if (!n.gone) stepNpc(n, dt); npcs = npcs.filter(n => !n.gone);
    stepFlares(dt); stepParts(dt); if (mode === 'play') stepRules(dt);
    if (last) { dawn = Math.min(1, dawn + dt * .06); scene.fog.far = lerp(ch.fog[1], 62, dawn); }
    stepCam(dt); cam.updateMatrixWorld(); if (mode === 'play') hud(dt);
    wall.visible = !last; wall.position.set(World.goal.x, 25, World.goal.z); wall.scale.set(zoneR, 1, zoneR);
  }
  for (const t of tracers) if (t.visible && (t.userData.t -= dt) < 0) t.visible = false; flash.intensity = Math.max(0, flash.intensity - dt * 30);
  const c = P && mode !== 'title' ? P.p : V(0, 3, 80); sun.target.position.copy(c); sun.position.set(c.x - 32, c.y + 46, c.z - (mode === 'title' ? 30 : 38)); World.dome.position.set(cam.position.x, 0, cam.position.z);
  $('ta').classList.toggle('on', inp.aim); if (P) $('tc').classList.toggle('on', P.crouch);
}
function loop(now) { const dt = Math.min(.05, (now - pt) / 1000); pt = now; step(dt); ren.render(scene, cam); requestAnimationFrame(loop); }
requestAnimationFrame(loop);
window.game = { get S() { return S; }, get P() { return P; }, get npcs() { return npcs; }, get mode() { return mode; }, get flares() { return flares; }, step, inp, intro, goto(x, z) { P.p.set(x, World.h(x, z), z); }, draw() { cam.updateMatrixWorld(); ren.render(scene, cam); } };
}
