//! 섬의 사람들: 적의 인지와 신호탄, 교전, 동행의 엄호와 치료, 총알과 수류탄.
use crate::{
    body::{Hold, Pose},
    data::*,
    game::*,
    world::{Land, ray_cyl, ray_sphere},
};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum At {
    Head,
    Body,
    Limb,
    Blast,
}
/// 맞은 거리와 부위
pub fn hit_body(p: Vec3, yaw: f32, stance: u8, o: Vec3, d: Vec3, max: f32) -> Option<(f32, At)> {
    let s = [1.62, 1.12, 0.45][stance as usize];
    let lie = if stance == 2 { fwd(yaw, 0.0) * 0.3 } else { Vec3::ZERO };
    let hd = ray_sphere(o, d, p + lie + Vec3::Y * (s + 0.04), 0.16).unwrap_or(f32::MAX);
    let c = ray_cyl(o, d, p.x, p.z, if stance == 2 { 0.5 } else { 0.29 }, p.y, p.y + s - 0.12).unwrap_or(f32::MAX);
    let t = hd.min(c);
    let part = if hd <= c { At::Head } else if o.y + d.y * t < p.y + s * 0.5 { At::Limb } else { At::Body };
    (t <= max).then_some((t, part))
}
fn turn(n: &mut Npc, y: f32, dt: f32, s: f32) {
    n.yaw += wrap(y - n.yaw) * (dt * s).min(1.0);
}
/// 다 왔으면 true
fn walk(n: &mut Npc, l: &Land, r: &mut Rng, x: f32, z: f32, sp: f32, dt: f32) -> bool {
    let (dx, dz) = (x - n.p.x, z - n.p.z);
    let d = dx.hypot(dz);
    if d < 0.5 {
        return true;
    }
    let (mut ux, mut uz) = (dx / d, dz / d);
    if n.av > 0.0 {
        n.av -= dt;
        (ux, uz) = (ux * 0.3 - uz * n.side, uz * 0.3 + ux * n.side);
    }
    let o = n.p;
    n.p.x += ux * sp * dt;
    n.p.z += uz * sp * dt;
    l.push(&mut n.p, 0.34, 1.7);
    let (mx, mz) = (n.p.x - o.x, n.p.z - o.z);
    if mx.hypot(mz) < sp * dt * 0.55 && n.av <= 0.0 {
        n.av = 0.7 + r.r();
        n.side = if r.r() < 0.5 { 1.0 } else { -1.0 };
    }
    n.w = [mx / dt, mz / dt];
    false
}
fn bubble(n: &mut Npc, t: &str, s: f32) {
    n.say = (t.into(), s);
}

