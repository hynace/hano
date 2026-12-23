//! 구워 둔 맵을 읽고, 땅 높이와 충돌, 광선 판정을 맡는다. 계산식은 웹 버전 world.js와 같다.
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashMap;

pub type Span = [usize; 2];

#[derive(Deserialize)]
pub struct Geo {
    #[serde(default)]
    pub m: String,
    pub p: Span,
    pub n: Span,
    pub u: Option<Span>,
    pub i: Option<Span>,
}
#[derive(Deserialize)]
pub struct Inst {
    pub g: String,
    pub m: String,
    pub x: Span,
}
#[derive(Deserialize)]
pub struct Prop {
    pub m: String,
    pub p: [f32; 3],
    pub q: [f32; 4],
    pub s: [f32; 3],
}
#[derive(Deserialize, Clone)]
pub struct Solid {
    pub r: f32,
    pub x: f32,
    pub z: f32,
    pub a: [f32; 3],
    pub b: [f32; 3],
    pub wood: bool,
    pub tree: bool,
}
#[derive(Deserialize)]
pub struct WorldFile {
    pub n: usize,
    pub size: f32,
    pub rim: f32,
    pub h: Span,
    pub splat: Span,
    pub meshes: Vec<Geo>,
    pub inst: Vec<Inst>,
    pub geos: HashMap<String, Geo>,
    pub props: Vec<Prop>,
    pub solids: Vec<Solid>,
    pub houses: Vec<[f32; 4]>,
    pub start: [f32; 3],
    pub goal: [f32; 3],
    pub sun: [f32; 3],
}

/// 숫자 덩어리 파일
pub struct Blob(pub Vec<u8>);
impl Blob {
    pub fn f(&self, s: Span) -> Vec<f32> {
        self.0[s[0] * 4..(s[0] + s[1]) * 4].chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
    }
    pub fn u(&self, s: Span) -> Vec<u32> {
        self.0[s[0] * 4..(s[0] + s[1]) * 4].chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
    }
}

const CELL: f32 = 16.0;

#[derive(Resource)]
pub struct Land {
    pub n: usize,
    pub size: f32,
    pub rim: f32,
    pub h: Vec<f32>,
    pub splat: Vec<f32>,
    pub solids: Vec<Solid>,
    grid: HashMap<(i32, i32), Vec<u32>>,
    pub houses: Vec<[f32; 4]>,
    pub start: Vec3,
    pub goal: Vec3,
}

fn cell(v: f32) -> i32 {
    (v / CELL).floor() as i32
}

impl Land {
    pub fn new(w: &WorldFile, b: &Blob) -> Self {
        let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (k, s) in w.solids.iter().enumerate() {
            for i in cell(s.a[0])..=cell(s.b[0]) {
                for j in cell(s.a[2])..=cell(s.b[2]) {
                    grid.entry((i, j)).or_default().push(k as u32);
                }
            }
        }
        let mut land = Land {
            n: w.n,
            size: w.size,
            rim: w.rim,
            h: b.f(w.h),
            splat: b.f(w.splat),
            solids: w.solids.clone(),
            grid,
            houses: w.houses.clone(),
            start: w.start.into(),
            goal: w.goal.into(),
        };
        land.start.y = land.height(land.start.x, land.start.z);
        land
    }

