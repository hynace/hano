// 섬 만들기, 충돌, 광선 판정, 사람 모델
const rnd = s => () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const clamp = (v, a, b) => Math.min(b, Math.max(a, v)), lerp = (a, b, t) => a + (b - a) * t;
const smooth = (a, b, x) => { x = clamp((x - a) / (b - a), 0, 1); return x * x * (3 - 2 * x); };
const flat = g => { g = g.index ? g.toNonIndexed() : g; g.computeVertexNormals(); return g; };
const mats = {}, mat = c => mats[c] || (mats[c] = new THREE.MeshLambertMaterial({ color: c }));

const World = {
  RIM: 114,
  build(ch) {
    this.dispose();
    const g = this.group = new THREE.Group(), r = rnd(ch.seed);
    this.boxes = []; this.cyls = []; this.s = ch.seed; this.goal = new THREE.Vector3(ch.goal[0], 0, ch.goal[1]); this.goal.y = this.h(this.goal.x, this.goal.z);
    const start = ch.start || [0, 88]; this.start = new THREE.Vector3(start[0], 0, start[1]);

    // 하늘
    const top = new THREE.Color(ch.sky[0]), low = new THREE.Color(ch.sky[1]);
    const dome = new THREE.SphereGeometry(420, 24, 16), dc = [], dp = dome.attributes.position;
    for (let i = 0; i < dp.count; i++) { const c = low.clone().lerp(top, smooth(.02, .62, dp.getY(i) / 420)); dc.push(c.r, c.g, c.b); }
    dome.setAttribute('color', new THREE.Float32BufferAttribute(dc, 3));
    this.dome = new THREE.Mesh(dome, new THREE.MeshBasicMaterial({ vertexColors: true, side: THREE.BackSide, fog: false, depthWrite: false })); this.dome.renderOrder = -2; g.add(this.dome);
    const disc = new THREE.Mesh(new THREE.CircleGeometry(46, 40), new THREE.MeshBasicMaterial({ color: ch.disc, fog: false, depthWrite: false })); disc.position.set(-120, 78, -370); disc.lookAt(0, 0, 0); disc.renderOrder = -1; this.dome.add(disc);
    const cl = new THREE.InstancedMesh(flat(new THREE.IcosahedronGeometry(1, 1)), new THREE.MeshBasicMaterial({ color: low.clone().lerp(new THREE.Color('#fff'), .45), fog: false }), 48), m = new THREE.Matrix4();
    for (let i = 0; i < 48; i++) { const a = Math.floor(i / 4) / 12 * 6.28 + (i % 4) * .055, s = 9 + r() * 12; m.makeScale(s * 1.7, s * .38, s); m.setPosition(Math.cos(a) * 330, 62 + (Math.floor(i / 4) * 37 % 70) + r() * 5, Math.sin(a) * 330); cl.setMatrixAt(i, m); }
    this.dome.add(cl);

    // 땅과 바다
    const tg = new THREE.PlaneGeometry(280, 280, 100, 100); tg.rotateX(-Math.PI / 2);
    const tp = tg.attributes.position; for (let i = 0; i < tp.count; i++) tp.setY(i, this.h(tp.getX(i), tp.getZ(i)));
    const t2 = flat(tg), p2 = t2.attributes.position, a = new THREE.Color(ch.ground[0]), b = new THREE.Color(ch.ground[1]), col = [];
    for (let i = 0; i < p2.count; i += 3) { const y = (p2.getY(i) + p2.getY(i + 1) + p2.getY(i + 2)) / 3; const c = b.clone().lerp(a, clamp(smooth(.6, 2.6, y) * .85 + r() * .15, 0, 1)); for (let k = 0; k < 3; k++) col.push(c.r, c.g, c.b); }
    t2.setAttribute('color', new THREE.Float32BufferAttribute(col, 3));
    const ground = new THREE.Mesh(t2, new THREE.MeshLambertMaterial({ vertexColors: true })); ground.receiveShadow = true; g.add(ground);
    const sea = new THREE.Mesh(new THREE.CircleGeometry(430, 40), new THREE.MeshLambertMaterial({ color: ch.sea })); sea.rotation.x = -Math.PI / 2; g.add(sea);

    // 배치
    const keep = [[start[0], start[1], 11], [ch.goal[0], ch.goal[1], 11], ...(ch.notes || []).map(n => [n[0], n[1], 6])], used = [...keep];
    const place = (rad, max, min = 0) => { for (let k = 0; k < 60; k++) { const an = r() * 6.283, d = min + Math.sqrt(r()) * (max - min), x = Math.cos(an) * d, z = Math.sin(an) * d; if (used.every(u => Math.hypot(u[0] - x, u[1] - z) > u[2] + rad)) { used.push([x, z, rad]); return [x, z]; } } return null; };
    const walls = ['#e8dcc4', '#d98b6a', '#7fa3a0', '#f0e9da'], roofs = ['#8c3f36', '#31525b', '#5a4a3f'];
    const few = ch.survive;
    for (let i = 0; i < (few ? 4 : 11); i++) { const q = place(9, 92, few ? 34 : 0); if (q) this.house(q[0], q[1], 6 + r() * 4, 3.4 + (r() < .3 ? 3 : 0), 6 + r() * 4, walls[i % 4], roofs[i % 3]); }
    for (let i = 0; i < (few ? 14 : 34); i++) { const q = place(2.6, few ? 45 : 98, few ? 9 : 0); if (!q) continue; const y = this.h(...q); if (i % 3) { const s = 1.1 + r() * .5; this.box(q[0], q[1], s, s, s, '#b98b52', y, 1); this.box(q[0] + s * 1.1, q[1] + .2, s * .8, s * .8, s * .8, '#a27643', y, 1); } else { const al = r() < .5; this.box(q[0], q[1], al ? 5 : .5, 1.25, al ? .5 : 5, '#c9bfa9', y, 1); } }

    const N = few ? 60 : 130, trunk = new THREE.InstancedMesh(flat(new THREE.CylinderGeometry(.16, .28, 3, 6)), mat('#5c4334'), N), leaf = new THREE.InstancedMesh(flat(new THREE.IcosahedronGeometry(1, 1)), mat(ch.leaf), N * 2);
    let n = 0; const o = new THREE.Object3D();
    for (let i = 0; i < N; i++) {
      const q = place(1.9, 106, few ? 14 : 0); if (!q) continue; const y = this.h(...q), s = .85 + r() * .7;
      o.position.set(q[0], y + 1.4 * s, q[1]); o.rotation.set(0, r() * 6, 0); o.scale.setScalar(s); o.updateMatrix(); trunk.setMatrixAt(n, o.matrix);
      for (let k = 0; k < 2; k++) { o.position.set(q[0] + (k ? .5 * s : 0), y + (3.3 + k * 1.1) * s, q[1] + (k ? .3 * s : 0)); o.scale.set((1.7 - k * .5) * s, (1.35 - k * .3) * s, (1.7 - k * .5) * s); o.updateMatrix(); leaf.setMatrixAt(n * 2 + k, o.matrix); }
      this.cyls.push({ x: q[0], z: q[1], r: .3 * s, y0: y - 1, y1: y + 4 * s }); n++;
    }
    trunk.count = n; leaf.count = n * 2; trunk.castShadow = leaf.castShadow = true; trunk.frustumCulled = leaf.frustumCulled = false; g.add(trunk, leaf);
    const gr = new THREE.InstancedMesh(flat(new THREE.ConeGeometry(.09, .55, 3)), mat(ch.ground[0]), 1400);
    for (let i = 0; i < 1400; i++) { const an = r() * 6.283, d = Math.sqrt(r()) * 102, x = Math.cos(an) * d, z = Math.sin(an) * d; o.position.set(x, this.h(x, z) + .2, z); o.rotation.set(r() * .5 - .25, r() * 6, r() * .5 - .25); o.scale.setScalar(.7 + r()); o.updateMatrix(); gr.setMatrixAt(i, o.matrix); }
    gr.frustumCulled = false; g.add(gr);

    this[ch.prop](this.goal.x, this.goal.z);
    if (ch.seed === 11) this.bed(3.2, 90, true);
    return g;
  },
  dispose() { if (this.group) { this.group.parent && this.group.parent.remove(this.group); this.group.traverse(o => { if (o.geometry) o.geometry.dispose(); }); } },
  h(x, z) {
    const s = this.s, b = 3.4 + 2 * Math.sin(x * .035 + s) * Math.cos(z * .031 + s * .5) + .9 * Math.sin(x * .07 + z * .055 + s);
    return lerp(Math.max(b, 1), -4, smooth(96, 128, Math.hypot(x, z)));
  },
  mesh(w, h, d, c, x, y, z, parent) { const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), mat(c)); m.position.set(x, y, z); m.castShadow = m.receiveShadow = true; (parent || this.group).add(m); return m; },
  box(x, z, w, h, d, c, y, sink = 0) { this.mesh(w, h + sink, d, c, x, y + (h - sink) / 2, z); this.boxes.push({ x, z, hx: w / 2, hz: d / 2, y0: y - sink, y1: y + h }); },
  house(x, z, w, h, d, c, rc) {
    const y = this.h(x, z); this.box(x, z, w, h, d, c, y, 3);
    const roof = new THREE.Mesh(flat(new THREE.ConeGeometry(.78, 1, 4).rotateY(Math.PI / 4)), mat(rc)); roof.scale.set(w, 2.2, d); roof.position.set(x, y + h + 1.1, z); roof.castShadow = true; this.group.add(roof);
    this.mesh(1.1, 2.1, .1, '#4b3a30', x, y + 1.05, z + d / 2 + .03);
    for (const s of [-1, 1]) for (let f = 0; f < h / 3 - .5; f++) { this.mesh(1, 1, .1, '#22383f', x + s * w * .32, y + 1.8 + f * 2.9, z + d / 2 + .03); this.mesh(.1, 1, 1.2, '#22383f', x + s * (w / 2 + .03), y + 1.8 + f * 2.9, z); this.mesh(1, 1, .1, '#22383f', x + s * w * .25, y + 1.8 + f * 2.9, z - d / 2 - .03); }
  },
  bed(x, z, solid) {
    const y = this.h(x, z), b = new THREE.Group(); b.position.set(x, y, z);
    this.mesh(1.7, .3, 2.6, '#7a5038', 0, .3, 0, b); this.mesh(1.6, .3, 2.5, '#f4efe6', 0, .58, 0, b); this.mesh(1.7, .22, 1.6, '#c8503c', 0, .7, .5, b); this.mesh(1.1, .22, .5, '#ffffff', 0, .82, -.9, b); this.mesh(1.7, 1.2, .14, '#7a5038', 0, .75, -1.33, b);
    this.group.add(b); if (solid) this.boxes.push({ x, z, hx: .85, hz: 1.35, y0: y - 1, y1: y + .75 }); return b;
  },
  tower(x, z) {
    const y = this.h(x, z);
    for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) { const l = this.mesh(.22, 15, .22, '#c8503c', x + a * 1.1, y + 7, z + b * 1.1); l.rotation.set(-b * .1, 0, a * .1); }
    for (let i = 1; i < 6; i++) this.mesh(2.9 - i * .4, .14, 2.9 - i * .4, i % 2 ? '#f4efe6' : '#c8503c', x, y + i * 2.5, z);
    this.mesh(.1, 4, .1, '#f4efe6', x, y + 16, z); this.mesh(.9, .55, .35, '#e0b04a', x, y + .4, z);
  },
  door(x, z) { const y = this.h(x, z); this.mesh(.25, 3.2, .3, '#f4efe6', x - .95, y + 1.4, z); this.mesh(.25, 3.2, .3, '#f4efe6', x + .95, y + 1.4, z); this.mesh(2.15, .25, .3, '#f4efe6', x, y + 3.05, z); const d = this.mesh(1.6, 2.9, .1, '#c8503c', x + .25, y + 1.5, z + .75); d.rotation.y = -1.1; const l = new THREE.Mesh(new THREE.PlaneGeometry(1.65, 2.9), new THREE.MeshBasicMaterial({ color: '#fffbe8', side: 2, fog: false })); l.position.set(x, y + 1.45, z); this.group.add(l); },
  boat(x, z) {
    const y = Math.max(this.h(x, z), .6); for (let i = 0; i < 14; i++) this.mesh(2.6, .15, 1, i % 2 ? '#8f6a48' : '#7f5c3d', x, y - .02, z - i * 1.08 - 2);
    const b = new THREE.Group(); b.position.set(x + 3.4, .3, z - 12); this.group.add(b); this.mesh(2.6, 1.1, 7, '#f4efe6', 0, .3, 0, b); this.mesh(2.7, .25, 7.1, '#c8503c', 0, .85, 0, b); this.mesh(1.8, 1.5, 2.2, '#f4efe6', 0, 1.7, .8, b); this.mesh(1.85, .5, 1.6, '#22383f', 0, 1.9, .8, b); this.mesh(.12, 4, .12, '#7a5038', 0, 3.4, -.8, b); this.mesh(.05, .7, 1.1, '#e0b04a', 0, 5, -.2, b);
    this.mesh(.18, 2.6, .18, '#7a5038', x - 1.6, y + 1.1, z); this.mesh(1.8, .8, .1, '#f4efe6', x - 1.6, y + 2.2, z + .1);
  },
  groundAt(x, z, y) { let g = this.h(x, z); for (const b of this.boxes) if (Math.abs(x - b.x) < b.hx + .2 && Math.abs(z - b.z) < b.hz + .2 && y >= b.y1 - .35 && b.y1 > g) g = b.y1; return g; },
  push(p, r) {
    for (const b of this.boxes) {
      if (p.y >= b.y1 - .35) continue; const dx = p.x - b.x, dz = p.z - b.z, ox = b.hx + r - Math.abs(dx), oz = b.hz + r - Math.abs(dz);
      if (ox > 0 && oz > 0) { if (ox < oz) p.x += dx < 0 ? -ox : ox; else p.z += dz < 0 ? -oz : oz; }
    }
    for (const c of this.cyls) { const dx = p.x - c.x, dz = p.z - c.z, d = Math.hypot(dx, dz), m = c.r + r; if (d < m && d > 0) { p.x += dx / d * (m - d); p.z += dz / d * (m - d); } }
    const d = Math.hypot(p.x, p.z); if (d > this.RIM) { p.x *= this.RIM / d; p.z *= this.RIM / d; }
  },
  // 막히는 거리. 없으면 max
  ray(o, d, max) {
    let best = max;
    for (const b of this.boxes) {
      let a = 0, z = best;
      for (const [p, v, lo, hi] of [[o.x, d.x, b.x - b.hx, b.x + b.hx], [o.y, d.y, b.y0, b.y1], [o.z, d.z, b.z - b.hz, b.z + b.hz]]) {
        if (Math.abs(v) < 1e-6) { if (p < lo || p > hi) { a = 1; z = 0; break; } } else { let t1 = (lo - p) / v, t2 = (hi - p) / v; if (t1 > t2) [t1, t2] = [t2, t1]; a = Math.max(a, t1); z = Math.min(z, t2); if (a > z) break; }
      }
      if (a <= z && a < best) best = a;
    }
    for (const c of this.cyls) { const t = rayCyl(o, d, c.x, c.z, c.r, c.y0, c.y1); if (t < best) best = t; }
    for (let t = .5; t < best; t += 1) if (o.y + d.y * t < this.h(o.x + d.x * t, o.z + d.z * t)) { best = t; break; }
    return best;
  },
  _d: null,
  sees(a, b) { const d = (this._d || (this._d = new THREE.Vector3())).copy(b).sub(a), l = d.length(); return this.ray(a, d.multiplyScalar(1 / l), l) >= l - .3; }
};
function rayCyl(o, d, x, z, r, y0, y1) {
  const ox = o.x - x, oz = o.z - z, a = d.x * d.x + d.z * d.z, b = ox * d.x + oz * d.z, c = ox * ox + oz * oz - r * r, q = b * b - a * c;
  if (q < 0 || a < 1e-8) return Infinity; const t = (-b - Math.sqrt(q)) / a, y = o.y + d.y * t; return t > 0 && y >= y0 && y <= y1 ? t : Infinity;
}
function raySphere(o, d, x, y, z, r) { const a = o.x - x, b = o.y - y, c = o.z - z, k = a * d.x + b * d.y + c * d.z, q = k * k - (a * a + b * b + c * c - r * r); if (q < 0) return Infinity; const t = -k - Math.sqrt(q); return t > 0 ? t : Infinity; }

