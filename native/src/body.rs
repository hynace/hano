//! 사람 몸. 구워 둔 걷기/달리기 동작을 섞고, 그 위에 총 잡는 자세를 IK로 얹는다.
use crate::{
    game::{lerp, smooth},
    world::{Blob, Span},
};
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize)]
struct BoneFile {
    name: String,
    parent: i32,
    p: [f32; 3],
    q: [f32; 4],
    s: [f32; 3],
}
#[derive(Deserialize)]
struct ClipFile {
    frames: usize,
    dur: f32,
    d: Span,
}
#[derive(Deserialize)]
struct SkelFile {
    bones: Vec<BoneFile>,
    clips: HashMap<String, ClipFile>,
    rests: Vec<Vec<[f32; 3]>>,
    hip0: f32,
}
pub struct Clip {
    frames: usize,
    dur: f32,
    d: Vec<(Quat, Vec3)>,
}
#[derive(Resource)]
pub struct Skel {
    pub names: Vec<String>,
    parent: Vec<i32>,
    rest: Vec<Transform>,
    clips: [Clip; 3],
    /// 인물마다 다른 뼈 길이
    rests: Vec<Vec<Vec3>>,
    hips: usize,
    hip0: f32,
    pub id: HashMap<String, usize>,
}
pub fn clean(n: &str) -> String {
    n.trim_start_matches("mixamorig").trim_start_matches(':').to_string()
}
impl Skel {
    pub fn load(json: &[u8], blob: &Blob) -> Self {
        let f: SkelFile = serde_json::from_slice(json).unwrap();
        let n = f.bones.len();
        let clip = |k: &str| {
            let c = &f.clips[k];
            let v = blob.f(c.d);
            assert_eq!(v.len(), c.frames * n * 7);
            Clip { frames: c.frames, dur: c.dur, d: v.chunks_exact(7).map(|a| (Quat::from_xyzw(a[0], a[1], a[2], a[3]), Vec3::new(a[4], a[5], a[6]))).collect() }
        };
        let names: Vec<String> = f.bones.iter().map(|b| clean(&b.name)).collect();
        Skel {
            id: names.iter().enumerate().map(|(i, s)| (s.clone(), i)).collect(),
            parent: f.bones.iter().map(|b| b.parent).collect(),
            rest: f.bones.iter().map(|b| Transform { translation: b.p.into(), rotation: Quat::from_array(b.q), scale: b.s.into() }).collect(),
            hips: names.iter().position(|n| n == "Hips").unwrap(),
            hip0: f.hip0,
            rests: f.rests.iter().map(|r| r.iter().map(|&p| p.into()).collect()).collect(),
            clips: [clip("Idle"), clip("Walk"), clip("Run")],
            names,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Hold {
    Aim,
    Low,
    #[default]
    Back,
    /// 낙하산 줄을 잡은 자세
    Hang,
    /// 손 흔들기
    Wave,
    /// 신호탄이나 수류탄을 치켜든 자세
    Wind,
    Punch,
}
/// 그 프레임에 취할 자세. vx, vz는 몸 기준 속도(앞이 -z)
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub vx: f32,
    pub vz: f32,
    pub stance: u8,
    pub hold: Hold,
    pub slot: usize,
    pub lean: f32,
}
/// 총에서 손이 닿는 자리
#[derive(Clone, Default)]
pub struct Grip {
    pub r: Vec<Vec3>,
    pub l: Vec<Vec3>,
    pub roll: [f32; 2],
}

#[derive(Component)]
pub struct Body {
    pub who: usize,
    pub bones: Vec<Option<Entity>>,
    pub local: Vec<Transform>,
    glob: Vec<GlobalTransform>,
    pub root: Transform,
    pub gun: Transform,
    pub gun_shown: bool,
    pub grip: Grip,
    time: [f32; 3],
    k: f32,
    cr: f32,
    pr: f32,
    leg: f32,
    sp: f32,
    roll: f32,
    lean: f32,
    pub fall: f32,
    pub kick: f32,
    wave: f32,
    dt: f32,
}

fn damp(dt: f32, r: f32) -> f32 {
    1.0 - (-dt * r).exp()
}
impl Body {
    pub fn new(sk: &Skel, who: usize, grip: Grip, phase: f32) -> Self {
        Body {
            who,
            bones: Vec::new(),
            local: sk.rest.clone(),
            glob: vec![GlobalTransform::IDENTITY; sk.rest.len()],
            root: Transform::default(),
            gun: Transform::default(),
            gun_shown: true,
            grip,
            time: [phase; 3],
            k: 0.0,
            cr: 0.0,
            pr: 0.0,
            leg: 0.0,
            sp: 0.0,
            roll: 0.0,
            lean: 0.0,
            fall: 0.0,
            kick: 0.0,
            wave: 0.0,
            dt: 0.0,
        }
    }
    fn fk(&mut self, sk: &Skel, from: usize) {
        for i in from..self.local.len() {
            let p = if sk.parent[i] < 0 { GlobalTransform::from(self.root) } else { self.glob[sk.parent[i] as usize] };
            self.glob[i] = p * self.local[i];
        }
    }
    fn at(&self, b: usize) -> Vec3 {
        self.glob[b].translation()
    }
    /// 월드 기준 회전을 뼈에 얹는다
    fn turn(&mut self, sk: &Skel, b: usize, q: Quat) {
        let pr = if sk.parent[b] < 0 { self.root.rotation } else { self.glob[sk.parent[b] as usize].rotation() };
        self.local[b].rotation = (pr.inverse() * q * pr * self.local[b].rotation).normalize();
        self.fk(sk, b);
    }
    fn rot(&mut self, sk: &Skel, b: &str, axis: Vec3, a: f32) {
        if a.abs() > 1e-4 {
            self.turn(sk, sk.id[b], Quat::from_axis_angle(axis, a));
        }
    }
    fn point(&mut self, sk: &Skel, b: usize, child: usize, to: Vec3) {
        let p = self.at(b);
        let (a, c) = ((self.at(child) - p).normalize_or_zero(), (to - p).normalize_or_zero());
        if a != Vec3::ZERO && c != Vec3::ZERO {
            self.turn(sk, b, Quat::from_rotation_arc(a, c));
        }
    }
    fn ik(&mut self, sk: &Skel, limb: [&str; 3], to: Vec3, pole: Vec3) {
        let [a, b, c] = limb.map(|n| sk.id[n]);
        let (pa, pb, pc) = (self.at(a), self.at(b), self.at(c));
        let (la, lb) = (pa.distance(pb), pb.distance(pc));
        let v = to - pa;
        let (d, dir) = (v.length().clamp(0.05, la + lb - 0.004), v.normalize_or_zero());
        let cs = ((la * la + d * d - lb * lb) / (2.0 * la * d)).clamp(-1.0, 1.0);
        let po = (pole - dir * pole.dot(dir)).normalize_or_zero();
        let e = pa + dir * cs * la + po * (1.0 - cs * cs).sqrt() * la;
        self.point(sk, a, b, e);
        self.point(sk, b, c, pa + dir * d);
    }
    fn curl(&mut self, sk: &Skel, a: f32) {
        for s in ["Right", "Left"] {
            for f in ["Index", "Middle", "Ring", "Pinky"] {
                for i in 1..4 {
                    if let Some(&b) = sk.id.get(&format!("{s}Hand{f}{i}")) {
                        self.local[b].rotation = Quat::from_rotation_x(a * if i == 1 { 0.75 } else { 1.0 });
                    }
                }
            }
        }
    }

    pub fn update(&mut self, sk: &Skel, dt: f32, o: &Pose) {
        self.dt = dt;
        let k = damp(dt, 11.0);
        let sp = o.vx.hypot(o.vz);
        let back = o.vz > 0.3 && sp > 0.3;
        self.sp = lerp(self.sp, sp, k);
        self.cr = lerp(self.cr, (o.stance == 1) as u8 as f32, k);
        self.pr = lerp(self.pr, (o.stance == 2) as u8 as f32, damp(dt, 7.0));
        self.kick = lerp(self.kick, 0.0, damp(dt, 16.0));
        self.lean = lerp(self.lean, o.lean, k);
        let mut ly = 0.0;
        if sp > 0.4 {
            ly = if back { o.vx.atan2(o.vz) } else { (-o.vx).atan2(-o.vz) }.clamp(-1.2, 1.2);
        }
        self.leg = lerp(self.leg, ly, k);
        // 서기, 걷기, 달리기를 속도에 맞춰 섞는다
        let (run, mv) = (smooth(2.6, 5.6, self.sp), smooth(0.1, 1.2, self.sp));
        let w = [1.0 - mv, mv * (1.0 - run), mv * run];
        let dir = if back { -1.0 } else { 1.0 };
        let sc = [1.0, dir * (self.sp / 1.6).clamp(0.5, 2.1), dir * (self.sp / 5.2).clamp(0.6, 1.5)];
        for c in 0..3 {
            self.time[c] = (self.time[c] + dt * sc[c]).rem_euclid(sk.clips[c].dur);
        }
        for b in 0..self.local.len() {
            let (mut q, mut p, mut tot) = (Quat::IDENTITY, Vec3::ZERO, 0.0);
            for c in 0..3 {
                if w[c] < 1e-3 {
                    continue;
                }
                let cl = &sk.clips[c];
                let f = self.time[c] / cl.dur * cl.frames as f32;
                let (i, t, n) = (f as usize % cl.frames, f.fract(), self.local.len());
                let (a, z) = (cl.d[i * n + b], cl.d[(i + 1) % cl.frames * n + b]);
                let (cq, cp) = (a.0.lerp(z.0, t), a.1.lerp(z.1, t));
                tot += w[c];
                let s = w[c] / tot;
                q = if tot == w[c] { cq } else { q.lerp(cq, s) };
                p = p.lerp(cp, s);
            }
            self.local[b].rotation = q;
            // 키가 달라도 같은 동작을 쓰도록 골반 높이만 맞춘다
            let rest = sk.rests[self.who][b];
            self.local[b].translation = if b == sk.hips { p * rest.length() / sk.hip0 } else { rest };
        }
        let (pr, up) = (self.pr, Vec3::Y);
        let f = Vec3::new(-o.yaw.sin(), 0.0, -o.yaw.cos());
        let rt = Vec3::new(o.yaw.cos(), 0.0, -o.yaw.sin());
        self.root.translation = o.pos;
        let mut e = Vec3::new(-pr * 1.5, o.yaw + self.leg * (1.0 - pr), 0.0);
        if pr > 0.01 {
            self.root.translation += f * -pr * 0.95 + up * pr * 0.17;
        }
        if self.fall > 0.0 {
            e.x = self.fall * 1.5;
            e.z = self.fall * 0.3;
            self.root.translation.y += self.fall * 0.12;
        }
        self.root.rotation = Quat::from_euler(EulerRot::YXZ, e.y, e.x, e.z);
        self.fk(sk, 0);
        const LL: [&str; 3] = ["LeftUpLeg", "LeftLeg", "LeftFoot"];
        const RL: [&str; 3] = ["RightUpLeg", "RightLeg", "RightFoot"];
        if self.cr > 0.02 && pr < 0.5 && self.fall == 0.0 {
            let fl = self.at(sk.id["LeftFoot"]) + f * 0.16 * self.cr;
            let fr = self.at(sk.id["RightFoot"]) - f * 0.14 * self.cr;
            let pole = f + up * 0.2;
            self.root.translation.y -= self.cr * 0.42;
            self.fk(sk, 0);
            self.ik(sk, LL, fl, pole);
            self.ik(sk, RL, fr, pole);
        }
        if self.fall > 0.0 {
            self.gun_shown = self.fall < 0.3;
            return;
        }
        self.gun_shown = true;
        let aim = o.hold == Hold::Aim;
        let armed = matches!(o.hold, Hold::Aim | Hold::Low);
        self.k = lerp(self.k, aim as u8 as f32, damp(dt, 13.0));
        if pr < 0.5 {
            self.rot(sk, "Spine", up, -self.leg * 0.5);
            self.rot(sk, "Spine1", up, -self.leg * 0.5 - if armed { 0.32 } else { 0.0 });
            self.rot(sk, "Spine1", rt, o.pitch * 0.5 * if armed { 1.0 } else { 0.3 } - self.cr * 0.22);
            self.rot(sk, "Spine", f, self.lean * 0.42);
            if armed {
                self.rot(sk, "Neck", up, 0.3);
            }
            self.rot(sk, "Head", rt, o.pitch * 0.4 + self.cr * 0.15);
        } else {
            self.rot(sk, "Neck", rt, 0.55);
            self.rot(sk, "Head", rt, 0.5 + o.pitch * 0.3);
        }
        if self.grip.r.is_empty() {
            self.gun_shown = false;
            self.arms(sk, o, f, rt);
            return;
        }
        if armed {
            let sl = o.slot.min(self.grip.r.len() - 1);
            self.roll = lerp(self.roll, self.grip.roll[sl.min(1)], damp(dt, 12.0));
            let q = self.k;
            let mut sh = (self.at(sk.id["RightArm"]) + self.at(sk.id["LeftArm"])) * 0.5;
            let rq = Quat::from_euler(EulerRot::YXZ, o.yaw + lerp(0.62, 0.0, q), lerp(-0.5, o.pitch, q), self.roll * q + self.lean * 0.3);
            let gf = rq * Vec3::NEG_Z;
            if pr > 0.5 {
                sh = o.pos + f * 0.42 + up * 0.36;
            }
            let grip = sh + rt * lerp(0.13, 0.11, q) + f * 0.2 + up * lerp(-0.27, 0.0, q) + gf * (0.06 * q - self.kick * 0.05);
            let (r, l) = (self.grip.r[sl], self.grip.l[sl.min(self.grip.l.len() - 1)]);
            self.gun = Transform { translation: grip - rq * r * 0.9, rotation: rq, scale: Vec3::ONE };
            let (hr, hl) = (self.gun * (r + Vec3::new(0.015, 0.0, 0.075)), self.gun * (l + Vec3::new(-0.03, -0.045, 0.06)));
            self.ik(sk, ["RightArm", "RightForeArm", "RightHand"], hr, Vec3::NEG_Y + rt * 0.5);
            self.ik(sk, ["LeftArm", "LeftForeArm", "LeftHand"], hl, Vec3::NEG_Y - rt * 0.35);
            self.curl(sk, 1.0);
        } else {
            let q = Quat::from_euler(EulerRot::YXZ, o.yaw, -pr * 1.5, 0.0);
            let s = self.at(sk.id["Spine2"]);
            self.gun = Transform {
                translation: s + q * Vec3::new(0.02, -0.02, 0.21),
                rotation: q * Quat::from_rotation_x(1.35) * Quat::from_euler(EulerRot::XYZ, 0.0, 0.5, 1.57),
                scale: Vec3::ONE,
            };
        }
        self.arms(sk, o, f, rt);
    }
    /// 총을 쥐지 않은 팔 동작
    fn arms(&mut self, sk: &Skel, o: &Pose, f: Vec3, rt: Vec3) {
        const RA: [&str; 3] = ["RightArm", "RightForeArm", "RightHand"];
        const LA: [&str; 3] = ["LeftArm", "LeftForeArm", "LeftHand"];
        let up = Vec3::Y;
        let (r, l) = (self.at(sk.id["RightArm"]), self.at(sk.id["LeftArm"]));
        match o.hold {
            Hold::Hang => {
                let c = o.pos + up * 2.05;
                self.ik(sk, RA, c + rt * 0.3, rt);
                self.ik(sk, LA, c - rt * 0.3, -rt);
                self.curl(sk, 1.2);
            }
            Hold::Punch => {
                let out = up * -0.4 + rt * 0.6;
                self.ik(sk, RA, r + f * 0.56 - rt * 0.12, out);
                self.ik(sk, LA, l + f * 0.26 + up * 0.02, out - rt * 1.2);
                self.curl(sk, 1.5);
            }
            Hold::Wave | Hold::Wind => {
                self.wave = (self.wave + self.dt * 9.0) % std::f32::consts::TAU;
                let wave = o.hold == Hold::Wave;
                let w = if wave { self.wave.sin() * 0.24 } else { -0.05 };
                self.ik(sk, RA, r + rt * (0.14 + w) + f * if wave { 0.12 } else { -0.08 } + up * 0.5, rt + f * 0.4);
            }
            _ => {}
        }
    }
    /// 오른손 자리
    pub fn hand(&self, sk: &Skel) -> Vec3 {
        self.at(sk.id["RightHand"])
    }
}