    fn at(&self, x: f32, z: f32) -> (usize, f32, f32) {
        let (n, c) = (self.n, self.size / self.n as f32);
        let u = ((x + self.size / 2.0) / c).clamp(0.0, n as f32 - 0.001);
        let v = ((z + self.size / 2.0) / c).clamp(0.0, n as f32 - 0.001);
        (v as usize * (n + 1) + u as usize, u.fract(), v.fract())
    }
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (k, a, b) = self.at(x, z);
        let (h, n) = (&self.h, self.n);
        let (p, q, s, t) = (h[k], h[k + 1], h[k + n + 1], h[k + n + 2]);
        if a + b < 1.0 { p + (q - p) * a + (s - p) * b } else { t + (s - t) * (1.0 - a) + (q - t) * (1.0 - b) }
    }
    /// 흙길이나 집터인 정도
    pub fn dirt(&self, x: f32, z: f32) -> f32 {
        self.splat[self.at(x, z).0 * 4 + 3]
    }
    pub fn near(&self, x: f32, z: f32) -> impl Iterator<Item = &Solid> {
        self.grid.get(&(cell(x), cell(z))).into_iter().flatten().map(|&k| &self.solids[k as usize])
    }
    /// 발밑 높이와 나무 바닥 여부
    pub fn ground(&self, x: f32, z: f32, y: f32) -> (f32, bool) {
        let (mut g, mut wood) = (self.height(x, z), false);
        for b in self.near(x, z) {
            let inside = if b.r > 0.0 {
                (x - b.x).hypot(z - b.z) < b.r + 0.1
            } else {
                x > b.a[0] - 0.12 && x < b.b[0] + 0.12 && z > b.a[2] - 0.12 && z < b.b[2] + 0.12
            };
            if b.b[1] > g && y >= b.b[1] - 0.36 && inside {
                g = b.b[1];
                wood = b.wood;
            }
        }
        (g, wood)
    }
    /// 벽 밖으로 밀어낸다
    pub fn push(&self, p: &mut Vec3, r: f32, hgt: f32) {
        for _ in 0..2 {
            for (i, j) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                for b in self.near(p.x + i * r, p.z + j * r) {
                    if p.y >= b.b[1] - 0.36 || p.y + hgt <= b.a[1] {
                        continue;
                    }
                    if b.r > 0.0 {
                        let (dx, dz) = (p.x - b.x, p.z - b.z);
                        let (d, m) = (dx.hypot(dz), b.r + r);
                        if d < m && d > 0.0 {
                            p.x += dx / d * (m - d);
                            p.z += dz / d * (m - d);
                        }
                        continue;
                    }
                    let (cx, cz) = (p.x.clamp(b.a[0], b.b[0]), p.z.clamp(b.a[2], b.b[2]));
                    let (dx, dz) = (p.x - cx, p.z - cz);
                    let d = dx.hypot(dz);
                    if d >= r {
                        continue;
                    }
                    if d > 1e-4 {
                        p.x = cx + dx / d * r;
                        p.z = cz + dz / d * r;
                    } else {
                        let (l, q, u, v) = (p.x - b.a[0], b.b[0] - p.x, p.z - b.a[2], b.b[2] - p.z);
                        let m = l.min(q).min(u).min(v);
                        if m == l {
                            p.x = b.a[0] - r
                        } else if m == q {
                            p.x = b.b[0] + r
                        } else if m == u {
                            p.z = b.a[2] - r
                        } else {
                            p.z = b.b[2] + r
                        }
                    }
                }
            }
        }
        let d = p.x.hypot(p.z);
        if d > self.rim {
            p.x *= self.rim / d;
            p.z *= self.rim / d;
        }
    }
    /// 막히는 거리. 없으면 max
    pub fn ray(&self, o: Vec3, d: Vec3, max: f32) -> f32 {
        let mut best = max;
        let fix = |v: f32| if v.abs() < 1e-9 { 1e-9 } else { v };
        let (dx, dz) = (fix(d.x), fix(d.z));
        let (mut i, mut j) = (cell(o.x), cell(o.z));
        let (si, sj) = (if dx > 0.0 { 1 } else { -1 }, if dz > 0.0 { 1 } else { -1 });
        let (tx, tz) = ((CELL / dx).abs(), (CELL / dz).abs());
        let mut nx = ((i + (si > 0) as i32) as f32 * CELL - o.x) / dx;
        let mut nz = ((j + (sj > 0) as i32) as f32 * CELL - o.z) / dz;
        let mut t = 0.0;
        for _ in 0..80 {
            if t > best {
                break;
            }
            for &k in self.grid.get(&(i, j)).into_iter().flatten() {
                let b = &self.solids[k as usize];
                let hit = if b.r > 0.0 { ray_cyl(o, d, b.x, b.z, b.r, b.a[1], b.b[1]) } else { ray_box(o, d, b.a, b.b) };
                if let Some(q) = hit
                    && q < best
                {
                    best = q;
                }
            }
            if nx < nz {
                t = nx;
                nx += tx;
                i += si;
            } else {
                t = nz;
                nz += tz;
                j += sj;
            }
        }
        let (mut q, mut s) = (0.4f32, 1.0f32);
        while q < best {
            if o.y + d.y * q < self.height(o.x + d.x * q, o.z + d.z * q) {
                // 땅에 닿는 지점을 이분법으로 좁힌다
                let (mut lo, mut hi) = ((q - s).max(0.0), q);
                for _ in 0..8 {
                    let m = (lo + hi) / 2.0;
                    if o.y + d.y * m < self.height(o.x + d.x * m, o.z + d.z * m) { hi = m } else { lo = m }
                }
                return lo;
            }
            q += s;
            s = (s * 1.1).min(3.0);
        }
        best
    }
    pub fn sees(&self, a: Vec3, b: Vec3) -> bool {
        let l = a.distance(b);
        self.ray(a, (b - a) / l, l) >= l - 0.35
    }
}