// 사람. 적대적이든 친근하든 생김새로는 구분할 수 없다.
const G = {};
function person(top, pants, helmet, skin) {
  if (!G.head) {
    G.head = flat(new THREE.IcosahedronGeometry(.2, 1)); G.helm = new THREE.SphereGeometry(.245, 10, 6, 0, 6.3, 0, 1.75);
    G.body = flat(new THREE.CylinderGeometry(.29, .23, .66, 7)).scale(1, 1, .72); G.arm = new THREE.BoxGeometry(.14, .62, .15).translate(0, -.27, 0); G.hand = new THREE.BoxGeometry(.12, .13, .13).translate(0, -.63, 0);
    G.leg = new THREE.BoxGeometry(.18, .72, .2).translate(0, -.34, 0); G.boot = new THREE.BoxGeometry(.19, .15, .32).translate(0, -.75, -.05); G.pack = new THREE.BoxGeometry(.4, .5, .22);
    G.gun = new THREE.BoxGeometry(.07, .95, .1); G.mag = new THREE.BoxGeometry(.06, .1, .26); G.stock = new THREE.BoxGeometry(.06, .28, .16); G.flare = new THREE.CylinderGeometry(.06, .06, .34, 6); G.chute = flat(new THREE.SphereGeometry(2.3, 10, 5, 0, 6.3, 0, 1.35)).scale(1, .75, 1); G.cord = new THREE.CylinderGeometry(.012, .012, 3.2, 3);
  }
  const g = new THREE.Group(), add = (geo, c, x, y, z, p = g) => { const m = new THREE.Mesh(geo, mat(c)); m.position.set(x, y, z); m.castShadow = true; p.add(m); return m; };
  const piv = (x, y) => { const p = new THREE.Group(); p.position.set(x, y, 0); up.add(p); return p; };
  const up = new THREE.Group(); g.add(up);
  add(G.body, top, 0, 1.16, 0, up); add(G.head, skin, 0, 1.64, 0, up); add(G.helm, helmet, 0, 1.68, .01, up); add(G.pack, pants, 0, 1.2, .27, up); add(new THREE.BoxGeometry(.05, .04, .02), '#1c2224', -.075, 1.64, -.19, up); add(new THREE.BoxGeometry(.05, .04, .02), '#1c2224', .075, 1.64, -.19, up);
  const ra = piv(.34, 1.43), la = piv(-.34, 1.43), rl = new THREE.Group(), ll = new THREE.Group(); rl.position.set(.12, .82, 0); ll.position.set(-.12, .82, 0); g.add(rl, ll);
  for (const a of [ra, la]) { add(G.arm, top, 0, 0, 0, a); add(G.hand, skin, 0, 0, 0, a); }
  for (const l of [rl, ll]) { add(G.leg, pants, 0, 0, 0, l); add(G.boot, '#2c2a28', 0, 0, 0, l); }
  const gun = new THREE.Group(); add(G.gun, '#262b2d', 0, -.35, 0, gun); add(G.mag, '#3b4244', 0, -.2, .12, gun); add(G.stock, '#7a5038', 0, .18, .03, gun);
  const flareM = add(G.flare, '#ff3b2f', 0, -.72, 0, ra); flareM.rotation.x = 1.3; flareM.visible = false;
  g.userData = { up, ra, la, rl, ll, gun, flare: flareM, ph: Math.random() * 6 }; holdGun(g, false); return g;
}
function holdGun(g, on) { const u = g.userData; u.armed = on; if (on) { u.ra.add(u.gun); u.gun.position.set(0, -.5, -.05); u.gun.rotation.set(0, 0, 0); } else { u.up.add(u.gun); u.gun.position.set(.05, 1.25, .43); u.gun.rotation.set(0, 0, .6); } }
function chute(g) { const c = new THREE.Group(), cols = ['#c8503c', '#f4efe6', '#e0b04a', '#7fa3a0'], m = new THREE.Mesh(G.chute, new THREE.MeshLambertMaterial({ color: cols[Math.random() * 4 | 0], side: 2 })); m.position.y = 3.6; m.castShadow = true; c.add(m); for (let i = 0; i < 4; i++) { const a = i * 1.57 + .78, k = new THREE.Mesh(G.cord, mat('#f4efe6')); k.position.set(Math.cos(a) * .85, 2.7, Math.sin(a) * .85); k.rotation.set(Math.sin(a) * .5, 0, -Math.cos(a) * .5); c.add(k); } g.add(c); return c; }
function pose(g, dt, speed, mode, pitch = 0) {
  const u = g.userData, k = 1 - Math.exp(-dt * 14), to = (o, x, z = 0) => { o.rotation.x = lerp(o.rotation.x, x, k); o.rotation.z = lerp(o.rotation.z, z, k); };
  u.ph += dt * (2 + speed * 2.1); const s = Math.sin(u.ph) * Math.min(1, speed / 3) * .75;
  if (mode === 'hang') { to(u.ra, 2.9, .25); to(u.la, 2.9, -.25); to(u.rl, .35); to(u.ll, .1); return; }
  to(u.rl, s); to(u.ll, -s);
  if (mode === 'wave') { to(u.ra, 2.95, .15 + Math.sin(u.ph * 1.0 + performance.now() * .011) * .45); to(u.la, s * .7); }
  else if (mode === 'wind') { to(u.ra, 3.3, .15); to(u.la, .8); }
  else if (mode === 'aim') { to(u.ra, 1.5 + pitch, -.12); to(u.la, 1.35 + pitch, .5); }
  else if (u.armed) { to(u.ra, 1.05 + s * .15, -.3); to(u.la, 1.0 - s * .15, .55); }
  else { to(u.ra, -s * .7); to(u.la, s * .7); }
}
