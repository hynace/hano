//! 섬 만들기: 지형, 마을, 집, 길, 숲. 웹 버전 world.js와 같은 난수, 같은 순서라 씨앗이 같으면 같은 섬이 나온다.
use crate::{
    data::{Chapter, Id, Prop},
    world::{Land, Solid},
};
use bevy::prelude::*;
use std::collections::HashMap;

pub struct Rnd(i32);
impl Rnd {
    pub fn new(s: f64) -> Self {
        Rnd(s.trunc().rem_euclid(4294967296.0) as u32 as i32)
    }
    pub fn r(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6D2B79F5);
        let s = self.0;
        let u = |v: i32, k: u32| ((v as u32) >> k) as i32;
        let mut t = (s ^ u(s, 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ u(t, 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ u(t, 14)) as u32) as f64 / 4294967296.0
    }
}
fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn smooth(a: f64, b: f64, x: f64) -> f64 {
    let x = ((x - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
const N: usize = 160;
const SIZE: f64 = 600.0;
const C: f64 = SIZE / N as f64;
const TAU: f64 = 6.283;

/// 재질 하나로 묶은 면들
#[derive(Default)]
pub struct Buck {
    pub p: Vec<[f32; 3]>,
    pub n: Vec<[f32; 3]>,
    pub u: Vec<[f32; 2]>,
    pub i: Vec<u32>,
}
#[derive(Clone, Copy)]
struct Pad {
    x: f64,
    z: f64,
    w: f64,
    d: f64,
    y: f64,
    big: bool,
    two: bool,
}
type V = [f64; 3];
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn neg(a: V) -> V {
    [-a[0], -a[1], -a[2]]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: V) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
fn unit(a: V, l: f64) -> V {
    let k = l / len(a).max(1e-12);
    [a[0] * k, a[1] * k, a[2] * k]
}
#[derive(Clone, Copy)]
struct Hole {
    a: f64,
    b: f64,
    lo: f64,
    hi: f64,
}
pub struct Island {
    pub land: Land,
    pub buck: HashMap<Id, Buck>,
    pub props: Vec<(Id, Transform)>,
    /// 전나무, 참나무, 덤불
    pub trees: [Vec<Transform>; 3],
    /// 640x640 RGBA
    pub map: Vec<u8>,
    pub sun: Vec3,
    /// 들판의 문(가운데), 배(놓인 자리)
    pub door: Option<Vec3>,
    pub boat: Option<Vec3>,
}
pub const MAP_PX: usize = 640;

/// 큰 산과 골짜기, 능선, 잔언덕을 겹친다. 낮은 곳은 바닥이 납작해지지 않게 완만히 누른다
pub fn base(s: f64, x: f64, z: f64) -> f64 {
    let mut b = 13.0 + 12.0 * (x * 0.017 + s).sin() * (z * 0.015 + s * 0.5).cos() + 6.5 * (x * 0.034 + z * 0.027 + s).sin() + 7.0 * (0.5 - (x * 0.031 - z * 0.026 + s * 1.7).sin().abs()) + 1.6 * (x * 0.08 + s).sin() * (z * 0.07 + s).sin() + 0.5 * (x * 0.11 + s).sin() * (z * 0.09).sin();
    if b < 5.0 {
        b = 1.6 + 3.4 * ((b - 5.0) / 3.4).exp();
    }
    lerp(b, -7.0, smooth(182.0, 246.0, x.hypot(z)))
}

/// 새 게임마다 다른 섬. 출발점에서 목적지까지 마을이 징검다리처럼 놓여 파밍 길이 된다
pub fn shuffle(c: &Chapter, seed: i64) -> Chapter {
    let mut g = Rnd::new((seed as i32 ^ (c.seed * 7919.0) as i32) as f64);
    let mut r = || g.r();
    let mut o = c.clone();
    o.seed = 1.0 + r() * 900.0;
    if c.prop == Prop::Boat {
        for _ in 0..400 {
            let h = base(o.seed, c.goal[0], c.goal[1]);
            if h > 1.0 && h < 2.2 && base(o.seed, 0.0, -178.0) < 6.0 {
                break;
            }
            o.seed = 1.0 + r() * 900.0;
        }
    }
    if c.survive > 0.0 {
        let (s, k) = (r() * 6.28).sin_cos();
        for v in &mut o.villages {
            *v = [v[0] * k - v[1] * s, v[0] * s + v[1] * k, v[2]];
        }
        return o;
    }
    for z in &mut o.zones {
        z[1] = (z[1] * 1.7).round(); // 파밍할 시간
    }
    let boat = c.prop == Prop::Boat;
    let a = if boat { -std::f64::consts::FRAC_PI_2 } else { r() * 6.28 };
    let b = a + std::f64::consts::PI + (r() - 0.5) * 1.1;
    let gd = c.goal[0].hypot(c.goal[1]);
    if !boat {
        o.goal = [a.cos() * gd, a.sin() * gd];
    }
    o.start = [b.cos() * 188.0, b.sin() * 188.0];
    let (dx, dz) = (o.goal[0] - o.start[0], o.goal[1] - o.start[1]);
    let l = dx.hypot(dz);
    let mut v: Vec<[f64; 3]> = vec![];
    let mut side = if r() < 0.5 { 1.0 } else { -1.0 };
    for (i, t) in [0.17, 0.38, 0.6, 0.82].into_iter().enumerate() {
        for _ in 0..40 {
            let w = side * if i > 0 { 25.0 + r() * 65.0 } else { r() * 14.0 };
            let u = t + (r() - 0.5) * 0.07;
            let (x, z) = (o.start[0] + dx * u - dz / l * w, o.start[1] + dz * u + dx / l * w);
            if x.hypot(z) > if i > 0 { 145.0 } else { 150.0 } || (x - o.goal[0]).hypot(z - o.goal[1]) < 48.0 || v.iter().any(|q| (q[0] - x).hypot(q[1] - z) < 62.0) {
                side = -side;
                continue;
            }
            v.push([x, z, if i > 0 { 3.0 + (r() * 3.0).floor() } else { 4.0 }]);
            side = -side;
            break;
        }
    }
    if !c.notes.is_empty() {
        o.notes = (0..c.notes.len()).map(|i| {
            let q = v[(i + 1) % v.len()];
            [q[0] + if i + 1 >= v.len() { 7.0 } else { 0.0 }, q[1]]
        }).collect();
    }
    o.villages = v;
    o
}

struct Gen {
    r: Rnd,
    land: Land,
    buck: HashMap<Id, Buck>,
    props: Vec<(Id, Transform)>,
    trees: [Vec<Transform>; 3],
    road: Vec<[f64; 2]>,
}

fn h64(h: &[f32], x: f64, z: f64) -> f64 {
    let u = ((x + SIZE / 2.0) / C).clamp(0.0, N as f64 - 0.001);
    let v = ((z + SIZE / 2.0) / C).clamp(0.0, N as f64 - 0.001);
    let (a, b, k) = (u.fract(), v.fract(), v as usize * (N + 1) + u as usize);
    let [p, q, s, t] = [h[k], h[k + 1], h[k + N + 1], h[k + N + 2]].map(|v| v as f64);
    if a + b < 1.0 { p + (q - p) * a + (s - p) * b } else { t + (s - t) * (1.0 - a) + (q - t) * (1.0 - b) }
}
fn road_d(road: &[[f64; 2]], x: f64, z: f64) -> f64 {
    let mut m = 99f64;
    for (i, w) in road.windows(2).enumerate() {
        let ([ax, az], [bx, bz]) = (w[0], w[1]);
        let (dx, dz) = (bx - ax, bz - az);
        let l = dx * dx + dz * dz;
        let t = (((x - ax) * dx + (z - az) * dz) / if l == 0.0 { 1.0 } else { l }).clamp(0.0, 1.0);
        let w = (t * 9.0 + i as f64).sin() * 5.0 * (t * 3.14).sin();
        m = m.min((x - ax - dx * t + w).hypot(z - az - dz * t));
    }
    m
}

pub fn build(ch: &Chapter) -> Island {
    let mut g = Gen { r: Rnd::new(ch.seed), land: Land::default(), buck: HashMap::new(), props: vec![], trees: Default::default(), road: vec![] };
    let s = ch.seed;
    // 집터를 먼저 잡고 그 자리를 평평하게 만든다
    let mut pads: Vec<Pad> = vec![];
    for &[vx, vz, n] in &ch.villages {
        for i in 0..n as usize {
            for _ in 0..60 {
                let r = &mut g.r;
                let big = i == 2;
                let two = !big && r.r() < 0.45;
                let w = if big { 15.0 } else { 8.5 + r.r() * 2.5 };
                let d = if big { 10.0 } else { 7.5 + r.r() * 2.0 };
                let a = r.r() * TAU;
                let q = if n > 1.0 { 9.0 + r.r() * 24.0 } else { 0.0 };
                let round = |v: f64| (v + 0.5).floor();
                let (x, z) = (round(vx + a.cos() * q), round(vz + a.sin() * q));
                if pads.iter().any(|p| (p.x - x).abs() < (p.w + w) / 2.0 + 4.0 && (p.z - z).abs() < (p.d + d) / 2.0 + 4.0) || ch.notes.iter().any(|t| (t[0] - x).abs() < w / 2.0 + 2.0 && (t[1] - z).abs() < d / 2.0 + 2.0) {
                    continue;
                }
                pads.push(Pad { x, z, w, d, y: 0.0, big, two });
                break;
            }
        }
    }
    // 이웃한 집끼리는 높이 차이를 줄여 계단식 마을로 만든다
    let mut flat = pads.clone();
    let mut spots = vec![ch.start];
    if ch.prop != Prop::Boat {
        spots.push(ch.goal);
    }
    spots.extend(&ch.notes);
    flat.extend(spots.iter().map(|q| Pad { x: q[0], z: q[1], w: 3.0, d: 3.0, y: 0.0, big: false, two: false }));
    for p in &mut flat {
        p.y = base(s, p.x, p.z);
    }
    let n = flat.len();
    for _ in 0..60 {
        for a in 0..n {
            for b in 0..n {
                if a == b {
                    continue;
                }
                let (p, q) = (flat[a], flat[b]);
                let gap = ((p.x - q.x).abs() - (p.w + q.w) / 2.0).max(0.0).hypot(((p.z - q.z).abs() - (p.d + q.d) / 2.0).max(0.0));
                let e = p.y - q.y - (gap - 7.0).max(0.0) * 0.45;
                if e > 0.0 {
                    flat[a].y -= e / 2.0;
                    flat[b].y += e / 2.0;
                }
            }
        }
    }
    for (p, f) in pads.iter_mut().zip(&flat) {
        p.y = f.y;
    }
    g.road = std::iter::once(ch.start).chain(ch.villages.iter().map(|v| [v[0], v[1]])).chain([ch.goal]).collect();
    let rect = |x: f64, z: f64, p: &Pad, m: f64| ((x - p.x).abs() - p.w / 2.0 - m).max(0.0).hypot(((z - p.z).abs() - p.d / 2.0 - m).max(0.0));
    let at = |i: usize| i as f64 * C - SIZE / 2.0;
    let mut h = vec![0f32; (N + 1) * (N + 1)];
    for j in 0..=N {
        for i in 0..=N {
            let (x, z) = (at(i), at(j));
            let mut y = base(s, x, z);
            let (mut top, mut sw, mut sy) = (0f64, 0.0, 0.0);
            for p in &flat {
                let q = rect(x, z, p, 2.0);
                let k = 1.0 - smooth(1.9, 15.0, q);
                if k <= 0.0 {
                    continue;
                }
                let u = k / (0.0001 + (q - 1.9).max(0.0).powi(2));
                top = top.max(k);
                sw += u;
                sy += u * p.y;
            }
            if sw > 0.0 {
                y = lerp(y, sy / sw, top);
            }
            h[j * (N + 1) + i] = y as f32;
        }
    }
    // 풀, 마른 풀, 모래, 흙의 비율
    let mut splat = vec![0f32; (N + 1) * (N + 1) * 4];
    for j in 0..=N {
        for i in 0..=N {
            let (x, z, k) = (at(i), at(j), j * (N + 1) + i);
            let y = h[k] as f64;
            let sand = smooth(2.6, 1.2, y);
            let mut d = smooth(3.6, 1.2, road_d(&g.road, x, z));
            for q in &pads {
                d = d.max(smooth(3.0, 0.0, rect(x, z, q, 0.0)) * 0.8);
            }
            let e = |o: usize| h[o] as f64 - y;
            let sl = e(if i < N { k + 1 } else { k - 1 }).hypot(e(if j < N { k + N + 1 } else { k - N - 1 })) / C;
            let dry = (ch.dry + 0.55 * (x * 0.045 + s).sin() * (z * 0.038 + s * 2.0).sin()).clamp(0.0, 1.0);
            splat[k * 4..k * 4 + 4].copy_from_slice(&[(1.0 - dry) as f32, dry as f32, sand as f32, (d.max(smooth(0.5, 0.85, sl)) * (1.0 - sand)) as f32]);
        }
    }
    g.land.n = N;
    g.land.size = SIZE as f32;
    g.land.rim = 212.0;
    g.land.h = h;
    g.land.splat = splat;
    let on = |g: &Gen, q: [f64; 2]| Vec3::new(q[0] as f32, h64(&g.land.h, q[0], q[1]) as f32, q[1] as f32);
    g.land.goal = on(&g, ch.goal);
    g.land.start = on(&g, ch.start);
    for p in &pads {
        g.house(p);
    }
    g.scatter(ch, &pads);
    let (gx, gz) = (ch.goal[0], ch.goal[1]);
    let (mut door, mut boat) = (None, None);
    match ch.prop {
        Prop::Tower => g.tower(gx, gz),
        Prop::Door => {
            let y = g.h(gx, gz);
            g.block("wood", [gx - 0.75, y - 0.4, gz - 0.12], [gx - 0.55, y + 2.45, gz + 0.12], true);
            g.block("wood", [gx + 0.55, y - 0.4, gz - 0.12], [gx + 0.75, y + 2.45, gz + 0.12], true);
            g.block("wood", [gx - 0.75, y + 2.25, gz - 0.12], [gx + 0.75, y + 2.5, gz + 0.12], true);
            door = Some(Vec3::new(gx as f32, y as f32, gz as f32));
        }
        Prop::Boat => boat = Some(g.pier(gx, gz)),
        Prop::Bed => g.bed(gx, gz),
    }
    if ch.bed {
        g.bed(ch.start[0] + 3.0, ch.start[1] + 1.5);
    }
    let map = g.draw_map(&pads);
    let (th, ph) = (ch.sun_uv[1] * std::f64::consts::PI, ch.sun_uv[0] * std::f64::consts::TAU);
    let sun = Vec3::new((-ph.cos() * th.sin()) as f32, th.cos().max(0.42) as f32, (ph.sin() * th.sin()) as f32).normalize();
    Island { land: g.land, buck: g.buck, props: g.props, trees: g.trees, map, sun, door, boat }
}

fn tf(x: f64, y: f64, z: f64, ry: f64, s: Vec3) -> Transform {
    Transform { translation: Vec3::new(x as f32, y as f32, z as f32), rotation: Quat::from_rotation_y(ry as f32), scale: s }
}

impl Gen {
    fn h(&self, x: f64, z: f64) -> f64 {
        h64(&self.land.h, x, z)
    }
    fn quad(&mut self, mat: Id, v: [V; 4], uv: Option<[[f64; 2]; 4]>) {
        let k = self.buck.entry(mat).or_default();
        let n = unit(cross(sub(v[1], v[0]), sub(v[3], v[0])), 1.0);
        let o = k.p.len() as u32;
        for (j, q) in v.iter().enumerate() {
            k.p.push(q.map(|c| c as f32));
            k.n.push(n.map(|c| c as f32));
            let e = 2.2;
            let t = match uv {
                Some(u) => u[j],
                None if n[1].abs() > 0.75 => [q[0] / e, q[2] / e],
                None if n[0].abs() > n[2].abs() => [q[2] / e, q[1] / e],
                None => [q[0] / e, q[1] / e],
            };
            // Bevy는 v가 아래로 간다
            k.u.push([t[0] as f32, 1.0 - t[1] as f32]);
        }
        k.i.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
    }
    fn block(&mut self, mat: Id, a: V, b: V, solid: bool) {
        let ([x0, y0, z0], [x1, y1, z1]) = (a, b);
        for v in [
            [[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]],
            [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
            [[x0, y1, z1], [x1, y1, z1], [x1, y1, z0], [x0, y1, z0]],
            [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
            [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
            [[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]],
        ] {
            self.quad(mat, v, None);
        }
        if solid {
            self.solid(a, b, mat == "wood");
        }
    }
    fn solid(&mut self, a: V, b: V, wood: bool) {
        self.land.add(Solid { r: 0.0, x: 0.0, z: 0.0, a: a.map(|v| v as f32), b: b.map(|v| v as f32), wood, tree: false });
    }
    fn round(&mut self, x: f64, z: f64, r: f64, y0: f64, y1: f64, tree: bool) {
        self.land.add(Solid { r: r as f32, x: x as f32, z: z as f32, a: [x - r, y0, z - r].map(|v| v as f32), b: [x + r, y1, z + r].map(|v| v as f32), wood: false, tree });
    }
    fn wall(&mut self, ax: bool, c: f64, s0: f64, s1: f64, y: f64, hh: f64, mat: Id, mut ops: Vec<Hole>) {
        const T: f64 = 0.11;
        let put = |g: &mut Gen, a: f64, b: f64, lo: f64, hi: f64| {
            if b - a < 0.02 || hi - lo < 0.02 {
                return;
            }
            if ax { g.block(mat, [a, y + lo, c - T], [b, y + hi, c + T], true) } else { g.block(mat, [c - T, y + lo, a], [c + T, y + hi, b], true) }
        };
        ops.sort_by(|p, q| p.a.total_cmp(&q.a));
        let mut u = s0;
        for o in ops {
            put(self, u, o.a, 0.0, hh);
            put(self, o.a, o.b, 0.0, o.lo);
            put(self, o.a, o.b, o.hi, hh);
            if o.lo > 0.0 {
                let e = T + 0.05;
                let (l, m) = (y + o.lo - 0.02, y + o.lo + 0.04);
                if ax { self.block("wood", [o.a - 0.05, l, c - e], [o.b + 0.05, m, c + e], false) } else { self.block("wood", [c - e, l, o.a - 0.05], [c + e, m, o.b + 0.05], false) }
            }
            u = o.b;
        }
        put(self, u, s1, 0.0, hh);
    }
    fn house(&mut self, p: &Pad) {
        let Pad { x, z, w, d, big, two, .. } = *p;
        let y = p.y + 0.18;
        let (x0, x1, z0, z1, hh) = (x - w / 2.0, x + w / 2.0, z - d / 2.0, z + d / 2.0, if big { 4.4 } else { 2.9 });
        let ext: Id = if big { "iron" } else { ["plaster", "brick", "plasterB", "conc"][(self.r.r() * 4.0) as usize] };
        self.land.houses.push([x, z, w, d].map(|v| v as f32));
        self.block("conc", [x0 - 0.25, y - 1.6, z0 - 0.25], [x1 + 0.25, y - 0.04, z1 + 0.25], true);
        self.block(if big { "conc" } else { "wood" }, [x0, y - 0.04, z0], [x1, y, z1], true);
        let win = |a: f64, b: f64, n: usize| -> Vec<Hole> {
            (0..n).map(|i| {
                let c = lerp(a, b, (i as f64 + 0.5) / n as f64);
                Hole { a: c - 0.55, b: c + 0.55, lo: 1.0, hi: 2.15 }
            }).collect()
        };
        let hw = if big { 1.6 } else { 0.55 };
        let door = |c: f64| Hole { a: c - hw, b: c + hw, lo: 0.0, hi: if big { 3.2 } else { 2.2 } };
        // 문은 칸막이와 겹치지 않게
        let side = self.r.r() < 0.5;
        let px = x0 + w * 0.6;
        let d0 = lerp(x0, x1, 0.3 + self.r.r() * 0.4);
        let da = if big { x } else if (d0 - px).abs() < 1.15 { px + if d0 < px { -1.15 } else { 1.15 } } else { d0 };
        let db = if big { x + 1.0 } else { (px + x1) / 2.0 };
        self.land.doors.push([da as f32, y as f32, z1 as f32]);
        if big || side {
            self.land.doors.push([db as f32, y as f32, z0 as f32]);
        }
        let with = |c: f64| -> Vec<Hole> {
            let mut v = vec![door(c)];
            if !big {
                v.extend(win(x0, x1, 3).into_iter().filter(|o| ((o.a + o.b) / 2.0 - c).abs() > 1.3));
            }
            v
        };
        for f in 0..if two { 2 } else { 1 } {
            let yy = y + f as f64 * hh;
            let fr = if f > 0 { win(x0, x1, 3) } else { with(da) };
            let bk = if f > 0 || !side && !big { win(x0, x1, 2) } else { with(db) };
            let k = if big { 3 } else { 2 };
            self.wall(true, z1, x0, x1, yy, hh, ext, fr);
            self.wall(true, z0, x0, x1, yy, hh, ext, bk);
            self.wall(false, x0, z0, z1, yy, hh, ext, win(z0, z1, k));
            self.wall(false, x1, z0, z1, yy, hh, ext, win(z0, z1, k));
            if !big {
                if f == 0 {
                    self.land.doors.push([px as f32, y as f32, (z + 0.75) as f32]);
                }
                self.wall(false, px, z0, z1, yy, hh, "plaster", vec![Hole { a: z + 0.2, b: z + 1.3, lo: 0.0, hi: 2.2 }]);
            }
            for _ in 0..if big { 5 } else { 3 } {
                let mut lx = lerp(x0 + if two { 1.75 } else { 1.0 }, x1 - 1.0, self.r.r());
                if !big && (lx - px).abs() < 0.5 {
                    lx = px + 0.6;
                }
                let lz = lerp(z0 + 1.0, z1 - 1.0, self.r.r());
                self.land.loot.push(Vec3::new(lx as f32, yy as f32, lz as f32));
            }
        }
        let top = y + hh * if two { 2.0 } else { 1.0 };
        if two {
            // 계단과 뚫린 2층 바닥
            let (sx, sw, n, ln, sz, yy) = (x0 + 0.15, 1.15, 10, 3.4, z1 - 0.5 - 3.4, y + hh);
            for i in 0..n {
                let (f, k) = (i as f64, n as f64);
                self.block("wood", [sx, y + if i > 0 { f * hh / k - 0.1 } else { 0.0 }, sz + ln - (f + 1.0) * ln / k], [sx + sw, y + (f + 1.0) * hh / k, sz + ln - f * ln / k], true);
            }
            self.block("wood", [x0, yy - 0.16, z0], [x1, yy, sz], true);
            self.block("wood", [sx + sw, yy - 0.16, sz], [x1, yy, z1], true);
            self.block("wood", [x0, yy - 0.16, sz + ln], [sx + sw, yy, z1], true);
        }
        if big || ext == "conc" {
            self.block(if big { "iron" } else { "conc" }, [x0 - 0.3, top, z0 - 0.3], [x1 + 0.3, top + 0.2, z1 + 0.3], true);
            if !big {
                for [a, b, c, e] in [[x0 - 0.3, z0 - 0.3, x1 + 0.3, z0 - 0.1], [x0 - 0.3, z1 + 0.1, x1 + 0.3, z1 + 0.3], [x0 - 0.3, z0 - 0.3, x0 - 0.1, z1 + 0.3], [x1 + 0.1, z0 - 0.3, x1 + 0.3, z1 + 0.3]] {
                    self.block("conc", [a, top + 0.2, b], [c, top + 0.75, e], true);
                }
            }
            return;
        }
        self.block("wood", [x0, top, z0], [x1, top + 0.1, z1], true);
        let (e, rr, lip) = (0.45, d * 0.33, top - 0.12);
        let l = (d / 2.0 + e).hypot(rr);
        let uv = Some([[0.0, 0.0], [(w + 2.0 * e) / 2.0, 0.0], [(w + 2.0 * e) / 2.0, l / 2.0], [0.0, l / 2.0]]);
        self.quad("tile", [[x0 - e, lip, z1 + e], [x1 + e, lip, z1 + e], [x1 + e, top + rr, z], [x0 - e, top + rr, z]], uv);
        self.quad("tile", [[x1 + e, lip, z0 - e], [x0 - e, lip, z0 - e], [x0 - e, top + rr, z], [x1 + e, top + rr, z]], uv);
        for (a, s) in [(x1, 1.0), (x0, -1.0)] {
            let t = [a, top + rr - 0.12, z];
            self.quad(ext, [[a, top, z + s * d / 2.0], [a, top, z - s * d / 2.0], t, t], None);
        }
        self.block("conc", [x0 + w * 0.25, top, z - 0.4], [x0 + w * 0.25 + 0.7, top + rr + 0.9, z + 0.3], true);
    }
    fn prop(&mut self, m: Id, x: f64, y: f64, z: f64, ry: f64, s: f64) {
        self.props.push((m, tf(x, y, z, ry, Vec3::splat(s as f32))));
    }
    fn scatter(&mut self, ch: &Chapter, pads: &[Pad]) {
        let small = ch.survive > 0.0;
        let rim = if small { 95.0 } else { 178.0 };
        let mut keep = vec![[ch.start[0], ch.start[1], 7.0], [ch.goal[0], ch.goal[1], if ch.prop == Prop::Boat { 16.0 } else { 9.0 }]];
        keep.extend(ch.notes.iter().map(|n| [n[0], n[1], 3.0]));
        let mut used: Vec<[f64; 3]> = vec![];
        let mut spot = |g: &mut Gen, rad: f64, min: f64, max: f64, off: f64, road: f64| -> Option<(f64, f64)> {
            for _ in 0..40 {
                let a = g.r.r() * TAU;
                let d = min + g.r.r().sqrt() * (max - min);
                let (x, z) = (a.cos() * d, a.sin() * d);
                let pd = || pads.iter().map(|p| ((x - p.x).abs() - p.w / 2.0).max(0.0).hypot(((z - p.z).abs() - p.d / 2.0).max(0.0))).fold(f64::MAX, f64::min);
                if g.h(x, z) < 2.2 || pd() < rad + off || road_d(&g.road, x, z) < road || keep.iter().any(|q| (q[0] - x).hypot(q[1] - z) < q[2] + rad) || used.iter().any(|q| (q[0] - x).hypot(q[1] - z) < rad + q[2]) {
                    continue;
                }
                used.push([x, z, rad]);
                return Some((x, z));
            }
            None
        };
        let bx = |g: &mut Gen, x: f64, y: f64, z: f64, hx: f64, hy: f64, hz: f64| g.solid([x - hx, y - 0.5, z - hz], [x + hx, y + hy, z + hz], false);
        // 집 주변의 엄폐물
        for (k, p) in pads.iter().enumerate() {
            for _ in 0..3 {
                let s = (self.r.r() * 4.0) as usize;
                let u = self.r.r() - 0.5;
                let x = p.x + if s < 2 { u * p.w } else { (if s == 2 { 1.0 } else { -1.0 }) * (p.w / 2.0 + 1.5) };
                let z = p.z + if s > 1 { u * p.d } else { (if s > 0 { 1.0 } else { -1.0 }) * (p.d / 2.0 + 2.1) };
                let y = self.h(x, z);
                if keep.iter().any(|q| (q[0] - x).hypot(q[1] - z) < 3.0) || self.land.doors.iter().any(|q| (q[0] as f64 - x).abs() < 2.4 && (q[2] as f64 - z).abs() < 3.4) || pads.iter().enumerate().any(|(i, q)| i != k && (q.x - x).abs() < q.w / 2.0 + 1.0 && (q.z - z).abs() < q.d / 2.0 + 1.0) {
                    continue;
                }
                let t = self.r.r();
                if t < 0.4 {
                    let a = self.r.r() * 6.0;
                    self.prop("barrel", x, y, z, a, 1.1);
                    self.round(x, z, 0.32, y, y + 0.95, false);
                    if self.r.r() < 0.6 {
                        let (yy, a) = (self.h(x + 0.7, z + 0.2), self.r.r() * 6.0);
                        self.prop("barrel", x + 0.7, yy, z + 0.2, a, 1.1);
                        self.round(x + 0.7, z + 0.2, 0.32, y, y + 0.95, false);
                    }
                } else if t < 0.7 {
                    self.prop("woodbox", x, y, z, 0.0, 1.5);
                    bx(self, x, y, z, 0.4, 0.67, 0.87);
                    if self.r.r() < 0.7 {
                        self.prop("woodbox", x + 0.02, y + 0.67, z + 0.1, 0.0, 1.5);
                        bx(self, x, y + 0.67, z + 0.1, 0.4, 0.67, 0.87);
                    }
                } else {
                    self.prop("milbox", x, y, z, 0.0, 1.3);
                    bx(self, x, y, z, 0.8, 0.58, 0.34);
                    let (yy, a) = (self.h(x + 1.1, z), self.r.r() * 6.0);
                    self.prop("jerry", x + 1.1, yy, z, a, 1.0);
                }
            }
        }
        for _ in 0..if small { 14 } else { 34 } {
            let Some((x, z)) = spot(self, 2.0, if small { 10.0 } else { 0.0 }, if small { 60.0 } else { 170.0 }, 1.0, 0.0) else { continue };
            if (self.h(x + 2.0, z) - self.h(x - 2.0, z)).hypot(self.h(x, z + 2.0) - self.h(x, z - 2.0)) > 1.1 {
                continue;
            }
            let y = self.h(x, z);
            if self.r.r() < 0.55 {
                for k in 0..3 {
                    let xx = x + (k as f64 - 1.0) * 1.62;
                    let yy = self.h(xx, z);
                    self.prop("barrier", xx, yy - 0.06, z, 0.0, 1.0);
                    bx(self, xx, yy, z, 0.8, 1.03, 0.24);
                }
            } else {
                self.prop("crate", x - 0.4, y - 0.02, z, 0.0, 1.35);
                bx(self, x - 0.4, y, z - 0.24, 1.23, 0.39, 0.66);
                let yy = self.h(x + 1.5, z);
                self.prop("woodbox", x + 1.5, yy, z, 0.0, 1.7);
                bx(self, x + 1.5, y, z, 0.44, 0.76, 0.98);
            }
        }
        for _ in 0..if small { 22 } else { 70 } {
            let Some((x, z)) = spot(self, 2.4, if small { 8.0 } else { 0.0 }, rim, 1.0, 3.0) else { continue };
            let s = 7.0 + self.r.r() * 9.0;
            let y = self.h(x, z);
            let ry = self.r.r() * 6.28;
            let sx = s * (1.0 + self.r.r() * 0.5);
            let sy = s * (0.9 + self.r.r() * 0.5);
            self.props.push(("rock", tf(x, y - 0.02 * s, z, ry, Vec3::new(sx as f32, sy as f32, s as f32))));
            self.round(x, z, 0.115 * s, y - 1.0, y + 0.11 * s, false);
        }
        // 숲. 시야를 가리는 덤불 높이의 잎은 나무 모형에 없다
        for _ in 0..if small { 170 } else { 640 } {
            let Some((x, z)) = spot(self, 1.7, if small { 13.0 } else { 0.0 }, rim + 10.0, 2.5, 4.0) else { continue };
            let k = if (x * 0.03 + ch.seed).sin() + (z * 0.027).sin() + self.r.r() * 1.2 - 0.3 > 0.2 { 0 } else { 1 };
            if self.r.r() < 0.25 && (x * 0.05).sin() * (z * 0.045).sin() < 0.0 {
                continue;
            }
            let s = 0.8 + self.r.r() * 0.55;
            let y = self.h(x, z);
            let ry = self.r.r() * 6.28;
            self.r.r();
            self.trees[k].push(tf(x, y - 0.1, z, ry, Vec3::splat(s as f32)));
            self.round(x, z, if k == 1 { 0.24 } else { 0.2 } * s, y - 1.0, y + 6.0 * s, true);
        }
        for _ in 0..if small { 40 } else { 150 } {
            let Some((x, z)) = spot(self, 0.9, if small { 9.0 } else { 0.0 }, rim, 1.0, 3.0) else { continue };
            let y = self.h(x, z);
            let s = 0.7 + self.r.r() * 0.7;
            let ry = self.r.r() * 6.0;
            self.r.r();
            self.trees[2].push(tf(x, y - 0.25, z, ry, Vec3::splat(s as f32)));
            self.land.bushes.push([x as f32, z as f32]);
        }
    }
    fn bed(&mut self, x: f64, z: f64) {
        let y = self.h(x, z);
        self.prop("bed", x, y, z, 0.3, 1.1);
        self.solid([x - 1.05, y - 1.0, z - 0.5], [x + 1.05, y + 0.5, z + 0.5], false);
    }
    fn rod(&mut self, mat: Id, a: V, b: V, t: f64) {
        let d = sub(b, a);
        let u = if d[1].abs() > 0.9 * len(d) { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let s = unit(cross(d, u), t);
        let v = unit(cross(d, s), t);
        let c = [add(s, v), sub(v, s), neg(add(s, v)), sub(s, v)];
        for i in 0..4 {
            let (p, q) = (c[i], c[(i + 1) % 4]);
            self.quad(mat, [add(a, q), add(a, p), add(b, p), add(b, q)], None);
        }
    }
    fn tower(&mut self, x: f64, z: f64) {
        let y = self.h(x, z);
        let t = 34.0;
        let c = |k: f64, i: usize| -> V {
            let w = lerp(2.3, 0.35, k);
            [x + if i == 0 || i == 3 { -w } else { w }, y + k * t - 0.3, z + if i < 2 { -w } else { w }]
        };
        for s in 0..11 {
            let (a, b) = (s as f64 / 11.0, (s + 1) as f64 / 11.0);
            for i in 0..4 {
                self.rod("steel", c(a, i), c(b, i), 0.07);
                self.rod("steel", c(a, i), c(b, (i + 1) % 4), 0.035);
                self.rod("steel", c(b, i), c(b, (i + 1) % 4), 0.035);
            }
        }
        for i in 0..4 {
            let q = c(0.0, i);
            self.round(q[0], q[2], 0.14, y - 1.0, y + 6.0, false);
        }
        self.rod("steel", [x, y + t, z], [x, y + t + 6.0, z], 0.05);
        self.prop("milbox", x, y, z, 0.0, 1.3);
        self.solid([x - 0.8, y, z - 0.34], [x + 0.8, y + 0.58, z + 0.34], false);
        self.prop("radio", x, y + 0.6, z, 0.0, 1.2);
    }
    fn pier(&mut self, x: f64, z: f64) -> Vec3 {
        let y = self.h(x, z).max(1.1);
        for i in 0..34 {
            let f = i as f64 * 0.72;
            self.block("wood", [x - 1.3, y - 0.1, z - f - 0.62], [x + 1.3, y, z - f], false);
        }
        self.solid([x - 1.3, y - 0.3, z - 25.0], [x + 1.3, y, z], true);
        for i in 0..6 {
            for s in [-1.25, 1.25] {
                let f = i as f64 * 4.4;
                self.block("bark", [x + s - 0.12, -6.0, z - f - 1.0], [x + s + 0.12, y + 0.9, z - f - 0.76], true);
            }
        }
        Vec3::new((x + 3.3) as f32, -0.15, (z - 15.0) as f32)
    }
    fn draw_map(&self, pads: &[Pad]) -> Vec<u8> {
        let (hh, w) = (&self.land.h, &self.land.splat);
        let mut low = vec![[0f32; 3]; N * N];
        for j in 0..N {
            for i in 0..N {
                let q = j * (N + 1) + i;
                let y = hh[q];
                let sh = ((hh[q + 1] - y) * 13.0 + (hh[q + N + 1] - y) * 13.0).clamp(-34.0, 34.0) - ((y - 12.0) * 1.3).clamp(-14.0, 26.0);
                low[j * N + i] = if y < 0.1 {
                    [52.0, 88.0, 104.0]
                } else {
                    let c: [f32; 3] = if w[q * 4 + 2] > 0.5 { [178.0, 164.0, 128.0] } else if w[q * 4 + 1] > 0.5 { [142.0, 134.0, 92.0] } else { [98.0, 112.0, 70.0] };
                    c.map(|v| v - sh)
                };
            }
        }
        let s = MAP_PX;
        let k = s as f64 / SIZE;
        let mut o = vec![255u8; s * s * 4];
        for y in 0..s {
            for x in 0..s {
                let f = |v: usize| ((v as f32 + 0.5) * N as f32 / s as f32 - 0.5).clamp(0.0, N as f32 - 1.001);
                let (u, v) = (f(x), f(y));
                let (a, b, q) = (u.fract(), v.fract(), v as usize * N + u as usize);
                for c in 0..3 {
                    let t = (low[q][c] * (1.0 - a) + low[q + 1][c] * a) * (1.0 - b) + (low[q + N][c] * (1.0 - a) + low[q + N + 1][c] * a) * b;
                    o[(y * s + x) * 4 + c] = t.clamp(0.0, 255.0) as u8;
                }
            }
        }
        let mut fill = |x0: f64, y0: f64, x1: f64, y1: f64, c: [u8; 3], round: bool| {
            let (cx, cy, r) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0);
            for y in y0.round().max(0.0) as usize..(y1.round().max(0.0) as usize).min(s) {
                for x in x0.round().max(0.0) as usize..(x1.round().max(0.0) as usize).min(s) {
                    if round && (x as f64 + 0.5 - cx).hypot(y as f64 + 0.5 - cy) > r {
                        continue;
                    }
                    o[(y * s + x) * 4..][..3].copy_from_slice(&c);
                }
            }
        };
        let m = |v: f64| (v + SIZE / 2.0) * k;
        for a in (-210..210).step_by(2) {
            for b in (-210..210).step_by(2) {
                let (a, b) = (a as f64, b as f64);
                if road_d(&self.road, a, b) < 2.2 && self.h(a, b) > 0.5 {
                    fill(m(a), m(b), m(a) + 2.4, m(b) + 2.4, [0xc2, 0xae, 0x83], false);
                }
            }
        }
        for t in self.trees[..2].iter().flatten() {
            let (x, z) = (m(t.translation.x as f64), m(t.translation.z as f64));
            fill(x - 2.0, z - 2.0, x + 2.0, z + 2.0, [0x3d, 0x52, 0x33], true);
        }
        for p in pads {
            let r = [m(p.x - p.w / 2.0), m(p.z - p.d / 2.0), m(p.x + p.w / 2.0), m(p.z + p.d / 2.0)];
            fill(r[0] - 0.5, r[1] - 0.5, r[2] + 0.5, r[3] + 0.5, [0x4a, 0x46, 0x3d], false);
            fill(r[0] + 0.5, r[1] + 0.5, r[2] - 0.5, r[3] - 0.5, [0xe9, 0xe4, 0xd8], false);
        }
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{data::chapters, world::{Blob, WorldFile}};
    /// 웹 버전이 만든 1장과 같은지 본다. node tools/bake.js 를 먼저 돌려야 한다
    #[test]
    fn same_as_web() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/world/");
        let w: WorldFile = serde_json::from_slice(&std::fs::read(format!("{dir}ch1.json")).unwrap()).unwrap();
        let b = Blob(std::fs::read(format!("{dir}ch1.bin")).unwrap());
        let i = build(&chapters()[0]);
        for (a, b) in i.land.h.iter().zip(b.f(w.h)) {
            assert!((a - b).abs() < 1e-3);
        }
        for (a, b) in i.land.splat.iter().zip(b.f(w.splat)) {
            assert!((a - b).abs() < 1e-3);
        }
        assert_eq!(i.land.houses.len(), w.houses.len());
        assert_eq!(i.land.solids.len(), w.solids.len());
        for (a, b) in i.land.solids.iter().zip(&w.solids) {
            for k in 0..3 {
                assert!((a.a[k] - b.a[k]).abs() < 0.01 && (a.b[k] - b.b[k]).abs() < 0.01, "{a:?} {b:?}");
            }
        }
    }
    /// 여러 섬에서 집이 묻히거나 뜨지 않고, 문 앞이 막히지 않고, 언덕이 있다
    #[test]
    fn random_islands() {
        let ch = chapters();
        for seed in 0..6 {
            for c in &ch {
                let c = shuffle(c, seed * 7717 + 5);
                let i = build(&c);
                let l = &i.land;
                assert!(c.survive > 0.0 || c.villages.len() >= 3, "{seed} {}", c.name);
                assert!(l.loot.len() > 6 && l.start.y > 0.3, "{seed} {} {:?}", c.name, l.start);
                for d in &l.doors {
                    let mut p = Vec3::new(d[0], d[1] + 0.05, d[2]);
                    let o = p;
                    l.push(&mut p, 0.32, 1.7);
                    assert!(p.distance(o) < 0.35, "{seed} {} door {d:?} {p}", c.name);
                }
                for h in &l.houses {
                    let y = l.doors.iter().min_by(|a, b| (a[0] - h[0]).hypot(a[2] - h[1]).total_cmp(&(b[0] - h[0]).hypot(b[2] - h[1]))).unwrap()[1];
                    for (a, b) in [(-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
                        let g = l.height(h[0] + a * h[2] / 2.0, h[1] + b * h[3] / 2.0);
                        assert!(g < y + 0.25 && g > y - 1.7, "{seed} {} house {h:?} ground {g} floor {y}", c.name);
                    }
                }
            }
        }
    }
}