impl Game {
    pub fn step_folk(&mut self, dt: f32) {
        for i in 0..self.npcs.len() {
            let Some(mut n) = self.npcs[i].take() else { continue };
            n.say.1 -= dt;
            if self.step_npc(&mut n, dt) {
                self.npcs[i] = Some(n);
            }
        }
        self.npcs.retain(|n| n.is_some());
    }
    /// 사라지면 false
    fn step_npc(&mut self, n: &mut Npc, dt: f32) -> bool {
        n.t += dt;
        n.w = [0.0; 2];
        let mut act = Hold::Back;
        let me_p = self.me.p;
        let mut d = n.p.distance(me_p);
        if n.st == St::Dead {
            n.fall = (n.t / 0.55).min(1.0);
            let g = self.land().ground(n.p.x, n.p.z, n.p.y + 0.2).0;
            n.p.y = g.max(n.p.y - 14.0 * dt);
            n.pose = Pose { pos: n.p, yaw: n.yaw, ..default() };
            if n.t > 5.0 {
                self.leave_crate(n);
                return false;
            }
            return true;
        }
        if n.st == St::Down {
            n.pose = Pose { pos: n.p, yaw: n.yaw, stance: 2, ..default() };
            n.cry -= dt;
            if n.t > 45.0 {
                n.st = St::Dead;
                n.t = 0.0;
                self.out.feed.push((format!("출혈  []  {}", n.name), false));
            } else if n.cry < 0.0 {
                n.cry = 9.0;
                bubble(n, self.rng.pick(say::PAL_DOWN), 3.0);
            }
            return true;
        }
        // 적은 가까운 동행도 노린다
        let tg = if n.st == St::Fight { n.tg.and_then(|u| self.find(u)).filter(|q| q.st == St::Follow).map(|q| q.p) } else { None };
        if let Some(p) = tg {
            d = n.p.distance(p);
        }
        let aim_p = tg.unwrap_or(me_p);
        let to_me = yaw_to(n.p, aim_p);
        let eye = n.p + Vec3::Y * if n.stance > 0 { 1.1 } else { 1.6 };
        let tgt = tg.map_or(me_p + Vec3::Y * (self.me.h - 0.1), |p| p + Vec3::Y * 1.45);
        n.cd -= dt;
        if n.cd < 0.0 {
            n.cd = 0.22 + self.rng.r() * 0.08;
            self.look_around(n, d, eye, tgt);
        }
        let df = self.diff();
        match n.st {
            St::Drop => {
                act = Hold::Hang;
                let g = self.land().ground(n.p.x, n.p.z, n.p.y).0;
                let k = ((n.t - 0.6) / 0.8).clamp(0.01, 1.0);
                n.p.y -= lerp(17.0, 6.5, k) * dt;
                n.chute = Some(k);
                turn(n, to_me, dt, 1.5);
                if n.p.y <= g {
                    n.p.y = g;
                    n.st = St::Fight;
                    n.t = 0.0;
                    self.land().push(&mut n.p, 0.34, 1.7);
                    n.chute = None;
                    self.dust(n.p, 0xa8977a, 5);
                }
            }
            St::Idle => {
                if n.aware < 1.0 {
                    n.aware = (n.aware + if n.see { dt / (0.45 + d / 34.0) } else { -dt * 0.1 }).clamp(0.0, 1.01);
                }
                if n.look > 0.0 {
                    n.look -= dt;
                    turn(n, to_me, dt, 4.0);
                } else if n.see {
                    turn(n, to_me, dt, 3.0);
                } else if n.wait > 0.0 {
                    n.wait -= dt;
                } else {
                    if n.to.is_none() {
                        let (a, q) = (self.rng.r() * 6.28, 8.0 + self.rng.r() * 16.0);
                        n.to = Some([n.home[0] + a.cos() * q, n.home[1] + a.sin() * q]);
                        n.tw = 14.0;
                    }
                    let to = n.to.unwrap();
                    turn(n, yaw_to(n.p, Vec3::new(to[0], 0.0, to[1])), dt, 4.0);
                    n.tw -= dt;
                    if walk(n, &self.isle.land, &mut self.rng, to[0], to[1], 1.6, dt) || n.tw < 0.0 {
                        n.to = None;
                        n.wait = 2.0 + self.rng.r() * 6.0;
                    }
                }
                if n.aware >= 1.0 {
                    n.t = 0.0;
                    if n.kind == Kind::Foe {
                        n.st = St::Wind;
                        n.alert = true;
                        self.snd_at("spot", n.p, 0.7);
                        bubble(n, self.rng.pick(say::FOE_SEE), 2.0);
                        n.hold = n.call;
                        n.torch = n.call;
                    } else {
                        n.st = St::Come;
                        bubble(n, self.rng.pick(say::PAL_SEE), 2.6);
                    }
                }
            }
            St::Wind => {
                act = Hold::Wind;
                turn(n, to_me, dt, 6.0);
                if n.t > 1.5 {
                    if n.hold {
                        self.throw_flare(n);
                    }
                    n.st = St::Fight;
                    n.t = 0.0;
                }
            }
            St::Come => {
                turn(n, to_me, dt, 6.0);
                if n.stop > 0.0 {
                    n.stop -= dt;
                } else if n.t < 2.6 {
                    act = Hold::Wave;
                } else {
                    if d > 16.0 && n.t % 7.0 < 2.0 {
                        act = Hold::Wave;
                    }
                    walk(n, &self.isle.land, &mut self.rng, me_p.x, me_p.z, if d > 14.0 { 5.4 } else { 2.2 }, dt);
                }
                if d < 2.8 {
                    n.st = St::Follow;
                    n.t = 0.0;
                    n.off = [self.rng.r() * 6.0 - 3.0, 2.2 + self.rng.r() * 3.0];
                    if n.gift {
                        n.gift = false;
                        let g = if self.rng.r() < 0.4 { "kit" } else if self.rng.r() < 0.5 { "drink" } else { "bandage" };
                        bubble(n, self.rng.pick(say::PAL_NEAR), 3.8);
                        self.hand_over(n.name, g, 1);
                    }
                }
            }
            St::Follow => {
                let foe = n.foe.and_then(|u| self.find(u)).filter(|q| q.st != St::Dead).map(|q| (q.p, q.stance));
                match foe {
                    Some(f) if n.stop <= 0.0 && n.p.distance(me_p) < 32.0 => {
                        self.escort(n, f, dt);
                        act = Hold::Aim;
                    }
                    _ => self.tag_along(n, d, to_me, dt),
                }
            }
            St::Fight => {
                act = Hold::Aim;
                let w = fire(n.gun.id).unwrap();
                let sr = w.snd == "sr";
                turn(n, to_me, dt, 6.0);
                n.pitch = (tgt.y - n.p.y - 1.45).atan2(d.max(1.0));
                n.lost = if n.los { 0.0 } else { n.lost + dt };
                if n.lost > 2.0 || d > if sr { 130.0 } else { 75.0 } {
                    act = if d > 40.0 && n.lost > 2.0 { Hold::Low } else { Hold::Aim };
                    n.stance = 0;
                    walk(n, &self.isle.land, &mut self.rng, me_p.x, me_p.z, 4.6, dt);
                } else {
                    self.strafe(n, 0.9, 0.55, 4.0, 2.6, dt);
                }
                let f = n.fire.get_or_insert(1.2 + self.rng.r() + df.wait);
                *f -= dt;
                let ready = *f < 0.0 && n.los && !self.last && self.mode == Mode::Play;
                if ready && self.folk().filter(|q| q.st == St::Fight && self.tm - q.shot_at < 1.6).count() < df.guns {
                    n.shot_at = self.tm;
                    let r = &mut self.rng;
                    let mut b = n.burst.unwrap_or(4) - 1;
                    if sr {
                        b = 0;
                    }
                    if b > 0 {
                        n.fire = Some(60.0 / w.rpm);
                    } else {
                        b = 3 + r.n(3) as i32;
                        n.fire = Some(if sr { 3.0 } else { 1.3 } + r.r() * 1.5);
                    }
                    n.burst = Some(b);
                    let a = n.p + Vec3::Y * if n.stance > 0 { 1.0 } else { 1.42 };
                    let mut t = tgt - Vec3::Y * 0.28 * if self.me.st == 2 { 0.3 } else { 1.0 };
                    let mv = self.me.v.x.hypot(self.me.v.z);
                    let e = (0.28 + d * 0.0155) * df.err * (1.0 + mv * 0.16) * if n.sd != 0.0 { 1.25 } else { 1.0 } * [1.0, 0.9, 0.95][self.me.st as usize];
                    t += Vec3::new(r.tri() * e * 1.3, r.tri() * e, r.tri() * e * 1.3);
                    self.npc_shot(n, w, a, t, d, if sr { 0.8 } else { 0.95 });
                }
            }
            St::Last => {
                turn(n, to_me, dt, 6.0);
                if n.stop > 0.0 {
                    n.stop -= dt;
                } else {
                    if d > 2.4 {
                        walk(n, &self.isle.land, &mut self.rng, me_p.x, me_p.z, 1.7, dt);
                    }
                    if d > 9.0 && n.t % 6.0 < 2.8 {
                        act = Hold::Wave;
                    }
                }
                if d < 2.6 && self.mode == Mode::Play {
                    bubble(n, "\"다들 먼저 깨어났어.\"", 9.0);
                    self.finish(false);
                }
            }
            St::Dead | St::Down => {}
        }
        if n.st != St::Drop {
            let g = self.land().ground(n.p.x, n.p.z, n.p.y + 0.1).0;
            n.p.y = if n.p.y > g + 0.4 { g.max(n.p.y - 7.0 * dt) } else { g };
            if me_p.distance(n.p) < 0.75 {
                let k = Vec3::new(n.p.x - me_p.x, 0.0, n.p.z - me_p.z).normalize_or_zero();
                n.p += k * dt * 2.0;
            }
        }
        let (s, c) = n.yaw.sin_cos();
        let (vx, vz) = (n.w[0] * c - n.w[1] * s, n.w[0] * s + n.w[1] * c);
        n.pose = Pose { pos: n.p, yaw: n.yaw, pitch: n.pitch, vx, vz, stance: n.stance, hold: act, slot: 0, lean: 0.0 };
        let sp = vx.hypot(vz);
        if sp > 0.5 {
            n.foot += sp * dt;
            if n.foot > if sp > 3.0 { 1.5 } else { 0.8 } {
                n.foot = 0.0;
                if d < 42.0 {
                    self.snd_at("step", n.p, if sp > 3.0 { 1.0 } else { 0.5 });
                }
            }
        }
        true
    }
    fn look_around(&mut self, n: &mut Npc, d: f32, eye: Vec3, tgt: Vec3) {
        let p = self.me.p;
        let bush = self.me.st > 0 && self.land().bushes.iter().any(|b| (b[0] - p.x).abs() < 1.4 && (b[1] - p.z).abs() < 1.4);
        let range = [60.0, 32.0, 15.0][self.me.st as usize] * if bush { 0.5 } else { 1.0 } * if self.me.sprint { 1.15 } else { 1.0 } * if self.ch.survive > 0.0 { 0.5 } else { 1.0 } * self.diff().range;
        let f = fwd(n.yaw, 0.0).dot(p - n.p);
        n.los = d < 170.0 && self.land().sees(eye, tgt);
        if n.st == St::Fight {
            let mut best = (n.p.distance(p) * 0.75, None);
            for q in self.folk().filter(|q| q.st == St::Follow) {
                let l = q.p.distance(n.p);
                if l < best.0 && self.land().sees(eye, q.p + Vec3::Y * 1.45) {
                    best = (l, Some(q.uid));
                }
            }
            n.tg = best.1;
        }
        if n.st == St::Follow {
            self.scout(n, eye);
        }
        if n.los {
            n.seen = self.tm;
        }
        n.see = n.los && d < range && (f > d * 0.3 || d < 6.0);
    }
    /// 동행이 보는 것: 가까운 적을 찾아 표시해 주고, 싸움이 붙었으면 겨눈다
    fn scout(&mut self, n: &mut Npc, eye: Vec3) {
        let mut best = (85.0, None);
        for q in self.folk().filter(|q| q.kind == Kind::Foe && !matches!(q.st, St::Dead | St::Drop)) {
            let l = q.p.distance(n.p);
            if l < best.0 && self.land().sees(eye, q.p + Vec3::Y * if q.stance > 0 { 0.9 } else { 1.4 }) {
                best = (l, Some(q.uid));
            }
        }
        let tm = self.tm;
        let mut war = false;
        if let Some(u) = best.1 {
            let q = self.find_mut(u).unwrap();
            let (new, p) = (!q.told, q.p);
            q.told = true;
            war = q.st != St::Idle || q.hp < 100.0;
            if new {
                q.mark = tm + 7.0;
            }
            if war {
                q.mark = q.mark.max(tm + 1.0);
            }
            if new {
                bubble(n, self.rng.pick(say::PAL_CALL), 3.0);
                self.snd_at("spot", p, 0.7);
            }
            if war && n.foe != Some(u) && self.rng.r() < 0.5 {
                bubble(n, self.rng.pick(say::PAL_FIRE), 2.2);
            }
        }
        n.foe = best.1.filter(|_| war);
        if self.me.hp < 55.0 && self.s.n("kit") == 0 && self.s.n("bandage") == 0 && n.p.distance(self.me.p) < 16.0 && n.meds > 0 && tm - n.gave > 15.0 {
            n.gave = tm;
            n.meds -= 1;
            bubble(n, self.rng.pick(say::PAL_HEAL), 3.0);
            if self.me.hp < 30.0 { self.hand_over(n.name, "kit", 1) } else { self.hand_over(n.name, "bandage", 2) }
        }
    }
    fn hand_over(&mut self, who: &str, id: Id, k: i32) {
        *self.s.inv.entry(id).or_default() += k;
        self.say(format!("{who}: {} 건넸다", josa(nm(id), "을", "를")), 2.6);
        self.snd("pick", 0.8);
    }
    fn strafe(&mut self, n: &mut Npc, every: f32, duck: f32, far: f32, sp: f32, dt: f32) {
        n.strafe -= dt;
        if n.strafe < 0.0 {
            n.strafe = every + self.rng.r() * 2.0;
            n.sd = self.rng.pick(&[-1.0, 0.0, 0.0, 1.0]);
            n.stance = (n.sd == 0.0 && self.rng.r() < duck) as u8;
        }
        if n.sd != 0.0 {
            let (s, c) = n.yaw.sin_cos();
            let (x, z) = (n.p.x + c * n.sd * far, n.p.z - s * n.sd * far);
            walk(n, &self.isle.land, &mut self.rng, x, z, sp, dt);
        }
    }
    fn escort(&mut self, n: &mut Npc, (fp, fst): (Vec3, u8), dt: f32) {
        let w = fire(n.gun.id).unwrap();
        let sr = w.snd == "sr";
        let a = n.p + Vec3::Y * if n.stance > 0 { 1.0 } else { 1.42 };
        let mut t = fp + Vec3::Y * if fst > 0 { 0.8 } else { 1.2 };
        let d = a.distance(t);
        turn(n, yaw_to(n.p, fp), dt, 7.0);
        n.pitch = ((t.y - a.y) / d).clamp(-1.0, 1.0).asin();
        self.strafe(n, 1.2, 0.5, 3.0, 2.2, dt);
        let r = &mut self.rng;
        let f = n.fire.get_or_insert(0.8 + r.r());
        *f -= dt;
        if *f < 0.0 {
            let mut b = if sr { 0 } else { n.burst.unwrap_or(4) - 1 };
            if b > 0 {
                n.fire = Some(60.0 / w.rpm);
            } else {
                b = 3 + r.n(3) as i32;
                n.fire = Some(if sr { 3.0 } else { 1.1 + r.r() * 1.4 });
            }
            n.burst = Some(b);
            let e = 0.22 + d * 0.013;
            t += Vec3::new(r.tri(), r.tri(), r.tri()) * e;
            self.npc_shot(n, w, a, t, d, 0.6);
        }
    }
    fn tag_along(&mut self, n: &mut Npc, d: f32, to_me: f32, dt: f32) {
        let (p, y) = (self.me.p, self.me.yaw);
        let (s, c) = y.sin_cos();
        let (x, z) = (p.x + c * n.off[0] + s * n.off[1], p.z - s * n.off[0] + c * n.off[1]);
        let q = (x - n.p.x).hypot(z - n.p.z);
        n.go = q > if n.go { 1.0 } else { 2.4 };
        if n.stop > 0.0 {
            n.stop -= dt;
            turn(n, to_me, dt, 6.0);
        } else if n.go {
            n.stance = 0;
            turn(n, yaw_to(n.p, Vec3::new(x, 0.0, z)), dt, 6.0);
            walk(n, &self.isle.land, &mut self.rng, x, z, if q > 9.0 { 7.0 } else if q > 3.5 { 5.0 } else { 2.0 }, dt);
        } else {
            turn(n, y, dt, 2.0);
        }
        if n.t > 16.0 + n.off[1] * 4.0 {
            n.t = 0.0;
            if d < 14.0 {
                bubble(n, self.rng.pick(say::PAL_WALK), 3.4);
            }
        }
    }
    fn npc_shot(&mut self, n: &mut Npc, w: &'static Fire, a: Vec3, t: Vec3, d: f32, k: f32) {
        let mut v = (t - a).normalize();
        v.y += 9.8 * d / (2.0 * w.v * w.v);
        self.spawn_bullet(a + v * 0.5, v, w.clone(), Some((n.uid, n.kind)), w.dmg * k);
        self.out.fx.push(Fx::Muzzle { who: n.uid, big: w.snd == "sr" });
        n.kick = true;
        self.snd_at(w.snd, n.p, 1.0);
    }
    fn leave_crate(&mut self, n: &Npc) {
        self.smoke(n.p, 5, 0xc9c9c5);
        let id = n.gun.id;
        let mut v = vec![Loot { id, n: 1, gun: Some(Gun::new(id)) }, Loot { id: fire(id).unwrap().ammo, n: 30, gun: None }];
        let r = &mut self.rng;
        let mut e = |id: Id| v.push(Loot { id, n: 1, gun: None });
        if r.r() < 0.6 {
            e(r.pick(&["bandage", "drink", "nade"]));
        }
        if r.r() < 0.35 {
            e(r.pick(&["dot", "holo", "x2", "x4", "x6"]));
        }
        if r.r() < 0.5 {
            e(PARTS[r.n(PARTS.len())].id);
        }
        if r.r() < 0.25 {
            e("kit");
        }
        for (k, s) in ["helm", "vest"].iter().enumerate() {
            if n.arm[k] > 0 {
                e(intern(&format!("{s}{}", n.arm[k])).unwrap());
            }
        }
        let uid = self.uid();
        self.crates.push(Crate { uid, p: n.p, yaw: n.yaw, v });
    }
    fn throw_flare(&mut self, n: &mut Npc) {
        n.hold = false;
        n.torch = false;
        self.snd_at("flare", n.p, 0.9);
        let d = n.p.distance(self.me.p);
        let mut b = n.p.lerp(self.me.p, (16.0 / d).min(0.5));
        b.x += self.rng.r() * 8.0 - 4.0;
        b.z += self.rng.r() * 8.0 - 4.0;
        b.y = self.land().height(b.x, b.z) + 0.06;
        let a = n.p + Vec3::Y * 2.1;
        let uid = self.uid();
        self.flares.push(Flare { uid, a, b, p: a, t: 0.0, e: 0.0, done: false });
    }
    pub fn step_flares(&mut self, dt: f32) {
        let mut drop = vec![];
        for f in &mut self.flares {
            f.t += dt;
            let k = (f.t / 1.5).min(1.0);
            f.p = f.a.lerp(f.b, k) + Vec3::Y * (k * std::f32::consts::PI).sin() * 6.0;
            f.e -= dt;
            if f.e < 0.0 && f.t < 15.0 {
                let r = &mut self.rng;
                let fly = k < 1.0;
                f.e = if fly { 0.05 } else { 0.16 };
                let v = Vec3::new(r.r() * 0.5 + 0.5, if fly { 0.3 } else { 2.6 + r.r() }, r.r() * 0.5);
                self.out.fx.push(Fx::Puff { p: f.p, v, life: if fly { 1.0 } else { 4.6 }, a: 0.62, r: [0.4, if fly { 1.0 } else { 5.0 }], c: r.pick(&[0xa51f16, 0xb9352a, 0x8e1a12]), g: 0.0 });
            }
            if f.t > 3.0 && !f.done {
                f.done = true;
                drop.push(f.b);
            }
        }
        for b in drop {
            if !self.last && self.mode == Mode::Play {
                self.drop_pair(b.x, b.z);
                self.say("수송기 접근. 두 명이 낙하한다.", 3.0);
            }
        }
        self.flares.retain(|f| f.t < 16.0);
    }

