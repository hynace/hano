//! 나: 이동, 조준, 사격, 치료, 수류탄, 카메라
use crate::{data::*, folk::{At, hit_body}, game::*, world::{Land, Solid}};
use bevy::prelude::*;

fn vault(land: &Land, p: Vec3, yaw: f32) -> Option<Vault> {
    let dir = fwd(yaw, 0.0);
    let a = p + dir * 0.75;
    let near = |m: f32| move |b: &&Solid| !b.tree && a.x > b.a[0] - m && a.x < b.b[0] + m && a.z > b.a[2] - m && a.z < b.b[2] + m;
    let top = land.near(a.x, a.z).filter(near(0.15)).map(|b| b.b[1]).filter(|t| *t > p.y + 0.4 && *t < p.y + 1.75).fold(f32::MIN, f32::max);
    if top == f32::MIN || land.near(a.x, a.z).filter(near(0.0)).any(|b| b.a[1] < top + 0.9 && b.b[1] > top + 0.2) {
        return None;
    }
    Some(Vault { t: 0.0, from: p, top, dir })
}

impl Game {
    pub fn look(&mut self, d: Vec2) {
        let z = 1.0 / self.magnify().max(1.0) * 0.8;
        let m = &mut self.me;
        let d = d * 0.0021 * self.opt.sens * lerp(if m.k > 0.5 { 0.7 } else { 1.0 }, z, m.sk);
        if m.looking {
            m.free.x = (m.free.x - d.x).clamp(-2.5, 2.5);
            m.free.y = (m.free.y - d.y).clamp(-1.2 - m.pitch, 1.2 - m.pitch);
        } else {
            m.yaw -= d.x;
            m.pitch = (m.pitch - d.y).clamp(-1.25, 1.3);
        }
    }
    pub fn stance(&mut self, s: u8) {
        if self.me.vault.is_none() {
            self.me.st = if self.me.st == s { 0 } else { s };
        }
    }
    pub fn reload(&mut self) {
        if let Some(n) = &mut self.me.nade {
            // 핀을 뽑아 쥐고 시간을 줄인다
            if n.hold && n.cook.is_none() {
                n.cook = Some(3.6);
                self.snd("tick", 0.6);
            }
            return;
        }
        let Some(w) = self.w() else { return };
        if self.me.away || self.me.rel > 0.0 || self.gun().unwrap().mag >= w.mag || self.s.n(w.ammo) == 0 {
            return;
        }
        self.me.cast = None;
        self.me.rel = w.reload;
        self.me.rel_t = w.reload;
        self.inp.scope = false;
        self.snd("reload", 0.8);
    }
    pub fn use_item(&mut self, id: Id) {
        if self.me.cast.is_some() || self.s.n(id) == 0 || id == "medkit" && self.me.hp >= 100.0 {
            return;
        }
        if matches!(id, "kit" | "bandage") && self.me.hp >= 75.0 {
            return self.say("체력이 75 이상이면 쓸 수 없다. 드링크는 가능.", 1.8);
        }
        self.drop_nade();
        let t = match id { "medkit" => 6.5, "kit" => 4.5, _ => 2.6 };
        self.inp.scope = false;
        self.me.cast = Some((Cast::Use(id), t, t));
        self.snd("tick", 0.5);
    }
    /// 지금 체력에 맞는 것을 알아서 고른다
    pub fn best(&mut self) {
        let (hp, n) = (self.me.hp, |i| self.s.n(i) > 0);
        let id = if hp < 60.0 && n("kit") { "kit" } else if hp < 75.0 && n("bandage") { "bandage" } else if n("drink") { "drink" } else if n("medkit") { "medkit" } else { "kit" };
        self.use_item(id);
    }
    /// 조정간: 총마다 따로 기억한다. 뒤 방아쇠와 볼트액션은 단발뿐
    pub fn fire_mode(&mut self) {
        if self.me.nade.is_some() || self.bare() {
            return;
        }
        let g = self.gun_mut().unwrap();
        if !g.stats().auto {
            let t = if g.mutant() { "뒤 방아쇠는 단발 전용" } else { "단발 전용 총기" };
            return self.say(t, 1.2);
        }
        g.semi ^= true;
        let t = if g.semi { "단발" } else { "연사" };
        self.say(t, 1.0);
        self.snd("tick", 0.6);
    }
    pub fn set_zero(&mut self, d: f32) {
        if self.me.sk >= 0.5 && self.optic().tube {
            self.me.zero = (self.me.zero + d * 100.0).clamp(100.0, 500.0);
            self.snd("tick", 0.4);
        }
    }
    pub fn wheel(&mut self, d: f32) {
        let o = self.optic();
        if self.me.sk > 0.5 && o.mag >= 6.0 {
            let m = (self.magnify() - d).clamp(o.mag / 2.0, o.mag);
            self.me.zoom.insert(o.id, m);
        } else if self.me.cd < 0.0 {
            self.swap(1 - self.me.cur);
        }
    }
    pub fn holster(&mut self) {
        self.drop_nade();
        if self.gun().is_none() {
            return self.say("들고 있는 총이 없다.", 1.2);
        }
        self.me.away ^= true;
        self.me.rel = 0.0;
        self.me.cd = 0.35;
        self.inp.scope = false;
        self.snd("swap", 0.7);
    }
    pub fn switch_trigger(&mut self) {
        if self.me.nade.is_some() || self.me.away {
            return;
        }
        let Some(g) = self.gun_mut().filter(|g| g.mutant()) else { return };
        g.trig ^= 1;
        let t = if g.trig == 1 { "뒤 방아쇠: SR" } else { "앞 방아쇠: AR" };
        self.me.cd = self.me.cd.max(0.3);
        self.snd("swap", 0.7);
        self.say(t, 1.1);
        if self.inp.scope {
            self.me.sk = 0.3;
        }
    }
    pub fn swap(&mut self, i: usize) {
        if self.s.guns[i].is_none() {
            return;
        }
        if self.me.nade.is_some() || self.me.away {
            self.drop_nade();
            self.me.away = false;
            self.me.cd = 0.35;
            self.snd("swap", 0.7);
        }
        if self.me.cur == i {
            return;
        }
        self.me.cur = i;
        self.me.rel = 0.0;
        self.me.cd = 0.45;
        self.inp.scope = false;
        self.me.sk = 0.0;
        self.snd("swap", 0.7);
    }
    /// 수류탄: 꺼내 들고, 누르면 핀을 뽑고, 떼면 던진다
    pub fn take_nade(&mut self) {
        if self.me.nade.is_some() {
            return self.drop_nade();
        }
        if self.s.n("nade") == 0 {
            return self.say("수류탄이 없다.", 1.2);
        }
        self.me.nade = Some(Hand { hold: false, low: false, cook: None });
        self.me.cast = None;
        self.me.rel = 0.0;
        self.inp.scope = false;
        self.inp.fire = false;
        self.snd("swap", 0.7);
    }
    pub fn drop_nade(&mut self) {
        let Some(n) = self.me.nade.take() else { return };
        let Some(t) = n.cook else { return };
        if self.s.n("nade") == 0 {
            return;
        }
        *self.s.inv.get_mut("nade").unwrap() -= 1;
        self.me.cd = 0.5;
        let (p, v) = self.nade_throw(n.low);
        let uid = self.uid();
        self.nades.push(Nade { uid, p, v, t, spin: 0.0 });
        self.snd("tick", 0.6);
    }
    /// 던지는 자리와 속도
    pub fn nade_throw(&self, low: bool) -> (Vec3, Vec3) {
        let m = &self.me;
        let p = m.p + Vec3::Y * if low { m.h * 0.55 } else { m.h } + fwd(m.yaw, 0.0) * 0.5;
        (p, fwd(m.yaw, (m.pitch + if low { 0.1 } else { 0.22 }).min(1.2)) * if low { 9.0 } else { 19.0 })
    }
    /// 날아갈 길
    pub fn nade_arc(&self) -> Vec<Vec3> {
        let Some(n) = self.me.nade.as_ref().filter(|n| n.hold) else { return vec![] };
        let (mut p, mut v) = self.nade_throw(n.low);
        let mut o = vec![p];
        for _ in 0..40 {
            v.y -= 13.0 * 0.05;
            let d = v * 0.05;
            let l = d.length();
            if self.land().ray(p, d / l, l) < l {
                break;
            }
            p += d;
            let g = self.land().height(p.x, p.z) + 0.05;
            p.y = p.y.max(g);
            o.push(p);
            if p.y <= g {
                break;
            }
        }
        o
    }
    fn punch(&mut self) {
        self.me.cd = 0.52;
        self.me.fist = 0.26;
        self.snd("swap", 0.5);
        let (f, o) = (fwd(self.me.yaw, 0.0), self.me.p);
        let mut best = (1.9, None);
        for n in self.folk().filter(|n| !matches!(n.st, St::Dead | St::Drop)) {
            let v = Vec3::new(n.p.x - o.x, 0.0, n.p.z - o.z);
            let l = v.length();
            if l < best.0 && v.dot(f) > l * 0.6 && (n.p.y - o.y).abs() < 1.6 {
                best = (l, Some(n.uid));
            }
        }
        if let Some(u) = best.1 {
            self.hurt_npc(u, 34.0, At::Blast, None, None, "주먹", 0.0);
        }
    }
    pub fn shoot(&mut self) {
        let Some(w) = self.w() else { return };
        if self.me.rel > 0.0 {
            return;
        }
        if self.gun().unwrap().mag < 1 {
            self.me.cd = 0.3;
            self.snd("tick", 0.7);
            return self.reload();
        }
        if self.me.sprint {
            return;
        }
        let ads = self.me.sk > 0.6;
        let auto = w.auto && !self.semi();
        let tube = self.optic().tube;
        let zero = self.zero();
        self.gun_mut().unwrap().mag -= 1;
        let m = &mut self.me;
        m.cast = None;
        m.cd = 60.0 / w.rpm;
        m.kick = true;
        m.vk = 1.0;
        let stab = [1.0, 0.8, 0.6][m.st as usize];
        let sp = if ads { 0.0008 } else { (w.hip * if m.k > 0.6 { 0.45 } else { 1.0 } + m.spread) * stab };
        let (a, b) = (self.rng.r() - 0.5, self.rng.r() - 0.5);
        let m = &self.me;
        let mut d = fwd(m.yaw + a * sp * 2.0 + m.sway.x, m.pitch + b * sp * 2.0 + m.sway.y);
        let head = m.p + Vec3::Y * (m.h - 0.12);
        let mut o = m.cam.translation;
        let own = ads || self.opt.fpp;
        if !own {
            if m.free.length() < 0.02 {
                // 3인칭: 화면 가운데가 가리키는 곳으로 몸에서 쏜다
                let mut t = self.land().ray(o + d * m.dist, d, 300.0) + m.dist;
                for n in self.folk().filter(|n| n.st != St::Dead) {
                    if let Some((h, _)) = hit_body(n.p, n.yaw, n.stance, o, d, t)
                        && h > m.dist
                    {
                        t = h;
                    }
                }
                d = (o + d * t - head).normalize();
            }
            o = head;
        }
        let right = Vec3::new(m.yaw.cos(), 0.0, -m.yaw.sin());
        let cam = m.cam.translation;
        d.y += 9.8 * zero / (2.0 * w.v * w.v);
        d = d.normalize();
        let big = w.snd == "sr";
        if !w.dark {
            self.out.fx.push(if ads {
                Fx::MuzzleAt { p: cam + d * 1.1 - Vec3::Y * 0.09, big }
            } else if self.opt.fpp {
                Fx::MuzzleAt { p: o + d + right * 0.14 - Vec3::Y * 0.12, big }
            } else {
                Fx::Muzzle { who: 0, big }
            });
        }
        self.snd(if w.hush > 0.0 { "hush" } else { w.snd }, 0.9);
        if big {
            self.snd("bolt", 0.8);
        }
        // 첫 발은 얌전하고, 연사가 이어질수록 거칠어진다
        let (j, q) = (self.rng.r() - 0.5, self.rng.r() - 0.5);
        let m = &mut self.me;
        let rs = stab * if m.k > 0.5 { 0.9 } else { 1.1 } * if auto { 0.75 + (m.shots as f32 / 7.0).min(1.0) * 0.4 } else { 1.0 };
        m.jolt = j * if w.auto { 0.012 } else { 0.035 };
        m.kv += w.rv * rs;
        m.kh += ((m.shots as f32 * 0.38 + 1.0).sin() * 0.8 + q * 1.3) * w.rh * rs;
        m.shots += 1;
        m.spread = (m.spread + 0.006).min(0.05);
        if big && tube {
            m.unsc = 0.28;
        }
        let dmg = w.dmg;
        let hear = self.diff().hear * if w.hush > 0.0 { w.hush } else { 1.0 };
        self.spawn_bullet(o, d, w, None, dmg);
        let p = self.me.p;
        for n in self.npcs.iter_mut().flatten().filter(|n| n.st == St::Idle && n.p.distance(p) < hear) {
            n.aware = n.aware.max(0.5);
            n.look = 4.0;
        }
    }