fn ray_cyl(o: Vec3, d: Vec3, x: f32, z: f32, r: f32, y0: f32, y1: f32) -> Option<f32> {
    let (ox, oz) = (o.x - x, o.z - z);
    let (a, b, c) = (d.x * d.x + d.z * d.z, ox * d.x + oz * d.z, ox * ox + oz * oz - r * r);
    let q = b * b - a * c;
    if q < 0.0 || a < 1e-8 {
        return None;
    }
    let t = (-b - q.sqrt()) / a;
    let y = o.y + d.y * t;
    (t > 0.0 && y >= y0 && y <= y1).then_some(t)
}
fn ray_box(o: Vec3, d: Vec3, lo: [f32; 3], hi: [f32; 3]) -> Option<f32> {
    let (mut a, mut z) = (0.0f32, f32::MAX);
    for k in 0..3 {
        let inv = 1.0 / if d[k].abs() < 1e-9 { 1e-9 } else { d[k] };
        let (u, v) = ((lo[k] - o[k]) * inv, (hi[k] - o[k]) * inv);
        a = a.max(u.min(v));
        z = z.min(u.max(v));
        if a > z {
            return None;
        }
    }
    Some(a)
}
pub fn ray_sphere(o: Vec3, d: Vec3, c: Vec3, r: f32) -> Option<f32> {
    let v = o - c;
    let k = v.dot(d);
    let q = k * k - (v.length_squared() - r * r);
    if q < 0.0 {
        return None;
    }
    let t = -k - q.sqrt();
    (t > 0.0).then_some(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn load() -> Land {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/world/");
        let w: WorldFile = serde_json::from_slice(&std::fs::read(format!("{dir}ch1.json")).unwrap()).unwrap();
        Land::new(&w, &Blob(std::fs::read(format!("{dir}ch1.bin")).unwrap()))
    }
    #[test]
    fn ray_hits_ground_at_height() {
        let l = load();
        let (x, z) = (l.start.x, l.start.z);
        let t = l.ray(Vec3::new(x, l.height(x, z) + 10.0, z), Vec3::NEG_Y, 100.0);
        assert!((t - 10.0).abs() < 0.1, "{t}");
    }
    #[test]
    fn walls_block_and_push() {
        let l = load();
        let b = l.solids.iter().find(|s| s.r == 0.0 && s.b[1] - s.a[1] > 2.0 && s.b[0] - s.a[0] > 1.0).unwrap();
        let mut p = Vec3::new((b.a[0] + b.b[0]) / 2.0, b.a[1], b.a[2] - 0.1);
        l.push(&mut p, 0.32, 1.7);
        assert!(p.z <= b.a[2] - 0.31, "{p} {:?}", b.a);
        let o = Vec3::new((b.a[0] + b.b[0]) / 2.0, b.a[1] + 1.8, b.a[2] - 0.5);
        assert!(l.ray(o, Vec3::Z, 5.0) < 0.6);
    }
}