    // 맞기
    pub fn hurt_npc(&mut self, uid: u32, mut d: f32, part: At, by: Option<(u32, Kind)>, w: Option<&Fire>, wname: &str, dist: f32) {
        let mine = by.is_none();
        let Some(i) = self.npcs.iter().position(|n| n.as_ref().is_some_and(|n| n.uid == uid)) else { return };
        let mut n = self.npcs[i].take().unwrap();
        self.hurt_one(&mut n, &mut d, part, by, w, wname, dist, mine);
        self.npcs[i] = Some(n);
    }
    fn hurt_one(&mut self, n: &mut Npc, d: &mut f32, part: At, by: Option<(u32, Kind)>, w: Option<&Fire>, wname: &str, dist: f32, mine: bool) {
        if n.st == St::Dead {
            return;
        }
        match part {
            At::Head => {
                *d *= 1.0 - ARMOR[n.arm[0]];
                n.arm[0] = n.arm[0].saturating_sub(1);
            }
            At::Body => *d *= 1.0 - ARMOR[n.arm[1]],
            _ => {}
        }
        if n.kind == Kind::Pal && !mine {
            *d *= if n.st == St::Down { 0.0 } else { 0.4 };
        }
        n.hp -= *d;
        let head = part == At::Head;
        if mine {
            self.snd(if head { "head" } else { "hit" }, 0.8);
            self.out.hit = Some(head);
        }
        if n.hp > 0.0 {
            if n.kind == Kind::Foe {
                if n.st == St::Idle {
                    n.aware = 1.0;
                }
                if n.st == St::Fight && self.rng.r() < 0.4 {
                    n.stance = 1;
                }
            } else if mine {
                bubble(n, self.rng.pick(say::PAL_HURT), 2.6);
                if n.st == St::Idle {
                    n.aware = 1.0;
                }
                n.stop = 1.8;
            }
            return;
        }
        if !mine && n.kind == Kind::Pal && n.st == St::Follow {
            n.st = St::Down;
            n.t = 0.0;
            n.hp = 40.0;
            n.stance = 2;
            n.foe = None;
            bubble(n, self.rng.pick(say::PAL_DOWN), 5.0);
            self.say(format!("{} 쓰러졌다. 가까이 가서 일으키자.", josa(n.name, "이", "가")), 3.4);
            return;
        }
        n.st = St::Dead;
        n.t = 0.0;
        n.say.1 = 0.0;
        if n.hold {
            n.hold = false;
            self.say(say::DUD, 2.6);
        }
        n.torch = false;
        n.chute = None;
        if !mine {
            let who = by.and_then(|b| self.find(b.0)).map_or("자기장", |q| q.name);
            self.out.feed.push((format!("{who}  [{wname}]  {}", n.name), false));
            return;
        }
        // 누구였든 똑같이 들어온다
        self.s.money += REWARD_MONEY;
        let am = w.filter(|w| !w.ammo.is_empty()).map(|w| w.ammo).or(self.w().map(|w| w.ammo)).unwrap_or_else(|| self.rng.pick(&["5.56", "7.62"]));
        *self.s.inv.entry(am).or_default() += REWARD_AMMO;
        match n.kind {
            Kind::Foe => self.s.foe += 1,
            Kind::Pal => self.s.pal += 1,
            Kind::Last => {}
        }
        self.out.feed.push((format!("나  [{wname}{}]  {}", if head { " 헤드샷" } else { "" }, n.name), true));
        self.out.kill = Some((n.name.into(), format!("처치{}{}", if head { " (헤드샷)" } else { "" }, if dist > 0.0 { format!(" {dist:.0}m") } else { String::new() }), format!("+{} · {am} 탄약 +{REWARD_AMMO}", won(REWARD_MONEY)), format!("나: \"{}\"", SORRY[self.kills % SORRY.len()])));
        self.kills += 1;
        self.snd("money", 0.8);
        if n.kind == Kind::Last {
            self.finish(true);
        }
    }
    pub fn hurt_me(&mut self, mut d: f32, by: Option<u32>, part: At) {
        if self.mode != Mode::Play || self.last {
            return;
        }
        let from = by.and_then(|u| self.find(u)).map(|n| (n.p, n.name));
        if by.is_some() {
            d *= self.diff().dmg;
        }
        d *= match part {
            At::Head => (1.0 - ARMOR[self.s.arm[0]]) * 0.75,
            At::Limb => 1.0,
            _ => 1.0 - ARMOR[self.s.arm[1]],
        };
        self.me.hp -= d;
        self.out.hurt = Some((0.35 + d / 40.0).clamp(0.0, 1.0));
        self.snd("hurt", 0.8);
        self.me.kv += 0.006;
        if let Some((p, _)) = from {
            self.out.dir = Some(p);
        }
        if self.me.hp <= 0.0 {
            self.die(from.map(|f| f.1));
        }
    }