    pub fn step_me(&mut self, dt: f32) {
        let w = self.w();
        let bare = self.bare();
        let semi = self.semi();
        let i = &mut self.inp;
        let m = &mut self.me;
        let (mut x, mut z) = (i.mx, i.my);
        if m.run {
            if z != 0.0 { m.run = false } else { z = -1.0 }
        }
        if m.vault.is_some() {
            (x, z) = (0.0, 0.0);
        }
        let l = x.hypot(z);
        if l > 1.0 {
            x /= l;
            z /= l;
        }
        m.looking = i.alt && !i.scope && !i.aim;
        if !m.looking {
            m.free *= (-dt * 14.0).exp();
        }
        let sc = i.scope && m.nade.is_none() && !bare && m.vault.is_none() && m.rel <= 0.0 && m.unsc <= 0.0;
        let aim = i.aim && !bare || sc;
        m.unsc -= dt;
        m.sprint = i.shift && z < -0.3 && !aim && m.st == 0 && !i.fire && m.cast.is_none();
        let mut sp: f32 = match m.st {
            2 => 1.1,
            1 => 2.7,
            _ if m.sprint => 6.6,
            _ if aim => 2.4,
            _ if m.walk => 1.7,
            _ => 4.4,
        };
        if m.sprint && bare {
            sp *= 1.06;
        }
        if m.cast.is_some() {
            sp *= 0.45;
        }
        if m.boost > 40.0 {
            sp *= 1.06;
        }
        if z > 0.3 {
            sp *= 0.8;
        }
        let land = &self.isle.land;
        let (s, c) = m.yaw.sin_cos();
        let (hx, hz) = (x * c + z * s, -x * s + z * c);
        // 오르막은 느리다
        if m.ground && l > 0.1 {
            let up = land.height(m.p.x + hx * 0.7, m.p.z + hz * 0.7) - land.height(m.p.x, m.p.z);
            if up > 0.15 {
                sp *= (1.12 - up * 0.8).max(0.55);
            }
        }
        let k = ease(dt, if m.ground { 10.0 } else { 2.0 });
        m.v.x = lerp(m.v.x, hx * sp, k);
        m.v.z = lerp(m.v.z, hz * sp, k);
        if std::mem::take(&mut i.jump) && m.ground && m.vault.is_none() {
            if m.st == 2 {
                m.st = 0;
            } else if let Some(v) = vault(land, m.p, m.yaw) {
                m.vault = Some(v);
                i.scope = false;
            } else {
                m.v.y = 5.2;
                m.ground = false;
                m.st = 0;
            }
        }
        let (mut fell, mut wood) = (0.0, false);
        if let Some(v) = &mut m.vault {
            v.t += dt * 1.9;
            let q = v.t.min(1.0);
            m.p = v.from + v.dir * smooth(0.35, 1.0, q) * 1.05;
            m.p.y = lerp(v.from.y, v.top + 0.02, smooth(0.0, 0.6, q));
            m.v = Vec3::ZERO;
            if q >= 1.0 {
                m.vault = None;
                m.st = 1;
                m.ground = true;
            }
        } else {
            m.v.y -= 15.0 * dt;
            m.p += m.v * dt;
            land.push(&mut m.p, 0.32, if m.st > 0 { 1.1 } else { 1.7 });
            let g;
            (g, wood) = land.ground(m.p.x, m.p.z, m.p.y + 0.1);
            if m.p.y <= g || m.ground && m.p.y - g < 0.4 && m.v.y <= 0.0 {
                if m.v.y < -11.0 {
                    fell = (-m.v.y - 11.0) * 7.0;
                }
                m.p.y = g;
                m.v.y = 0.0;
                m.ground = true;
            } else {
                m.ground = false;
            }
        }
        m.h = lerp(m.h, [1.62, 1.12, 0.42][m.st as usize], ease(dt, 9.0));
        m.k = lerp(m.k, aim as u8 as f32, ease(dt, 14.0));
        m.sk = (m.sk + if sc { dt / (0.2 * w.as_ref().map_or(1.0, |w| w.ads)) } else { -dt / 0.13 }).clamp(0.0, 1.0);
        m.lean = lerp(m.lean, i.lean, ease(dt, 10.0));
        // 반동: 튀고 나서 일부만 돌아온다
        let q = (dt * 22.0).min(1.0);
        let (kv, kh) = (m.kv * q, m.kh * q);
        m.kv -= kv;
        m.kh -= kh;
        m.pitch = (m.pitch + kv).min(1.3);
        m.yaw += kh;
        m.rec += kv;
        if m.cd < -0.05 && m.rec > 0.0 {
            let q = m.rec.min(m.rec * dt * 6.0);
            m.pitch -= q * 0.55;
            m.rec -= q;
        }
        if m.cd < -0.3 {
            m.shots = 0;
        }
        m.hold = i.shift && m.sk > 0.5 && m.breath > 0.0;
        m.breath = (m.breath + if m.hold { -dt / 5.0 } else { dt / 7.0 }).clamp(0.0, 1.0);
        let sw = if m.sk > 0.5 { [1.0, 0.55, 0.25][m.st as usize] * if m.hold { 0.12 } else { 1.0 } * w.as_ref().map_or(1.0, |w| w.sway) * 0.0019 } else { 0.0 };
        m.sway = Vec2::new((self.tm * 1.1).cos() * 1.2, (self.tm * 1.7).sin()) * sw;
        m.cd -= dt;
        m.vk = lerp(m.vk, 0.0, ease(dt, 13.0));
        m.spread = (m.spread - dt * 0.05).max((l.min(1.0) * 0.009 + if m.ground { 0.0 } else { 0.03 }).min(0.03));
        m.dip = lerp(m.dip, (m.sprint || m.rel > 0.0 || m.cast.is_some()) as u8 as f32, ease(dt, 10.0));
        m.fist = (m.fist - dt).max(0.0);
        let fire = i.fire;
        if !fire {
            m.held = false;
        }
        if fell > 0.0 {
            self.hurt_me(fell, None, At::Limb);
        }
        if self.me.rel > 0.0 {
            self.me.rel -= dt;
            if self.me.rel <= 0.0
                && let Some(w) = &w
            {
                let n = (w.mag - self.gun().unwrap().mag).min(self.s.n(w.ammo)).max(0);
                self.gun_mut().unwrap().mag += n;
                *self.s.inv.get_mut(w.ammo).unwrap() -= n;
            }
        }
        if fire && self.me.nade.is_none() && self.me.cd <= 0.0 && !self.me.away {
            if w.is_some() {
                if !(semi && self.me.held) {
                    self.shoot();
                    self.me.held = true;
                }
            } else if !self.me.held && self.me.cast.is_none() {
                self.punch();
                self.me.held = true;
            }
        }
        if self.mode != Mode::Play {
            return;
        }
        if let Some(n) = &mut self.me.nade
            && let Some(t) = &mut n.cook
        {
            *t -= dt;
            if *t <= 0.0 {
                *t = 0.0;
                self.drop_nade();
            }
        }
        self.step_cast(dt);
        // 두 총 모두 탄약이 떨어지면 주머니에서 나온다
        let dry = self.gun().is_some() && self.s.guns.iter().flatten().all(|o| o.mag + self.s.n(self::fire(o.id).unwrap().ammo) < 1);
        if dry {
            self.no_ammo += dt;
            if self.no_ammo > 4.0 {
                self.no_ammo = 0.0;
                let a = w.unwrap().ammo;
                *self.s.inv.entry(a).or_default() += 30;
                self.say(format!("주머니에 {} 30발이 더 있었다. 꿈이니까.", nm(a)), 3.0);
            }
        }
        let m = &mut self.me;
        let vs = m.v.x.hypot(m.v.z);
        if m.ground && vs > 0.6 {
            m.bob += vs * dt;
            m.foot += vs * dt;
            if m.foot > if m.sprint { 1.7 } else { 0.95 } {
                m.foot = 0.0;
                let v = if m.st > 0 || m.walk { 0.25 } else if m.sprint { 0.9 } else { 0.55 };
                self.snd(if wood { "stepw" } else { "step" }, v);
            }
        }
        self.me.scan -= dt;
        if self.me.scan < 0.0 {
            self.me.scan = 0.12;
            self.near = self.find_item();
        }
    }
    fn step_cast(&mut self, dt: f32) {
        if let Some((k, t, _)) = &mut self.me.cast {
            *t -= dt;
            if *t <= 0.0 {
                let k = *k;
                self.me.cast = None;
                self.snd("pick", 0.8);
                match k {
                    Cast::Rev(u) => {
                        let (p, t) = (self.me.p, self.rng.pick(say::PAL_UP));
                        if let Some(n) = self.find_mut(u).filter(|n| n.st == St::Down && n.p.distance(p) < 3.0) {
                            n.st = St::Follow;
                            n.t = 0.0;
                            n.hp = 55.0;
                            n.stance = 0;
                            n.say = (t.into(), 3.0);
                        }
                    }
                    Cast::Use(id) => {
                        *self.s.inv.get_mut(id).unwrap() -= 1;
                        let m = &mut self.me;
                        match id {
                            "medkit" => m.hp = 100.0,
                            "kit" => m.hp = m.hp.max(75.0),
                            "bandage" => m.hp = (m.hp + 25.0).min(75.0),
                            _ => m.boost = (m.boost + 45.0).min(100.0),
                        }
                    }
                }
            }
        }
        let m = &mut self.me;
        if m.boost > 0.0 {
            m.boost -= dt * 0.7;
            m.hp = (m.hp + dt * 1.6).min(100.0);
        }
    }

