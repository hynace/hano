// 사람 모델. 걷고 뛰는 동작에 총 자세를 손 위치 계산(IK)으로 얹는다
const TINT = {}, tp = V3(), ts = V3(), tq = new THREE.Quaternion(), tq2 = new THREE.Quaternion(), tq3 = new THREE.Quaternion(), UP = V3(0, 1, 0);
const wpos = (b, o) => o.setFromMatrixPosition(b.matrixWorld);
class Body {
  // who: 0은 나, 1~7은 섬에서 만나는 사람들
  constructor(who, rim = null) {
    const src = MODEL['p' + who]; this.root = new THREE.Group(); this.g = THREE.SkeletonUtils.clone(src); this.root.add(this.g); this.b = {}; this.who = who;
    this.g.traverse(o => { if (o.isBone) this.b[o.name.replace(/^mixamorig:?/, '')] = o; if (o.isMesh) { o.castShadow = o.receiveShadow = true; o.frustumCulled = false; } }); this.paint(rim);
    this.mix = new THREE.AnimationMixer(this.g); this.a = {}; for (const n of ['Idle', 'Walk', 'Run']) { const a = this.a[n] = this.mix.clipAction(THREE.AnimationClip.findByName(src.userData.clips, n)); a.play(); a.weight = n === 'Idle' ? 1 : 0; }
    this.mix.update(Math.random() * 2); this.k = 0; this.cr = 0; this.pr = 0; this.leg = 0; this.sp = 0; this.roll = 0; this.lean = 0; this.fall = 0; this.lod = Math.random() * 4 | 0; this.phase = 0; this.gun = null; this.kick = 0;
  }
  // 사람과 테두리 색이 같으면 재질을 함께 쓴다
  paint(rim) { let k = 0; this.g.traverse(o => { if (!o.isMesh) return; const id = this.who + '|' + k++ + '|' + rim; if (!TINT[id]) { const m = TINT[id] = (o.userData.m0 || o.material).clone(); m.side = m.alphaTest ? 2 : 0; if (rim && !m.alphaTest) this.rim(m, rim); } o.userData.m0 = o.userData.m0 || o.material; o.material = TINT[id]; }); }
  // 몸 가장자리를 밝혀서 풀숲이나 숲을 등져도 사람이 보이게 한다
  rim(m, hex) { const u = { value: LC(hex) }; m.onBeforeCompile = s => { s.uniforms.rimC = u; s.fragmentShader = s.fragmentShader.replace('#include <common>', '#include <common>\nuniform vec3 rimC;').replace('#include <emissivemap_fragment>', '#include <emissivemap_fragment>\ntotalEmissiveRadiance += rimC * (vUv.x > .6667 ? .3 : 1.) * (.05 + pow(1. - clamp(dot(normalize(vViewPosition), normal), 0., 1.), 2.2));'); }; }
  alert(hex) { this.paint(hex); }
  setGun(gun) { if (this.gun) this.root.remove(this.gun); this.gun = gun; if (gun) this.root.add(gun); }
  // 월드 축 기준으로 뼈를 돌린다
  rot(b, axis, a) { if (Math.abs(a) < 1e-4) return; b.parent.matrixWorld.decompose(tp, tq, ts); tq2.setFromAxisAngle(axis, a); tq3.copy(tq).invert().multiply(tq2).multiply(tq); b.quaternion.premultiply(tq3); b.updateMatrixWorld(true); }
  point(b, child, to) { const p = wpos(b, V3()), a = wpos(child, V3()).sub(p).normalize(), c = to.clone().sub(p).normalize(), q = new THREE.Quaternion().setFromUnitVectors(a, c); b.parent.matrixWorld.decompose(tp, tq, ts); tq3.copy(tq).invert().multiply(q).multiply(tq); b.quaternion.premultiply(tq3); b.updateMatrixWorld(true); }
  ik(a, b, c, to, pole) { const A = wpos(a, V3()), B = wpos(b, V3()), C = wpos(c, V3()), la = A.distanceTo(B), lb = B.distanceTo(C), dir = to.clone().sub(A), d = clamp(dir.length(), .05, la + lb - .004); dir.normalize(); const cs = clamp((la * la + d * d - lb * lb) / (2 * la * d), -1, 1), po = pole.clone().addScaledVector(dir, -pole.dot(dir)).normalize(), E = A.clone().addScaledVector(dir, cs * la).addScaledVector(po, Math.sqrt(1 - cs * cs) * la); this.point(a, b, E); this.point(b, c, A.clone().addScaledVector(dir, d)); }
  // o: pos yaw pitch vx vz(로컬 속도) stance(0 섬 1 앉음 2 엎드림) mode(aim low back hang wave wind) slot
  update(dt, o, far) {
    const k = 1 - Math.exp(-dt * 11), L = (v, t, q = k) => lerp(v, t, q), sp = Math.hypot(o.vx, o.vz), B = this.b, g = this.g; this.sp = L(this.sp, sp); const S = this.sp, back = o.vz > .3 && sp > .3; this.cr = L(this.cr, o.stance === 1 ? 1 : 0); this.pr = L(this.pr, o.stance === 2 ? 1 : 0, 1 - Math.exp(-dt * 7)); this.kick = L(this.kick, 0, 1 - Math.exp(-dt * 16)); this.lean = L(this.lean, o.lean || 0);
    const run = smooth(2.6, 5.6, S), mv = smooth(.1, 1.2, S); this.a.Idle.weight = 1 - mv; this.a.Walk.weight = mv * (1 - run); this.a.Run.weight = mv * run; this.a.Walk.timeScale = (back ? -1 : 1) * clamp(S / 1.6, .5, 2.1); this.a.Run.timeScale = (back ? -1 : 1) * clamp(S / 5.2, .6, 1.5); this.phase += S * dt;
    let ly = 0; if (sp > .4) { ly = Math.atan2(-o.vx, -o.vz); if (back) ly = Math.atan2(o.vx, o.vz); ly = clamp(ly, -1.2, 1.2); } this.leg = L(this.leg, ly);
    if (far && (this.lod++ & 3)) { g.position.x = o.pos.x; g.position.z = o.pos.z; g.position.y = o.pos.y; if (this.gun) { this.gun.position.add(tp.copy(o.pos).sub(this.last || o.pos)); } this.last = o.pos.clone(); return; } this.last = o.pos.clone();
    this.mix.update(far ? dt * 4 : dt); const pr = this.pr, F = V3(-Math.sin(o.yaw), 0, -Math.cos(o.yaw)), Rt = V3(Math.cos(o.yaw), 0, -Math.sin(o.yaw)); let drop = this.cr * .42;
    g.position.copy(o.pos); g.rotation.set(-pr * 1.5, o.yaw + this.leg * (1 - pr), 0, 'YXZ'); if (pr > .01) { g.position.addScaledVector(F, -pr * .95); g.position.y += pr * .17; } if (this.fall) { g.rotation.x = this.fall * 1.5; g.rotation.z = this.fall * .3; g.position.y += this.fall * .12; } g.updateMatrixWorld(true);
    if (drop > .01 && pr < .5) { const fl = wpos(B.LeftFoot, V3()), fr = wpos(B.RightFoot, V3()), pole = F.clone().multiplyScalar(1).add(V3(0, .2, 0)); g.position.y -= drop; g.updateMatrixWorld(true); fl.addScaledVector(F, .16 * this.cr); fr.addScaledVector(F, -.14 * this.cr); this.ik(B.LeftUpLeg, B.LeftLeg, B.LeftFoot, fl, pole); this.ik(B.RightUpLeg, B.RightLeg, B.RightFoot, fr, pole); }
    if (this.fall) { if (this.gun) { this.gun.visible = this.fall < .3; } return; }
    const mode = o.mode, aim = mode === 'aim', armed = aim || mode === 'low'; this.k = L(this.k, aim ? 1 : 0, 1 - Math.exp(-dt * 13));
    if (pr < .5) { this.rot(B.Spine, UP, -this.leg * .5); this.rot(B.Spine1, UP, -this.leg * .5 - (armed ? .32 : 0)); this.rot(B.Spine1, Rt, o.pitch * .5 * (armed ? 1 : .3) - this.cr * .22); if (this.lean) this.rot(B.Spine, F, this.lean * .42); if (armed) this.rot(B.Neck, UP, .3); this.rot(B.Head, Rt, o.pitch * .4 + this.cr * .15); } else { this.rot(B.Neck, Rt, .55); this.rot(B.Head, Rt, .5 + o.pitch * .3); }
    const G = this.gun; if (!G) { if (mode === 'back') return; } const D = V3(0, -1, 0).addScaledVector(Rt, .5);
    if (G) {
      G.visible = true; const U = G.userData, sl = o.slot || 0;
      if (armed) {
        this.roll = L(this.roll, U.roll ? U.roll[sl] : 0, 1 - Math.exp(-dt * 12)); const sh = wpos(B.RightArm, V3()).add(wpos(B.LeftArm, V3())).multiplyScalar(.5), q = this.k, e = new THREE.Euler(lerp(-.5, o.pitch, q), o.yaw + lerp(.62, 0, q), this.roll * q + this.lean * .3, 'YXZ'); G.quaternion.setFromEuler(e); const f = V3(0, 0, -1).applyQuaternion(G.quaternion); if (pr > .5) sh.copy(o.pos).addScaledVector(F, .42).add(V3(0, .36, 0));
        const grip = sh.addScaledVector(Rt, lerp(.13, .11, q)).addScaledVector(F, lerp(.2, .2, q)).add(V3(0, lerp(-.27, -.0, q), 0)).addScaledVector(f, .06 * q - this.kick * .05); const r = U.R[Math.min(sl, U.R.length - 1)].clone().applyQuaternion(G.quaternion); G.position.copy(grip).sub(r.multiplyScalar(.9)); G.updateMatrixWorld(true);
        this.ik(B.RightArm, B.RightForeArm, B.RightHand, U.R[Math.min(sl, U.R.length - 1)].clone().add(V3(.015, 0, .075)).applyMatrix4(G.matrixWorld), D); this.ik(B.LeftArm, B.LeftForeArm, B.LeftHand, U.L[Math.min(sl, U.L.length - 1)].clone().add(V3(-.03, -.045, .06)).applyMatrix4(G.matrixWorld), V3(0, -1, 0).addScaledVector(Rt, -.35)); this.curl(B, 1.0);
      } else { const s = wpos(B.Spine2, V3()); g.matrixWorld.decompose(tp, tq, ts); const q = new THREE.Quaternion().setFromEuler(new THREE.Euler(-pr * 1.5, o.yaw, 0, 'YXZ')); G.quaternion.copy(q).multiply(new THREE.Quaternion().setFromEuler(new THREE.Euler(1.35, 0, .0))).multiply(new THREE.Quaternion().setFromEuler(new THREE.Euler(0, .5, 1.57))); G.position.copy(s).add(V3(.02, -.02, .21).applyQuaternion(q)); }
    }
    if (mode === 'hang') { const c = o.pos.clone().add(V3(0, 2.05, 0)); this.ik(B.RightArm, B.RightForeArm, B.RightHand, c.clone().addScaledVector(Rt, .3), Rt); this.ik(B.LeftArm, B.LeftForeArm, B.LeftHand, c.clone().addScaledVector(Rt, -.3), Rt.clone().negate()); this.curl(B, 1.2); }
    if (mode === 'punch') { const s = wpos(B.RightArm, V3()), l = wpos(B.LeftArm, V3()), out = V3(0, -.4, 0).addScaledVector(Rt, .6); this.ik(B.RightArm, B.RightForeArm, B.RightHand, s.addScaledVector(F, .56).addScaledVector(Rt, -.12), out); this.ik(B.LeftArm, B.LeftForeArm, B.LeftHand, l.addScaledVector(F, .26).add(V3(0, .02, 0)), out.addScaledVector(Rt, -1.2)); this.curl(B, 1.5); }
    if (mode === 'wave' || mode === 'wind') { const s = wpos(B.RightArm, V3()), w = mode === 'wave' ? Math.sin(performance.now() * .009) * .24 : -.05; this.ik(B.RightArm, B.RightForeArm, B.RightHand, s.addScaledVector(Rt, .14 + w).addScaledVector(F, mode === 'wave' ? .12 : -.08).add(V3(0, .5, 0)), Rt.clone().addScaledVector(F, .4)); if (mode === 'wind') this.curl(B, 1.2, 1); }
  }
  curl(B, a, only) { for (const s of only ? ['Right'] : ['Right', 'Left']) for (const f of ['Index', 'Middle', 'Ring', 'Pinky']) for (let i = 1; i < 4; i++) { const b = B[s + 'Hand' + f + i]; if (b) b.rotation.set(a * (i === 1 ? .75 : 1), 0, 0); } }
  dispose() { this.mix.stopAllAction(); if (this.gun) this.gun.traverse(m => { if (m.isMesh) m.geometry.dispose(); }); this.root.parent && this.root.parent.remove(this.root); }
}
function makeChute() {
  const g = new THREE.Group(), geo = new THREE.SphereGeometry(3.4, 24, 8, 0, 6.2832, 0, 1.15), p = geo.attributes.position, c = []; for (let i = 0; i < p.count; i++) { const a = Math.atan2(p.getZ(i), p.getX(i)), s = Math.abs(Math.cos(a * 6)); const y = p.getY(i); p.setY(i, y * .8 + s * .12); const k = .75 + s * .25; c.push(.52 * k, .5 * k, .38 * k); } geo.setAttribute('color', new THREE.Float32BufferAttribute(c, 3)); geo.computeVertexNormals();
  const m = new THREE.Mesh(geo, new THREE.MeshStandardMaterial({ vertexColors: true, side: 2, roughness: .9 })); m.position.y = 4.1; m.castShadow = true; g.add(m); const l = []; for (let i = 0; i < 12; i++) { const a = i / 12 * 6.283; l.push(Math.cos(a) * 3.1, 5.25, Math.sin(a) * 3.1, (i % 2 ? .25 : -.25), 1.95, 0); } const lg = new THREE.BufferGeometry(); lg.setAttribute('position', new THREE.Float32BufferAttribute(l, 3)); g.add(new THREE.LineSegments(lg, new THREE.LineBasicMaterial({ color: '#c9c4b0' }))); return g;
}
