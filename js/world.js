// 섬: 지형, 건물, 숲, 풀, 바다, 충돌과 광선 판정
const rnd = s => () => { s |= 0; s = s + 0x6D2B79F5 | 0; let t = Math.imul(s ^ s >>> 15, 1 | s); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
const clamp = (v, a, b) => Math.min(b, Math.max(a, v)), lerp = (a, b, t) => a + (b - a) * t;
const smooth = (a, b, x) => { x = clamp((x - a) / (b - a), 0, 1); return x * x * (3 - 2 * x); };
const V3 = (x = 0, y = 0, z = 0) => new THREE.Vector3(x, y, z);
function rayCyl(o, d, x, z, r, y0, y1) { const ox = o.x - x, oz = o.z - z, a = d.x * d.x + d.z * d.z, b = ox * d.x + oz * d.z, c = ox * ox + oz * oz - r * r, q = b * b - a * c; if (q < 0 || a < 1e-8) return Infinity; const t = (-b - Math.sqrt(q)) / a, y = o.y + d.y * t; return t > 0 && y >= y0 && y <= y1 ? t : Infinity; }
function raySphere(o, d, x, y, z, r) { const a = o.x - x, b = o.y - y, c = o.z - z, k = a * d.x + b * d.y + c * d.z, q = k * k - (a * a + b * b + c * c - r * r); if (q < 0) return Infinity; const t = -k - Math.sqrt(q); return t > 0 ? t : Infinity; }

const World = {
  RIM: 212, N: 160, SIZE: 600, CELL: 16,
  build(ch, low) {
    this.dispose(); const g = this.group = new THREE.Group(), r = rnd(ch.seed); this.ch = ch; this.low = low;
    this.solids = []; this.grid = new Map(); this.stamp = 0; this.loot = []; this.buck = {}; this.houses = []; this.doors = []; this.trees = [];
    this.goal = V3(ch.goal[0], 0, ch.goal[1]); this.start = V3(ch.start[0], 0, ch.start[1]);
    // 집터를 먼저 잡고 그 자리를 평평하게 만든다
    const pads = []; for (const [vx, vz, n] of ch.villages) for (let i = 0; i < n; i++) for (let k = 0; k < 60; k++) {
      const big = i === 2, two = !big && r() < .45, w = big ? 15 : 8.5 + r() * 2.5, d = big ? 10 : 7.5 + r() * 2, a = r() * 6.283, q = (n > 1 ? 9 + r() * 24 : 0), x = Math.round(vx + Math.cos(a) * q), z = Math.round(vz + Math.sin(a) * q);
      if (pads.some(p => Math.abs(p.x - x) < (p.w + w) / 2 + 4 && Math.abs(p.z - z) < (p.d + d) / 2 + 4) || (ch.notes || []).some(t => Math.abs(t[0] - x) < w / 2 + 2 && Math.abs(t[1] - z) < d / 2 + 2)) continue; pads.push({ x, z, w, d, big, two }); break;
    }
    const s = ch.seed, base = (x, z) => this.base(s, x, z);
    // 이웃한 집끼리는 높이 차이를 줄여 계단식 마을로 만든다
    const flat = [...pads, ...[ch.start, ...(ch.prop === 'boat' ? [] : [ch.goal]), ...(ch.notes || [])].map(([x, z]) => ({ x, z, w: 3, d: 3 }))];
    for (const p of flat) p.y = base(p.x, p.z); const gap = (p, q) => Math.hypot(Math.max(0, Math.abs(p.x - q.x) - (p.w + q.w) / 2), Math.max(0, Math.abs(p.z - q.z) - (p.d + q.d) / 2)); for (let k = 0; k < 60; k++) for (const p of flat) for (const q of flat) { const lim = Math.max(0, gap(p, q) - 7) * .45, e = p.y - q.y - lim; if (p !== q && e > 0) { p.y -= e / 2; q.y += e / 2; } }
    const road = [[ch.start[0], ch.start[1]], ...ch.villages.map(v => [v[0], v[1]]), ch.goal], N = this.N, C = this.SIZE / N; this.C = C; this.H = new Float32Array((N + 1) * (N + 1));
    this.roadD = (x, z) => { let m = 99; for (let i = 0; i < road.length - 1; i++) { const [ax, az] = road[i], [bx, bz] = road[i + 1], dx = bx - ax, dz = bz - az, t = clamp(((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz || 1), 0, 1), w = Math.sin(t * 9 + i) * 5 * Math.sin(t * 3.14); m = Math.min(m, Math.hypot(x - ax - dx * t + w, z - az - dz * t)); } return m; };
    for (let j = 0; j <= N; j++) for (let i = 0; i <= N; i++) { const x = i * C - this.SIZE / 2, z = j * C - this.SIZE / 2; let y = base(x, z); let top = 0, sw = 0, sy = 0; for (const p of flat) { const q = Math.hypot(Math.max(0, Math.abs(x - p.x) - p.w / 2 - 2), Math.max(0, Math.abs(z - p.z) - p.d / 2 - 2)), k = 1 - smooth(1.9, 15, q); if (k <= 0) continue; const u = k / (.0001 + Math.max(0, q - 1.9) ** 2); top = Math.max(top, k); sw += u; sy += u * p.y; } if (sw) y = lerp(y, sy / sw, top); this.H[j * (N + 1) + i] = y; }
    this.goal.y = this.h(this.goal.x, this.goal.z);
    this.sky(ch, g); this.ground(ch, g, pads); this.water(ch, g);
    for (const p of pads) this.house(p, r);
    this.scatter(ch, g, r, pads); this[ch.prop](this.goal.x, this.goal.z); if (ch.bed) this.bed(this.start.x + 3, this.start.z + 1.5);
    this.flush(g); this.grassInit(ch, g); this.drawMap(pads); return g;
  },
  // 큰 산과 골짜기, 능선, 잔언덕을 겹친다. 낮은 곳은 바닥이 납작해지지 않게 완만히 누른다
  base(s, x, z) { let b = 13 + 12 * Math.sin(x * .017 + s) * Math.cos(z * .015 + s * .5) + 6.5 * Math.sin(x * .034 + z * .027 + s) + 7 * (.5 - Math.abs(Math.sin(x * .031 - z * .026 + s * 1.7))) + 1.6 * Math.sin(x * .08 + s) * Math.sin(z * .07 + s) + .5 * Math.sin(x * .11 + s) * Math.sin(z * .09); if (b < 5) b = 1.6 + 3.4 * Math.exp((b - 5) / 3.4); return lerp(b, -7, smooth(182, 246, Math.hypot(x, z))); },
  dispose() { if (!this.group) return; this.group.parent && this.group.parent.remove(this.group); this.group.traverse(o => { if (o.geometry && !o.geometry.userData.keep) o.geometry.dispose(); if (o.material && o.material.userData.own) o.material.dispose(); }); this.group = null; },
  h(x, z) { const N = this.N, u = clamp((x + this.SIZE / 2) / this.C, 0, N - .001), v = clamp((z + this.SIZE / 2) / this.C, 0, N - .001), i = u | 0, j = v | 0, a = u - i, b = v - j, H = this.H, k = j * (N + 1) + i; const p = H[k], q = H[k + 1], s = H[k + N + 1], t = H[k + N + 2]; return a + b < 1 ? p + (q - p) * a + (s - p) * b : t + (s - t) * (1 - a) + (q - t) * (1 - b); },

  sky(ch, g) {
    const m = this.dome = new THREE.Mesh(new THREE.SphereGeometry(1400, 40, 24), new THREE.MeshBasicMaterial({ map: TEX[ch.sky], side: THREE.BackSide, fog: false, depthWrite: false, toneMapped: false })); m.material.userData.own = 1; m.renderOrder = -5; g.add(m);
    const [u, v] = ch.sunUV, th = v * Math.PI, ph = u * Math.PI * 2; this.sunDir = V3(-Math.cos(ph) * Math.sin(th), Math.max(.42, Math.cos(th)), Math.sin(ph) * Math.sin(th)).normalize();
  },
  ground(ch, g, pads) {
    const N = this.N, geo = new THREE.PlaneGeometry(this.SIZE, this.SIZE, N, N); geo.rotateX(-Math.PI / 2); const p = geo.attributes.position, w = new Float32Array(p.count * 4), s = ch.seed;
    for (let i = 0; i < p.count; i++) { const x = p.getX(i), z = p.getZ(i), y = this.H[i]; p.setY(i, y); const sand = smooth(2.6, 1.2, y), d = Math.max(smooth(3.6, 1.2, this.roadD(x, z)), ...pads.map(q => smooth(3, 0, Math.hypot(Math.max(0, Math.abs(x - q.x) - q.w / 2), Math.max(0, Math.abs(z - q.z) - q.d / 2))) * .8)), ix = i % (N + 1), jz = i / (N + 1) | 0, sl = Math.hypot(this.H[i + (ix < N ? 1 : -1)] - y, this.H[i + (jz < N ? N + 1 : -N - 1)] - y) / this.C, dry = clamp((ch.dry || .15) + .55 * Math.sin(x * .045 + s) * Math.sin(z * .038 + s * 2), 0, 1); w[i * 4] = 1 - dry; w[i * 4 + 1] = dry; w[i * 4 + 2] = sand; w[i * 4 + 3] = Math.max(d, smooth(.5, .85, sl)) * (1 - sand); }
    geo.setAttribute('splat', new THREE.BufferAttribute(w, 4)); geo.computeVertexNormals(); this.W = w;
    const m = new THREE.MeshStandardMaterial({ roughness: 1, metalness: 0, color: ch.tint }); m.envMapIntensity = .55; m.userData.own = 1;
    m.onBeforeCompile = sh => {
      Object.assign(sh.uniforms, { tA: { value: TEX.green }, tB: { value: TEX.dry }, tC: { value: TEX.sand }, tD: { value: TEX.dirt }, tN: { value: TEX.green_n } });
      sh.vertexShader = sh.vertexShader.replace('#include <common>', '#include <common>\nattribute vec4 splat; varying vec4 vS; varying vec3 vW;').replace('#include <begin_vertex>', '#include <begin_vertex>\nvS=splat; vW=position;');
      sh.fragmentShader = sh.fragmentShader.replace('#include <common>', '#include <common>\nvarying vec4 vS; varying vec3 vW; uniform sampler2D tA,tB,tC,tD,tN;\nvec3 L(sampler2D t,vec2 u){vec3 a=texture2D(t,u).rgb,b=texture2D(t,u.yx*.19+.37).rgb;return pow(mix(a,b,.42),vec3(2.2));}')
        .replace('#include <map_fragment>', 'vec2 u=vW.xz*.3; float n=texture2D(tD,vW.xz*.021).r; vec3 k=mix(L(tA,u)*vec3(.58,.72,.4),L(tB,u)*vec3(.5,.52,.33),smoothstep(.35,.75,vS.y+(n-.5)*.9)); k=mix(k,L(tD,u*.8)*vec3(.62,.6,.6),smoothstep(.3,.7,vS.w+(n-.5)*.5)); k=mix(k,L(tC,u*.7)*1.05,smoothstep(.3,.7,vS.z+(n-.5)*.4)); k*=.78+.5*texture2D(tC,vW.xz*.008).r; diffuseColor.rgb*=k;')
        .replace('#include <normal_fragment_maps>', 'vec3 tn=texture2D(tN,vW.xz*.3).xyz*2.-1.; normal=normalize(normal+(viewMatrix*vec4(tn.x,0.,-tn.y,0.)).xyz*.55);');
    };
    const q = new THREE.Mesh(geo, m); q.receiveShadow = true; g.add(q);
  },
  water(ch, g) { const m = this.sea = new THREE.Mesh(new THREE.CircleGeometry(1390, 48), new THREE.MeshStandardMaterial({ color: new THREE.Color('#1d3a42').convertSRGBToLinear(), roughness: .16, metalness: .1, normalMap: TEX.wave, normalScale: new THREE.Vector2(.35, .35), envMapIntensity: 1 })); m.material.userData.own = 1; const uv = m.geometry.attributes.uv; for (let i = 0; i < uv.count; i++) uv.setXY(i, uv.getX(i) * 260, uv.getY(i) * 260); m.rotation.x = -Math.PI / 2; g.add(m); },

  // 재질별로 모아서 한 번에 그린다
  quad(mat, a, b, c, d, uv) { const k = this.buck[mat] || (this.buck[mat] = { p: [], n: [], u: [], i: [] }), n = b.clone().sub(a).cross(d.clone().sub(a)).normalize(), o = k.p.length / 3;[a, b, c, d].forEach((q, j) => { k.p.push(q.x, q.y, q.z); k.n.push(n.x, n.y, n.z); const e = 2.2; uv ? k.u.push(...uv[j]) : Math.abs(n.y) > .75 ? k.u.push(q.x / e, q.z / e) : Math.abs(n.x) > Math.abs(n.z) ? k.u.push(q.z / e, q.y / e) : k.u.push(q.x / e, q.y / e); }); k.i.push(o, o + 1, o + 2, o, o + 2, o + 3); },
  block(mat, x0, y0, z0, x1, y1, z1, solid = true) {
    const P = (x, y, z) => V3(x, y, z), q = (...v) => this.quad(mat, ...v);
    q(P(x1, y0, z1), P(x1, y0, z0), P(x1, y1, z0), P(x1, y1, z1)); q(P(x0, y0, z0), P(x0, y0, z1), P(x0, y1, z1), P(x0, y1, z0)); q(P(x0, y1, z1), P(x1, y1, z1), P(x1, y1, z0), P(x0, y1, z0)); q(P(x0, y0, z0), P(x1, y0, z0), P(x1, y0, z1), P(x0, y0, z1)); q(P(x0, y0, z1), P(x1, y0, z1), P(x1, y1, z1), P(x0, y1, z1)); q(P(x1, y0, z0), P(x0, y0, z0), P(x0, y1, z0), P(x1, y1, z0));
    if (solid) this.solid({ x0, y0, z0, x1, y1, z1, wood: mat === 'wood' });
  },
  flush(g) { for (const k in this.buck) { const b = this.buck[k], q = new THREE.BufferGeometry(); q.setAttribute('position', new THREE.Float32BufferAttribute(b.p, 3)); q.setAttribute('normal', new THREE.Float32BufferAttribute(b.n, 3)); q.setAttribute('uv', new THREE.Float32BufferAttribute(b.u, 2)); q.setIndex(b.i); const m = new THREE.Mesh(q, MAT[k]); m.castShadow = m.receiveShadow = true; g.add(m); } },
  solid(b) { if (b.r) { b.x0 = b.x - b.r; b.x1 = b.x + b.r; b.z0 = b.z - b.r; b.z1 = b.z + b.r; } b.st = 0; this.solids.push(b); const C = this.CELL; for (let i = Math.floor(b.x0 / C); i <= Math.floor(b.x1 / C); i++) for (let j = Math.floor(b.z0 / C); j <= Math.floor(b.z1 / C); j++) { const k = i * 1000 + j; this.grid.has(k) ? this.grid.get(k).push(b) : this.grid.set(k, [b]); } },
  near(x, z) { return this.grid.get(Math.floor(x / this.CELL) * 1000 + Math.floor(z / this.CELL)) || []; },
  wall(ax, c, s0, s1, y, H, mat, ops) {
    const T = .11, put = (a, b, lo, hi, m = mat) => { if (b - a < .02 || hi - lo < .02) return; ax ? this.block(m, a, y + lo, c - T, b, y + hi, c + T) : this.block(m, c - T, y + lo, a, c + T, y + hi, b); }; let u = s0;
    for (const o of ops.sort((p, q) => p.a - q.a)) { put(u, o.a, 0, H); put(o.a, o.b, 0, o.lo); put(o.a, o.b, o.hi, H); if (o.lo > 0) { const e = T + .05; ax ? this.block('wood', o.a - .05, y + o.lo - .02, c - e, o.b + .05, y + o.lo + .04, c + e, false) : this.block('wood', c - e, y + o.lo - .02, o.a - .05, c + e, y + o.lo + .04, o.b + .05, false); } u = o.b; } put(u, s1, 0, H);
  },
  house(p, r) {
    const { x, z, w, d, big, two } = p, y = p.y + .18, x0 = x - w / 2, x1 = x + w / 2, z0 = z - d / 2, z1 = z + d / 2, H = big ? 4.4 : 2.9, ext = big ? 'iron' : ['plaster', 'brick', 'plasterB', 'conc'][r() * 4 | 0]; this.houses.push(p);
    this.block('conc', x0 - .25, y - 1.6, z0 - .25, x1 + .25, y - .04, z1 + .25); this.block(big ? 'conc' : 'wood', x0, y - .04, z0, x1, y, z1);
    const win = (a, b, n) => { const o = []; for (let i = 0; i < n; i++) { const c = lerp(a, b, (i + .5) / n); o.push({ a: c - .55, b: c + .55, lo: 1, hi: 2.15 }); } return o; }, door = c => ({ a: c - (big ? 1.6 : .55), b: c + (big ? 1.6 : .55), lo: 0, hi: big ? 3.2 : 2.2 });
    const side = r() < .5, px = x0 + w * .6, d0 = lerp(x0, x1, .3 + r() * .4), dA = big ? x : Math.abs(d0 - px) < 1.15 ? px + (d0 < px ? -1.15 : 1.15) : d0, dB = big ? x + 1 : (px + x1) / 2;   // 문은 칸막이와 겹치지 않게
    this.doors.push([dA, y, z1]); if (big || side) this.doors.push([dB, y, z0]);
    for (let f = 0; f < (two ? 2 : 1); f++) {
      const Y = y + f * H; const fr = f ? win(x0, x1, 3) : big ? [door(x)] : [door(dA), ...win(x0, x1, 3).filter(o => Math.abs((o.a + o.b) / 2 - dA) > 1.3)], bk = f || !side && !big ? win(x0, x1, 2) : [door(dB), ...(big ? [] : win(x0, x1, 3).filter(o => Math.abs((o.a + o.b) / 2 - dB) > 1.3))];
      this.wall(1, z1, x0, x1, Y, H, ext, fr); this.wall(1, z0, x0, x1, Y, H, ext, bk); this.wall(0, x0, z0, z1, Y, H, ext, win(z0, z1, big ? 3 : 2)); this.wall(0, x1, z0, z1, Y, H, ext, win(z0, z1, big ? 3 : 2));
      if (!big) { if (!f) this.doors.push([px, y, z + .75, 1]); this.wall(0, px, z0, z1, Y, H, 'plaster', [{ a: z + .2, b: z + 1.3, lo: 0, hi: 2.2 }]); }
      for (let k = 0; k < (big ? 5 : 3); k++) { let lx = lerp(x0 + (two ? 1.75 : 1), x1 - 1, r()); if (!big && Math.abs(lx - px) < .5) lx = px + .6; this.loot.push([lx, Y, lerp(z0 + 1, z1 - 1, r())]); }
    }
    const top = y + H * (two ? 2 : 1);
    if (two) {   // 계단과 뚫린 2층 바닥
      const sx = x0 + .15, sw = 1.15, n = 10, len = 3.4, sz = z1 - .5 - len, Y = y + H; for (let i = 0; i < n; i++) this.block('wood', sx, y + (i ? i * H / n - .1 : 0), sz + len - (i + 1) * len / n, sx + sw, y + (i + 1) * H / n, sz + len - i * len / n); this.block('wood', x0, Y - .16, z0, x1, Y, sz); this.block('wood', sx + sw, Y - .16, sz, x1, Y, z1); this.block('wood', x0, Y - .16, sz + len, sx + sw, Y, z1);
    }
    if (big || (ext === 'conc')) { this.block(big ? 'iron' : 'conc', x0 - .3, top, z0 - .3, x1 + .3, top + .2, z1 + .3); if (!big) for (const [a, b, c, e] of [[x0 - .3, z0 - .3, x1 + .3, z0 - .1], [x0 - .3, z1 + .1, x1 + .3, z1 + .3], [x0 - .3, z0 - .3, x0 - .1, z1 + .3], [x1 + .1, z0 - .3, x1 + .3, z1 + .3]]) this.block('conc', a, top + .2, b, c, top + .75, e); }
    else {
      this.block('wood', x0, top, z0, x1, top + .1, z1); const e = .45, R = d * .33, P = (a, b, c) => V3(a, b, c), lip = top - .12, m = 'tile', L = Math.hypot(d / 2 + e, R), uv = [[0, 0], [(w + 2 * e) / 2, 0], [(w + 2 * e) / 2, L / 2], [0, L / 2]];
      this.quad(m, P(x0 - e, lip, z1 + e), P(x1 + e, lip, z1 + e), P(x1 + e, top + R, z), P(x0 - e, top + R, z), uv); this.quad(m, P(x1 + e, lip, z0 - e), P(x0 - e, lip, z0 - e), P(x0 - e, top + R, z), P(x1 + e, top + R, z), uv);
      for (const [a, s] of [[x1, 1], [x0, -1]]) { const A = P(a, top, z + s * d / 2), B = P(a, top, z - s * d / 2), T = P(a, top + R - .12, z); this.quad(ext, A, B, T, T.clone()); }
      this.block('conc', x0 + w * .25, top, z - .4, x0 + w * .25 + .7, top + R + .9, z + .3);
    }
  },
  inst(name, list, g) {
    if (!list.length) return; const src = MODEL[name], o = new THREE.Object3D(), M = new THREE.Matrix4();
    src.traverse(m => { if (!m.isMesh) return; const q = new THREE.InstancedMesh(m.geometry, m.material, list.length); m.geometry.userData.keep = 1; list.forEach((l, i) => { o.position.set(l.x, l.y, l.z); o.rotation.set(l.rx || 0, l.ry || 0, l.rz || 0); l.s && l.s.length ? o.scale.set(...l.s) : o.scale.setScalar(l.s || 1); o.updateMatrix(); q.setMatrixAt(i, M.multiplyMatrices(o.matrix, m.matrixWorld)); }); q.castShadow = q.receiveShadow = true; q.frustumCulled = false; g.add(q); });
  },
  scatter(ch, g, r, pads) {
    const keep = [[this.start.x, this.start.z, 7], [this.goal.x, this.goal.z, ch.prop === 'boat' ? 16 : 9], ...(ch.notes || []).map(n => [n[0], n[1], 3])], pd = (x, z) => Math.min(...pads.map(p => Math.hypot(Math.max(0, Math.abs(x - p.x) - p.w / 2), Math.max(0, Math.abs(z - p.z) - p.d / 2)))), used = [];
    const spot = (rad, min, max, off = 0, road = 3) => { for (let k = 0; k < 40; k++) { const a = r() * 6.283, d = min + Math.sqrt(r()) * (max - min), x = Math.cos(a) * d, z = Math.sin(a) * d; if (this.h(x, z) < 2.2 || pd(x, z) < rad + off || this.roadD(x, z) < road || keep.some(q => Math.hypot(q[0] - x, q[1] - z) < q[2] + rad) || used.some(q => Math.abs(q[0] - x) < rad + q[2] && Math.hypot(q[0] - x, q[1] - z) < rad + q[2])) continue; used.push([x, z, rad]); return [x, z]; } return null; };
    const L = { crate: [], milbox: [], woodbox: [], barrel: [], barrier: [], rock: [], jerry: [] }, box = (x, y, z, hx, hy, hz) => this.solid({ x0: x - hx, x1: x + hx, y0: y - .5, y1: y + hy, z0: z - hz, z1: z + hz });
    for (const p of pads) {   // 집 주변의 엄폐물
      for (let k = 0; k < 3; k++) { const s = r() * 4 | 0, u = r() - .5, x = p.x + (s < 2 ? u * p.w : (s === 2 ? 1 : -1) * (p.w / 2 + 1.5)), z = p.z + (s > 1 ? u * p.d : (s ? 1 : -1) * (p.d / 2 + 2.1)), y = this.h(x, z); if (keep.some(q => Math.hypot(q[0] - x, q[1] - z) < 3) || this.doors.some(q => Math.abs(q[0] - x) < 2.4 && Math.abs(q[2] - z) < 3.4) || pads.some(q => q !== p && Math.abs(q.x - x) < q.w / 2 + 1 && Math.abs(q.z - z) < q.d / 2 + 1)) continue; const t = r();
        if (t < .4) { L.barrel.push({ x, y, z, ry: r() * 6, s: 1.1 }); this.solid({ x, z, r: .32, y0: y, y1: y + .95 }); if (r() < .6) { L.barrel.push({ x: x + .7, y: this.h(x + .7, z + .2), z: z + .2, ry: r() * 6, s: 1.1 }); this.solid({ x: x + .7, z: z + .2, r: .32, y0: y, y1: y + .95 }); } }
        else if (t < .7) { const q = 1.5; L.woodbox.push({ x, y, z, s: q }); box(x, y, z, .4, .67, .87); if (r() < .7) { L.woodbox.push({ x: x + .02, y: y + .67, z: z + .1, s: q }); box(x, y + .67, z + .1, .4, .67, .87); } }
        else { L.milbox.push({ x, y, z, s: 1.3 }); box(x, y, z, .8, .58, .34); L.jerry.push({ x: x + 1.1, y: this.h(x + 1.1, z), z, ry: r() * 6 }); } }
    }
    const small = ch.survive, R = small ? 95 : 178;
    for (let i = 0; i < (small ? 14 : 34); i++) { const q = spot(2, small ? 10 : 0, small ? 60 : 170, 1, 0); if (!q || Math.hypot(this.h(q[0] + 2, q[1]) - this.h(q[0] - 2, q[1]), this.h(q[0], q[1] + 2) - this.h(q[0], q[1] - 2)) > 1.1) continue; const y = this.h(...q); if (r() < .55) for (let k = 0; k < 3; k++) { const x = q[0] + (k - 1) * 1.62, yy = this.h(x, q[1]); L.barrier.push({ x, y: yy - .06, z: q[1] }); box(x, yy, q[1], .8, 1.03, .24); } else { L.crate.push({ x: q[0] - .4, y: y - .02, z: q[1], s: 1.35 }); box(q[0] - .4, y, q[1] - .24, 1.23, .39, .66); L.woodbox.push({ x: q[0] + 1.5, y: this.h(q[0] + 1.5, q[1]), z: q[1], s: 1.7 }); box(q[0] + 1.5, y, q[1], .44, .76, .98); } }
    for (let i = 0; i < (small ? 22 : 70); i++) { const q = spot(2.4, small ? 8 : 0, R, 1); if (!q) continue; const s = 7 + r() * 9; L.rock.push({ x: q[0], y: this.h(...q) - .02 * s, z: q[1], ry: r() * 6.28, s: [s * (1 + r() * .5), s * (.9 + r() * .5), s] }); this.solid({ x: q[0], z: q[1], r: .115 * s, y0: this.h(...q) - 1, y1: this.h(...q) + .11 * s }); }
    for (const k in L) this.inst(k, L[k], g);
    // 숲
    const T = [[], []], nT = small ? 170 : this.low ? 420 : 640; for (let i = 0; i < nT; i++) { const q = spot(1.7, small ? 13 : 0, R + 10, 2.5, 4); if (!q) continue; const k = Math.sin(q[0] * .03 + ch.seed) + Math.sin(q[1] * .027) + r() * 1.2 - .3 > .2 ? 0 : 1; if (r() < .25 && Math.sin(q[0] * .05) * Math.sin(q[1] * .045) < 0) continue; const s = .8 + r() * .55; T[k].push([q[0], this.h(...q) - .1, q[1], s, r() * 6.28, r()]); this.solid({ x: q[0], z: q[1], r: (k ? .24 : .2) * s, y0: this.h(...q) - 1, y1: this.h(...q) + 6 * s, tree: 1 }); this.trees.push(q); }
    const bush = []; for (let i = 0; i < (small ? 40 : 150); i++) { const q = spot(.9, small ? 9 : 0, R, 1, 3); if (q) bush.push([q[0], this.h(...q) - .25, q[1], .7 + r() * .7, r() * 6, r()]); }
    const o = new THREE.Object3D(), c = new THREE.Color(), put = (geo, mat, list, dm) => { if (!list.length) return; const m = new THREE.InstancedMesh(geo, mat, list.length); list.forEach((t, i) => { o.position.set(t[0], t[1], t[2]); o.rotation.set(0, t[4], 0); o.scale.set(t[3], t[3], t[3]); o.updateMatrix(); m.setMatrixAt(i, o.matrix); dm && m.setColorAt(i, c.setHSL(.25 - t[5] * .05, .12, .62 + t[5] * .2)); }); m.castShadow = true; m.receiveShadow = !dm; m.frustumCulled = false; if (dm) m.customDepthMaterial = dm; g.add(m); };
    put(TREE.firTrunk, MAT.bark, T[0]); put(TREE.firLeaf, MAT.fir, T[0], MAT.firD); put(TREE.oakTrunk, MAT.bark, T[1]); put(TREE.oakLeaf, MAT.leaf, T[1], MAT.leafD); put(TREE.bush, MAT.leaf, bush, MAT.leafD); this.bushes = bush;
  },
  grassInit(ch, g) { const n = this.low ? 1800 : 9000; this.gm = new THREE.InstancedMesh(TREE.grass, MAT.grass, n); this.gm.receiveShadow = true; this.gm.frustumCulled = false; this.gm.setColorAt(0, new THREE.Color('#fff')); g.add(this.gm); this.gk = null; },
  // 카메라 주변에만 풀을 심는다. 칸이 바뀔 때만 다시 계산
  grass(p) {
    const C = 12, ci = Math.floor(p.x / C), cj = Math.floor(p.z / C), key = ci + ',' + cj; if (key === this.gk) return; this.gk = key;
    const R = 4, per = Math.floor(this.gm.instanceMatrix.count / 81), o = this._o || (this._o = new THREE.Object3D()), c = new THREE.Color(); let n = 0;
    for (let i = ci - R; i <= ci + R; i++) for (let j = cj - R; j <= cj + R; j++) { const r = rnd(i * 7919 + j * 104729), hs = this.near(i * C + 6, j * C + 6); for (let k = 0; k < per; k++) { const x = (i + r()) * C, z = (j + r()) * C, s = .55 + r() * .7, q = r(), y = this.h(x, z); if (y < 2.5 || this.roadD(x, z) < 2.4 || this.houses.some(p => Math.abs(x - p.x) < p.w / 2 + .6 && Math.abs(z - p.z) < p.d / 2 + .6)) continue; o.position.set(x, y - .04, z); o.rotation.set(0, q * 6.28, 0); o.scale.set(s, s * (.7 + q * .6), s); o.updateMatrix(); this.gm.setMatrixAt(n, o.matrix); this.gm.setColorAt(n++, c.set(this.ch.tint).multiplyScalar(.75 + q * .4)); } }
    this.gm.count = n; this.gm.instanceMatrix.needsUpdate = true; this.gm.instanceColor.needsUpdate = true;
  },
  bed(x, z) { const y = this.h(x, z), b = MODEL.bed.clone(); b.position.set(x, y, z); b.rotation.y = .3; b.scale.setScalar(1.1); this.group.add(b); this.solid({ x0: x - 1.05, x1: x + 1.05, z0: z - .5, z1: z + .5, y0: y - 1, y1: y + .5 }); },
  rod(mat, a, b, t) { const d = b.clone().sub(a), u = Math.abs(d.y) > .9 * d.length() ? V3(1, 0, 0) : V3(0, 1, 0), s = d.clone().cross(u).setLength(t), v = d.clone().cross(s).setLength(t), c = [s.clone().add(v), v.clone().sub(s), s.clone().add(v).negate(), s.clone().sub(v)]; for (let i = 0; i < 4; i++) { const p = c[i], q = c[(i + 1) % 4]; this.quad(mat, a.clone().add(q), a.clone().add(p), b.clone().add(p), b.clone().add(q)); } },
  tower(x, z) {
    const y = this.h(x, z), T = 34, c = (k, i) => { const w = lerp(2.3, .35, k); return V3(x + (i === 0 || i === 3 ? -w : w), y + k * T - .3, z + (i < 2 ? -w : w)); }; for (let s = 0; s < 11; s++) for (let i = 0; i < 4; i++) { const a = s / 11, b = (s + 1) / 11; this.rod('steel', c(a, i), c(b, i), .07); this.rod('steel', c(a, i), c(b, (i + 1) % 4), .035); this.rod('steel', c(b, i), c(b, (i + 1) % 4), .035); }
    for (let i = 0; i < 4; i++) { const q = c(0, i); this.solid({ x: q.x, z: q.z, r: .14, y0: y - 1, y1: y + 6 }); } this.rod('steel', V3(x, y + T, z), V3(x, y + T + 6, z), .05);
    const m = MODEL.milbox.clone(); m.position.set(x, y, z); m.scale.setScalar(1.3); this.group.add(m); this.solid({ x0: x - .8, x1: x + .8, z0: z - .34, z1: z + .34, y0: y, y1: y + .58 }); const r = MODEL.radio.clone(); r.position.set(x, y + .6, z); r.scale.setScalar(1.2); this.group.add(r);
  },
  door(x, z) { const y = this.h(x, z), b = (...a) => this.block('wood', ...a); b(x - .75, y - .4, z - .12, x - .55, y + 2.45, z + .12); b(x + .55, y - .4, z - .12, x + .75, y + 2.45, z + .12); b(x - .75, y + 2.25, z - .12, x + .75, y + 2.5, z + .12); const d = new THREE.Mesh(new THREE.BoxGeometry(1.08, 2.25, .06).translate(.54, 1.12, 0), MAT.wood); d.position.set(x - .54, y, z + .05); d.rotation.y = -1.9; d.castShadow = true; this.group.add(d); const l = new THREE.Mesh(new THREE.PlaneGeometry(1.1, 2.25), new THREE.MeshBasicMaterial({ color: '#fff8ea', side: 2, fog: false, toneMapped: false })); l.position.set(x, y + 1.12, z); this.group.add(l); },
  boat(x, z) {
    const y = Math.max(this.h(x, z), 1.1), b = (...a) => this.block('wood', ...a); for (let i = 0; i < 34; i++) b(x - 1.3, y - .1, z - i * .72 - .62, x + 1.3, y, z - i * .72, false); this.solid({ x0: x - 1.3, x1: x + 1.3, y0: y - .3, y1: y, z0: z - 25, z1: z, wood: 1 }); for (let i = 0; i < 6; i++) for (const s of [-1.25, 1.25]) this.block('bark', x + s - .12, -6, z - i * 4.4 - 1, x + s + .12, y + .9, z - i * 4.4 - .76);
    const g = new THREE.Group(), sh = new THREE.Shape(); sh.moveTo(-1.5, 3.8); sh.lineTo(1.5, 3.8); sh.quadraticCurveTo(1.7, -1, 0, -5); sh.quadraticCurveTo(-1.7, -1, -1.5, 3.8); const M = (geo, c, x, y, z, ro = .6) => { const m = new THREE.Mesh(geo, new THREE.MeshStandardMaterial({ color: new THREE.Color(c).convertSRGBToLinear(), roughness: ro })); m.position.set(x, y, z); m.castShadow = m.receiveShadow = true; g.add(m); return m; };
    M(new THREE.ExtrudeGeometry(sh, { depth: 1.3, bevelEnabled: true, bevelSize: .12, bevelThickness: .1, bevelSegments: 3, curveSegments: 14 }).rotateX(Math.PI / 2), '#cfd0c8', 0, 1.1, 0); M(new THREE.BoxGeometry(2, 1.7, 2.3), '#d9d7cc', 0, 2, 1.2); M(new THREE.BoxGeometry(2.04, .7, 1.7), '#161c20', 0, 2.35, 1.1, .15); M(new THREE.BoxGeometry(2.3, .1, 2.8), '#7c2f25', 0, 2.9, 1.2); M(new THREE.CylinderGeometry(.04, .05, 3, 8), '#666', 0, 4.3, 1.9); g.position.set(x + 3.3, -.15, z - 15); this.group.add(g); this.boatG = g;
  },
  drawMap(pads) {
    const S = 640, c = this.map = document.createElement('canvas'); c.width = c.height = S; const x = c.getContext('2d'), N = this.N, im = x.createImageData(N, N), k = S / this.SIZE, W = this.W; for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { const q = j * (N + 1) + i, y = this.H[q], sh = clamp((this.H[q + 1] - y) * 13 + (this.H[q + N + 1] - y) * 13, -34, 34) - clamp((y - 12) * 1.3, -14, 26), o = (j * N + i) * 4, w = y < .1 ? [52, 88, 104] : W[q * 4 + 2] > .5 ? [178, 164, 128] : W[q * 4 + 1] > .5 ? [142, 134, 92] : [98, 112, 70]; for (let b = 0; b < 3; b++) im.data[o + b] = w[b] - (y < .1 ? 0 : sh); im.data[o + 3] = 255; }
    const t = document.createElement('canvas'); t.width = t.height = N; t.getContext('2d').putImageData(im, 0, 0); x.drawImage(t, 0, 0, S, S); const m = v => (v + this.SIZE / 2) * k; x.fillStyle = '#c2ae83'; for (let a = -210; a < 210; a += 2) for (let b = -210; b < 210; b += 2) if (this.roadD(a, b) < 2.2 && this.h(a, b) > .5) x.fillRect(m(a), m(b), 2.4, 2.4);
    x.fillStyle = '#3d5233'; for (const q of this.trees) { x.beginPath(); x.arc(m(q[0]), m(q[1]), 2, 0, 7); x.fill(); } for (const p of pads) { x.fillStyle = '#e9e4d8'; x.fillRect(m(p.x - p.w / 2), m(p.z - p.d / 2), p.w * k, p.d * k); x.strokeStyle = '#4a463d'; x.strokeRect(m(p.x - p.w / 2), m(p.z - p.d / 2), p.w * k, p.d * k); }
  },
  groundAt(x, z, y) { let g = this.h(x, z); this.onWood = false; for (const b of this.near(x, z)) if (b.y1 > g && y >= b.y1 - .36 && (b.r ? Math.hypot(x - b.x, z - b.z) < b.r + .1 : x > b.x0 - .12 && x < b.x1 + .12 && z > b.z0 - .12 && z < b.z1 + .12)) { g = b.y1; this.onWood = !!b.wood; } return g; },
  push(p, r, hgt = 1.7) {
    for (let pass = 0; pass < 2; pass++) for (let i = -1; i <= 1; i += 2) for (let j = -1; j <= 1; j += 2) for (const b of this.near(p.x + i * r, p.z + j * r)) {
      if (p.y >= b.y1 - .36 || p.y + hgt <= b.y0) continue;
      if (b.r) { const dx = p.x - b.x, dz = p.z - b.z, d = Math.hypot(dx, dz), m = b.r + r; if (d < m && d > 0) { p.x += dx / d * (m - d); p.z += dz / d * (m - d); } }
      else { const cx = clamp(p.x, b.x0, b.x1), cz = clamp(p.z, b.z0, b.z1), dx = p.x - cx, dz = p.z - cz, d = Math.hypot(dx, dz); if (d >= r) continue; if (d > 1e-4) { p.x = cx + dx / d * r; p.z = cz + dz / d * r; } else { const l = p.x - b.x0, q = b.x1 - p.x, u = p.z - b.z0, v = b.z1 - p.z, m = Math.min(l, q, u, v); if (m === l) p.x = b.x0 - r; else if (m === q) p.x = b.x1 + r; else if (m === u) p.z = b.z0 - r; else p.z = b.z1 + r; } }
    }
    const d = Math.hypot(p.x, p.z); if (d > this.RIM) { p.x *= this.RIM / d; p.z *= this.RIM / d; }
  },
  // 막히는 거리. 없으면 max
  ray(o, d, max) {
    let best = max; const C = this.CELL, st = ++this.stamp; let i = Math.floor(o.x / C), j = Math.floor(o.z / C); const si = d.x > 0 ? 1 : -1, sj = d.z > 0 ? 1 : -1, tx = Math.abs(C / (d.x || 1e-9)), tz = Math.abs(C / (d.z || 1e-9)); let nx = ((i + (si > 0 ? 1 : 0)) * C - o.x) / (d.x || 1e-9 * si), nz = ((j + (sj > 0 ? 1 : 0)) * C - o.z) / (d.z || 1e-9 * sj), t = 0;
    for (let k = 0; k < 80 && t <= best; k++) {
      const cell = this.grid.get(i * 1000 + j); if (cell) for (const b of cell) { if (b.st === st) continue; b.st = st; if (b.r) { const q = rayCyl(o, d, b.x, b.z, b.r, b.y0, b.y1); if (q < best) best = q; continue; }
        let a = 0, z = best; const ax = 1 / (d.x || 1e-9), ay = 1 / (d.y || 1e-9), az = 1 / (d.z || 1e-9); let u = (b.x0 - o.x) * ax, v = (b.x1 - o.x) * ax; if (u > v) [u, v] = [v, u]; a = Math.max(a, u); z = Math.min(z, v); if (a > z) continue; u = (b.y0 - o.y) * ay; v = (b.y1 - o.y) * ay; if (u > v) [u, v] = [v, u]; a = Math.max(a, u); z = Math.min(z, v); if (a > z) continue; u = (b.z0 - o.z) * az; v = (b.z1 - o.z) * az; if (u > v) [u, v] = [v, u]; a = Math.max(a, u); z = Math.min(z, v); if (a <= z && a < best) best = a; }
      if (nx < nz) { t = nx; nx += tx; i += si; } else { t = nz; nz += tz; j += sj; }
    }
    for (let q = .4, s = 1; q < best; q += s, s = Math.min(3, s * 1.1)) if (o.y + d.y * q < this.h(o.x + d.x * q, o.z + d.z * q)) { best = Math.max(0, q - s * .5); break; }
    return best;
  },
  sees(a, b) { const d = V3().copy(b).sub(a), l = d.length(); return this.ray(a, d.multiplyScalar(1 / l), l) >= l - .35; }
};