    pub fn step_cam(&mut self, dt: f32) {
        let mag = self.magnify();
        let land = &self.isle.land;
        let m = &mut self.me;
        if self.mode == Mode::Title {
            // 총을 들고 낙하산을 올려다보는 장면
            let a = 0.5 + (self.tm * 0.15).sin() * 0.12;
            let p = m.p;
            let c = p + Vec3::new(a.sin() * 3.1, 1.35, a.cos() * 3.1);
            m.cam = Transform::from_translation(c).looking_at(p + Vec3::new(-1.1, 1.5, -1.0), Vec3::Y);
            m.fov = 52.0;
            return;
        }
        let dead = self.mode == Mode::Dead;
        if dead {
            m.dead_t += dt;
        }
        let fpp = self.opt.fpp && !dead;
        let z = smooth(0.0, 1.0, m.sk);
        let q = if fpp { 1.0 } else { z };
        let (vy, pit) = (m.yaw + m.free.x, m.pitch + m.free.y);
        let f = fwd(vy, pit);
        let side = Vec3::new(vy.cos(), 0.0, -vy.sin());
        let piv = m.p + Vec3::Y * (m.h + 0.06);
        let lx = m.lean * 0.42;
        let l2 = lx.min(land.ray(piv, side, 1.0) - 0.15).max(0.15 - land.ray(piv, -side, 1.0));
        let head = piv + side * l2 + Vec3::new(f.x, 0.0, f.z) * if m.st == 2 { 0.45 } else { 0.08 };
        let mut pos = head;
        if q < 1.0 {
            let sd = (lerp(0.62, 0.48, m.k) + lx).min(land.ray(piv, side, 1.4) - 0.15);
            let mut tp = piv + Vec3::Y * lerp(0.12, 0.02, m.k) + side * sd;
            let want = if m.st == 2 { 2.3 } else { lerp(2.7, 1.3, m.k) };
            let d = (land.ray(tp, -f, want + 0.25) - 0.25).max(0.25);
            m.dist = if d < m.dist { d } else { lerp(m.dist, d, ease(dt, 9.0)) };
            tp -= f * m.dist;
            tp.y = tp.y.max(land.height(tp.x, tp.z) + 0.18);
            pos = tp.lerp(head, q);
        }
        let mut rot = Quat::from_euler(EulerRot::YXZ, vy + m.sway.x, pit + m.sway.y, -m.lean * 0.06 * (1.0 - q * 0.3) + m.jolt * m.vk);
        if dead {
            pos.y += m.dead_t.min(1.6);
            rot = Quat::from_euler(EulerRot::YXZ, vy, -0.5, 0.0);
        }
        m.cam = Transform::from_translation(pos).with_rotation(rot);
        let base = if fpp { 78.0 } else { 72.0 };
        let ads = (2.0 * (0.49f32.tan() / mag).atan()).to_degrees() * if m.hold { 0.9 } else { 1.0 };
        let fov = lerp(lerp(base, base * if fpp { 0.86 } else { 0.72 }, m.k) + if m.sprint { 4.0 } else { 0.0 }, ads, z);
        m.fov = if m.sk > 0.0 { fov } else { lerp(m.fov, fov, (dt * 12.0).min(1.0)) };
    }
}