    // 총알은 실제로 날아가고 중력으로 떨어진다
    pub fn spawn_bullet(&mut self, p: Vec3, d: Vec3, w: Fire, by: Option<(u32, Kind)>, dmg: f32) {
        let uid = self.uid();
        self.bullets.push(Bullet { uid, p, v: d * w.v, from: p, w, dmg, by, t: 0.0, crack: false, seg: None, dead: false });
    }
    pub fn step_bullets(&mut self, dt: f32) {
        let mut all = std::mem::take(&mut self.bullets);
        all.retain(|b| !b.dead);
        for b in &mut all {
            let step = b.v * dt;
            let (l, o) = (step.length(), b.p);
            let d = step / l;
            let wall = self.land().ray(o, d, l);
            let mut t = wall;
            let mut hit: Option<(Option<u32>, At)> = None;
            for n in self.folk().filter(|n| n.st != St::Dead && b.by.is_none_or(|(u, k)| u != n.uid && k != n.kind)) {
                if let Some((h, part)) = hit_body(n.p, n.yaw, n.stance, o, d, t) {
                    t = h;
                    hit = Some((Some(n.uid), part));
                }
            }
            if b.by.is_some_and(|(_, k)| k != Kind::Pal) && self.mode == Mode::Play {
                if let Some((h, part)) = hit_body(self.me.p, self.me.yaw, self.me.st, o, d, t) {
                    t = h;
                    hit = Some((None, part));
                } else if !b.crack {
                    let k = self.me.p + Vec3::Y * self.me.h;
                    let u = (k - o).dot(d).clamp(0.0, l);
                    if k.distance(o + d * u) < 2.6 {
                        b.crack = true;
                        self.snd_at("crack", o, 0.8);
                        self.out.snd.last_mut().unwrap().d = 0.0;
                    }
                }
            }
            let e = o + d * t;
            let near = if b.t == 0.0 { 3.0f32.min(t) } else { 0.0 };
            let len = (t - near).min(9.0);
            b.seg = (len > 0.5).then_some((e - d * len, e));
            if let Some((who, part)) = hit {
                let far = (b.from.distance(e) - 60.0).max(0.0);
                let k = match part { At::Head => b.w.head, At::Limb => 0.6, _ => 1.0 };
                let dmg = b.dmg * k * (1.0 - far * 0.0012).max(0.6);
                self.blood(e);
                match who {
                    Some(u) => self.hurt_npc(u, dmg, part, b.by, Some(&b.w), b.w.name, b.from.distance(e)),
                    None => self.hurt_me(dmg, b.by.map(|q| q.0), part),
                }
                b.dead = true;
            } else if wall < l - 0.001 {
                if e.y > 0.2 {
                    let dirt = self.land().height(e.x, e.z) > e.y - 0.3;
                    self.dust(e, if dirt { 0x8d7d5f } else { 0xc4c0b6 }, 3);
                }
                b.dead = true;
            }
            b.p = e;
            b.v.y -= 9.8 * dt;
            b.t += dt;
            b.dead |= b.t > 1.6;
        }
        self.bullets.append(&mut all);
    }
    pub fn step_nades(&mut self, dt: f32) {
        let mut all = std::mem::take(&mut self.nades);
        for n in &mut all {
            n.t -= dt;
            n.v.y -= 13.0 * dt;
            let step = n.v * dt;
            let l = step.length();
            if l > 1e-4 {
                let d = step / l;
                if self.land().ray(n.p, d, l + 0.08) < l + 0.08 {
                    let g = self.land().ground(n.p.x, n.p.z, n.p.y + 0.3).0;
                    if n.p.y - g < 0.4 {
                        n.v = Vec3::new(n.v.x * 0.55, n.v.y.abs() * 0.3, n.v.z * 0.55);
                    } else {
                        n.v.x *= -0.35;
                        n.v.z *= -0.35;
                    }
                } else {
                    n.p += step;
                }
            }
            let g = self.land().height(n.p.x, n.p.z) + 0.05;
            if n.p.y < g {
                n.p.y = g;
                n.v = Vec3::new(n.v.x * 0.6, n.v.y.abs() * 0.3, n.v.z * 0.6);
            }
            n.spin += l * 3.0;
            if n.t < 0.0 {
                self.boom(n.p);
            }
        }
        all.retain(|n| n.t >= 0.0);
        self.nades.append(&mut all);
    }
    fn boom(&mut self, p: Vec3) {
        self.snd_at("boom", p, 1.0);
        for _ in 0..16 {
            let r = &mut self.rng;
            let v = Vec3::new(r.r() * 8.0 - 4.0, 2.0 + r.r() * 6.0, r.r() * 8.0 - 4.0);
            let life = 1.0 + r.r() * 1.2;
            self.out.fx.push(Fx::Puff { p, v, life, a: 0.8, r: [0.8, 3.6], c: r.pick(&[0x3b3630, 0x6d6455, 0x8a7d68]), g: 3.0 });
        }
        self.out.fx.push(Fx::Flash { p, life: 0.12, r: [6.0, 8.0] });
        let c = p + Vec3::Y * 0.3;
        let hits: Vec<(u32, f32)> = self.folk().filter(|q| q.st != St::Dead).filter_map(|q| {
            let e = q.p + Vec3::Y;
            let r = e.distance(c);
            (r < 9.0 && self.land().sees(c, e)).then_some((q.uid, r))
        }).collect();
        let d = p.distance(self.me.p);
        for (u, r) in hits {
            self.hurt_npc(u, 190.0 * (1.0 - r / 9.0), At::Blast, None, None, "수류탄", d);
        }
        let e = self.me.p + Vec3::Y * self.me.h * 0.7;
        if d < 9.0 && self.land().sees(c, e) {
            self.hurt_me(150.0 * (1.0 - d / 9.0), None, At::Blast);
        }
    }
}
