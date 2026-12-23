//! 게임 상태와 규칙: 가방, 부품, 상점, 자기장, 챕터. 화면이나 엔진을 모르고, 할 일은 out에 쌓아 둔다.
use crate::{
    body::Pose,
    data::*,
    mapgen::{self, Island},
    world::Land,
};
use bevy::prelude::*;
use std::collections::BTreeMap;

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Mode {
    Title,
    Card,
    Shop,
    Bag,
    Pause,
    Play,
    Dead,
    End,
}
pub struct Rng(pub u32);
impl Rng {
    pub fn r(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16777216.0
    }
    /// -1..1, 가운데가 잦다
    pub fn tri(&mut self) -> f32 {
        self.r() + self.r() - 1.0
    }
    pub fn n(&mut self, n: usize) -> usize {
        ((self.r() * n as f32) as usize).min(n - 1)
    }
    pub fn pick<T: Copy>(&mut self, a: &[T]) -> T {
        a[self.n(a.len())]
    }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let x = ((x - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
pub fn ease(dt: f32, r: f32) -> f32 {
    1.0 - (-dt * r).exp()
}
pub fn fwd(yaw: f32, pitch: f32) -> Vec3 {
    Vec3::new(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos())
}
/// b에서 a쪽을 보는 각도
pub fn yaw_to(a: Vec3, b: Vec3) -> f32 {
    (a.x - b.x).atan2(a.z - b.z)
}
pub fn wrap(a: f32) -> f32 {
    a.sin().atan2(a.cos())
}

#[derive(Clone, PartialEq, Debug)]
pub struct Gun {
    pub id: Id,
    pub mag: i32,
    pub trig: usize,
    pub semi: bool,
    pub sc: [Option<Id>; 2],
    /// 총구, 손잡이, 탄창, 개머리판
    pub part: [Option<Id>; 4],
}
impl Gun {
    pub fn new(id: Id) -> Self {
        Gun { id, mag: fire(id).unwrap().mag, trig: 0, semi: false, sc: [None; 2], part: [None; 4] }
    }
    pub fn mutant(&self) -> bool {
        self.id == "mutant"
    }
    /// 부품까지 반영한 성능
    pub fn stats(&self) -> Fire {
        let id = if self.mutant() { ["mutAR", "mutSR"][self.trig] } else { self.id };
        let mut w = fire(id).unwrap().clone();
        for p in self.part.iter().flatten().filter_map(|p| part(p)) {
            w.rv *= p.rv;
            w.rh *= p.rh;
            w.hip *= p.hip;
            w.sway *= p.sway;
            w.ads *= p.ads;
            w.reload *= p.rel;
            if w.mag >= 10 {
                w.mag += p.mag;
            }
            w.hush = w.hush.max(p.hush);
            w.dark |= p.dark;
        }
        w
    }
    pub fn optic(&self) -> &'static Scope {
        scope(self.sc[self.trig].unwrap_or("iron")).unwrap()
    }
    /// 모형이 같은지 가르는 이름
    pub fn look(&self) -> String {
        format!("{} {:?} {:?}", self.id, self.sc, self.part)
    }
}

pub const INV: [Id; 8] = ["5.56", "7.62", ".45", "bandage", "kit", "medkit", "drink", "nade"];
/// 챕터 사이에 이어지는 것. 저장 파일에도 이대로 들어간다
#[derive(Clone, Debug)]
pub struct Save {
    pub ch: usize,
    pub seed: i64,
    pub money: i64,
    pub foe: i64,
    pub pal: i64,
    pub spared: i64,
    pub inv: BTreeMap<Id, i32>,
    pub bag: BTreeMap<Id, i32>,
    /// 헬멧, 조끼
    pub arm: [usize; 2],
    pub guns: [Option<Gun>; 2],
}
impl Save {
    pub fn new(seed: i64) -> Self {
        Save { ch: 0, seed, money: 0, foe: 0, pal: 0, spared: 0, inv: INV.iter().map(|i| (*i, 0)).collect(), bag: BTreeMap::new(), arm: [0; 2], guns: [None, None] }
    }
    pub fn n(&self, id: &str) -> i32 {
        self.inv.get(id).copied().unwrap_or(0)
    }
    pub fn b(&self, id: &str) -> i32 {
        self.bag.get(id).copied().unwrap_or(0)
    }
    pub fn save(&self) -> String {
        let gun = |g: &Gun| serde_json::json!({ "id": g.id, "mag": g.mag, "trig": g.trig, "semi": g.semi, "sc": g.sc, "part": g.part });
        serde_json::json!({ "ch": self.ch, "seed": self.seed, "money": self.money, "foe": self.foe, "pal": self.pal, "spared": self.spared, "inv": self.inv, "bag": self.bag, "arm": self.arm, "guns": [self.guns[0].as_ref().map(gun), self.guns[1].as_ref().map(gun)] }).to_string()
    }
    pub fn load(t: &str) -> Option<Self> {
        let v: serde_json::Value = serde_json::from_str(t).ok()?;
        let n = |k: &str| v[k].as_i64();
        let map = |k: &str| -> Option<BTreeMap<Id, i32>> { Some(v[k].as_object()?.iter().filter_map(|(k, n)| Some((intern(k)?, n.as_i64()?.max(0) as i32))).collect()) };
        let gun = |g: &serde_json::Value| -> Option<Gun> {
            let id = intern(g["id"].as_str()?).filter(|i| !rig(i).is_empty())?;
            let s = |v: &serde_json::Value| v.as_str().and_then(intern);
            let mut o = Gun::new(id);
            o.mag = g["mag"].as_i64()?.clamp(0, 60) as i32;
            o.trig = (g["trig"].as_i64()? == 1 && o.mutant()) as usize;
            o.semi = g["semi"].as_bool()?;
            o.sc = [s(&g["sc"][0]).filter(|i| scope(i).is_some()), s(&g["sc"][1]).filter(|i| scope(i).is_some())];
            o.part = [0, 1, 2, 3].map(|i| s(&g["part"][i]).filter(|p| part(p).is_some_and(|p| p.slot == i)));
            Some(o)
        };
        let mut s = Save::new(n("seed")?);
        s.ch = (n("ch")? as usize).min(3);
        s.money = n("money")?;
        s.foe = n("foe")?;
        s.pal = n("pal")?;
        s.spared = n("spared")?;
        s.inv.extend(map("inv")?);
        s.bag = map("bag")?;
        s.arm = [0, 1].map(|i| v["arm"][i].as_u64().unwrap_or(0).min(3) as usize);
        s.guns = [gun(&v["guns"][0]), gun(&v["guns"][1])];
        Some(s)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Foe,
    Pal,
    Last,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St {
    Idle,
    Wind,
    Fight,
    Drop,
    Come,
    Follow,
    Down,
    Dead,
    Last,
}
#[derive(Clone)]
pub struct Npc {
    pub uid: u32,
    pub kind: Kind,
    pub who: usize,
    pub gun: Gun,
    pub name: &'static str,
    pub p: Vec3,
    pub yaw: f32,
    pub st: St,
    pub hp: f32,
    pub arm: [usize; 2],
    pub aware: f32,
    pub cd: f32,
    pub t: f32,
    pub wait: f32,
    pub home: [f32; 2],
    pub w: [f32; 2],
    pub stance: u8,
    pub call: bool,
    pub gift: bool,
    pub pitch: f32,
    pub los: bool,
    pub see: bool,
    pub seen: f32,
    pub shot_at: f32,
    pub look: f32,
    pub to: Option<[f32; 2]>,
    pub tw: f32,
    pub hold: bool,
    pub torch: bool,
    /// 동행이 노리는 적, 적이 노리는 동행
    pub foe: Option<u32>,
    pub tg: Option<u32>,
    pub strafe: f32,
    pub sd: f32,
    pub fire: Option<f32>,
    pub burst: Option<i32>,
    pub lost: f32,
    pub mark: f32,
    pub told: bool,
    pub meds: i32,
    pub gave: f32,
    pub cry: f32,
    pub stop: f32,
    pub off: [f32; 2],
    pub go: bool,
    pub av: f32,
    pub side: f32,
    pub say: (String, f32),
    pub alert: bool,
    /// 낙하산이 펴진 정도
    pub chute: Option<f32>,
    pub fall: f32,
    pub kick: bool,
    pub foot: f32,
    pub pose: Pose,
}
pub struct Item {
    pub uid: u32,
    pub id: Id,
    pub n: i32,
    pub gun: Option<Gun>,
    pub p: Vec3,
    pub yaw: f32,
}
pub struct Loot {
    pub id: Id,
    pub n: i32,
    pub gun: Option<Gun>,
}
pub struct Crate {
    pub uid: u32,
    pub p: Vec3,
    pub yaw: f32,
    pub v: Vec<Loot>,
}
pub struct Flare {
    pub uid: u32,
    pub a: Vec3,
    pub b: Vec3,
    pub p: Vec3,
    pub t: f32,
    pub e: f32,
    pub done: bool,
}
pub struct Nade {
    pub uid: u32,
    pub p: Vec3,
    pub v: Vec3,
    pub t: f32,
    pub spin: f32,
}
pub struct Note {
    pub uid: u32,
    pub p: Vec3,
    pub got: bool,
}
pub struct Plane {
    pub t: f32,
    pub x: f32,
    pub z: f32,
    pub a: f32,
}
pub struct Bullet {
    pub uid: u32,
    pub p: Vec3,
    pub v: Vec3,
    pub from: Vec3,
    pub w: Fire,
    pub dmg: f32,
    /// None은 나
    pub by: Option<(u32, Kind)>,
    pub t: f32,
    pub crack: bool,
    pub seg: Option<(Vec3, Vec3)>,
    pub dead: bool,
}
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Near {
    #[default]
    None,
    Rev(u32),
    Item(u32),
    Crate(u32),
}
#[derive(Default, Clone, Debug)]
pub struct Zone {
    pub i: usize,
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub t: f32,
    pub shrink: bool,
    pub dmg: f32,
    pub nx: f32,
    pub nz: f32,
    pub nr: f32,
    pub len: f32,
    pub o: [f32; 3],
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cast {
    Use(Id),
    Rev(u32),
}
pub struct Hand {
    pub hold: bool,
    pub low: bool,
    pub cook: Option<f32>,
}
pub struct Vault {
    pub t: f32,
    pub from: Vec3,
    pub top: f32,
    pub dir: Vec3,
}
#[derive(Default)]
pub struct Inp {
    pub mx: f32,
    pub my: f32,
    pub fire: bool,
    pub aim: bool,
    pub scope: bool,
    pub jump: bool,
    pub shift: bool,
    pub alt: bool,
    pub lean: f32,
}
pub struct Me {
    pub p: Vec3,
    pub v: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub hp: f32,
    pub boost: f32,
    pub cur: usize,
    pub away: bool,
    pub st: u8,
    pub cd: f32,
    pub rel: f32,
    pub rel_t: f32,
    pub ground: bool,
    pub spread: f32,
    pub k: f32,
    pub sk: f32,
    pub dist: f32,
    pub h: f32,
    pub lean: f32,
    pub breath: f32,
    pub cast: Option<(Cast, f32, f32)>,
    pub zoom: BTreeMap<Id, f32>,
    pub zero: f32,
    pub free: Vec2,
    pub looking: bool,
    pub nade: Option<Hand>,
    pub run: bool,
    pub walk: bool,
    pub notes: usize,
    pub shots: u32,
    pub bob: f32,
    pub foot: f32,
    pub kv: f32,
    pub kh: f32,
    pub rec: f32,
    pub jolt: f32,
    pub vk: f32,
    pub dip: f32,
    pub sway: Vec2,
    pub unsc: f32,
    pub hold: bool,
    pub held: bool,
    pub sprint: bool,
    pub fist: f32,
    pub vault: Option<Vault>,
    pub scan: f32,
    pub dead_t: f32,
    pub fov: f32,
    pub kick: bool,
    pub cam: Transform,
}
impl Me {
    pub fn new(p: Vec3, yaw: f32) -> Self {
        Me {
            p, v: Vec3::ZERO, yaw, pitch: 0.0, hp: 100.0, boost: 0.0, cur: 0, away: false, st: 0, cd: 0.0, rel: 0.0, rel_t: 1.0, ground: true, spread: 0.0, k: 0.0, sk: 0.0, dist: 3.0, h: 1.62, lean: 0.0, breath: 1.0, cast: None, zoom: BTreeMap::new(), zero: 100.0,
            free: Vec2::ZERO, looking: false, nade: None, run: false, walk: false, notes: 0, shots: 0, bob: 0.0, foot: 0.0, kv: 0.0, kh: 0.0, rec: 0.0, jolt: 0.0, vk: 0.0, dip: 0.0, sway: Vec2::ZERO, unsc: 0.0, hold: false, held: false, sprint: false, fist: 0.0, vault: None,
            scan: 0.0, dead_t: 0.0, fov: 72.0, kick: false, cam: Transform::from_translation(p + Vec3::Y * 1.7),
        }
    }
}
pub struct Opt {
    pub sens: f32,
    pub low: bool,
    pub fpp: bool,
    pub diff: usize,
    pub sound: bool,
}
impl Opt {
    pub fn save(&self) -> String {
        serde_json::json!({ "sens": self.sens, "low": self.low, "fpp": self.fpp, "diff": DIFF[self.diff].id, "sound": self.sound }).to_string()
    }
    pub fn load(t: &str) -> Self {
        let v: serde_json::Value = serde_json::from_str(t).unwrap_or_default();
        Opt {
            sens: v["sens"].as_f64().unwrap_or(1.0).clamp(0.2, 3.0) as f32,
            low: v["low"].as_bool().unwrap_or(false),
            fpp: v["fpp"].as_bool().unwrap_or(false),
            diff: DIFF.iter().position(|d| Some(d.id) == v["diff"].as_str()).unwrap_or(1),
            sound: v["sound"].as_bool().unwrap_or(true),
        }
    }
}

#[derive(Clone, Debug)]
pub enum Fx {
    Puff { p: Vec3, v: Vec3, life: f32, a: f32, r: [f32; 2], c: u32, g: f32 },
    Flash { p: Vec3, life: f32, r: [f32; 2] },
    /// 총구 화염. 총을 든 사람(0은 나)의 총구에서
    Muzzle { who: u32, big: bool },
    MuzzleAt { p: Vec3, big: bool },
}
#[derive(Clone, Debug)]
pub struct Snd {
    pub n: &'static str,
    pub d: f32,
    /// 오른쪽이 1
    pub pan: f32,
    pub v: f32,
}
/// 화면과 소리가 가져갈 것
#[derive(Default)]
pub struct Out {
    pub fx: Vec<Fx>,
    pub snd: Vec<Snd>,
    pub feed: Vec<(String, bool)>,
    pub msg: Option<(String, f32)>,
    /// 이름, 뒷말, 보상, 사과
    pub kill: Option<(String, String, String, String)>,
    pub hit: Option<bool>,
    pub hurt: Option<f32>,
    /// 맞은 방향
    pub dir: Option<Vec3>,
    /// 저장: Some(None)이면 지운다
    pub save: Option<Option<String>>,
    pub opt: bool,
    /// 새 섬을 그려야 한다
    pub stage: bool,
    /// 카드가 바뀌었다
    pub ui: bool,
    pub quit: bool,
}
#[derive(Clone, PartialEq, Debug)]
pub enum Act {
    New,
    Continue,
    Diff,
    Gfx,
    Sound,
    Sens(i32),
    Play,
    Intro(usize),
    Shop(usize),
    Buy(Id, i32, i64),
    Restart,
    RestartEasy,
    Pause,
    Keys,
    Quit,
    Say(&'static str, f32),
    DeadCard,
    EndCard(bool),
    // 가방
    Get(Near, usize),
    Use(Id),
    Equip(Id),
    DropInv(Id),
    DropBag(Id),
    /// 총 칸, 조준경 0-1 / 부품 2-5
    Unequip(usize, usize),
    DropGun(usize),
}
pub enum Card {
    Text { small: String, title: String, p: Vec<String>, tally: Vec<(String, String)>, btns: Vec<(String, Act, bool)> },
    Shop(usize),
    Bag,
    Pause,
    Keys,
}

#[derive(Resource)]
pub struct Game {
    pub s: Save,
    /// 챕터를 시작할 때의 상태
    pub run: Save,
    pub mode: Mode,
    pub all: Vec<Chapter>,
    pub ch: Chapter,
    pub isle: Island,
    pub me: Me,
    pub inp: Inp,
    /// 한 사람이 움직이는 동안 그 칸은 None
    pub npcs: Vec<Option<Npc>>,
    pub items: Vec<Item>,
    pub crates: Vec<Crate>,
    pub flares: Vec<Flare>,
    pub nades: Vec<Nade>,
    pub notes: Vec<Note>,
    pub bullets: Vec<Bullet>,
    pub plane: Option<Plane>,
    pub tm: f32,
    pub last_drop: f32,
    pub last: bool,
    pub kills: usize,
    pub no_ammo: f32,
    pub z: Zone,
    pub near: Near,
    pub opt: Opt,
    pub saved: Option<Save>,
    pub card: Option<Card>,
    pub later: Vec<(f32, Act)>,
    pub rng: Rng,
    pub ids: u32,
    pub msg_t: f32,
    pub out: Out,
}

impl Game {
    pub fn new(seed: u32, opt: Opt, saved: Option<Save>) -> Self {
        let all = chapters();
        // 첫 화면은 해 질 녘 섬
        let ch = all[2].clone();
        let isle = mapgen::build(&ch);
        let p = isle.land.start;
        let mut g = Game {
            s: Save::new(1), run: Save::new(1), mode: Mode::Title, all, ch, me: Me::new(p, -0.25), isle, inp: Inp::default(), npcs: vec![], items: vec![], crates: vec![], flares: vec![], nades: vec![], notes: vec![], bullets: vec![], plane: None, tm: 0.0, last_drop: 0.0, last: false, kills: 0,
            no_ammo: 0.0, z: Zone::default(), near: Near::None, opt, saved, card: None, later: vec![], rng: Rng(seed | 1), ids: 0, msg_t: 0.0, out: Out::default(),
        };
        g.out.stage = true;
        let mut m = Gun::new("mutant");
        m.sc = [Some("dot"), Some("x6")];
        g.s.guns[0] = Some(m);
        for i in 0..4 {
            let n = g.npc(Kind::Foe, p.x - 24.0 + i as f32 * 13.0, p.z - 43.0 - ((i * 17) % 30) as f32);
            let n = g.npcs[n].as_mut().unwrap();
            n.st = St::Drop;
            n.chute = Some(1.0);
            n.p.y = p.y + 13.0 + ((i * 11) % 19) as f32;
            n.pose = Pose { pos: n.p, yaw: 2.8, hold: crate::body::Hold::Hang, ..default() };
        }
        g
    }
    pub fn land(&self) -> &Land {
        &self.isle.land
    }
    pub fn uid(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }
    pub fn diff(&self) -> &'static Diff {
        &DIFF[self.opt.diff]
    }
    pub fn gun(&self) -> Option<&Gun> {
        self.s.guns[self.me.cur].as_ref()
    }
    pub fn gun_mut(&mut self) -> Option<&mut Gun> {
        self.s.guns[self.me.cur].as_mut()
    }
    pub fn w(&self) -> Option<Fire> {
        self.gun().map(|g| g.stats())
    }
    /// 맨손이거나 총을 넣었다
    pub fn bare(&self) -> bool {
        self.me.away || self.gun().is_none()
    }
    pub fn semi(&self) -> bool {
        self.gun().is_some_and(|g| g.semi || !g.stats().auto)
    }
    pub fn trig(&self) -> usize {
        self.gun().map_or(0, |g| g.trig)
    }
    pub fn optic(&self) -> &'static Scope {
        self.gun().map_or(&SCOPES_IRON, |g| g.optic())
    }
    pub fn magnify(&self) -> f32 {
        let o = self.optic();
        self.me.zoom.get(o.id).copied().unwrap_or(o.mag)
    }
    pub fn zero(&self) -> f32 {
        if self.optic().tube { self.me.zero } else { 100.0 }
    }
    pub fn say(&mut self, t: impl Into<String>, s: f32) {
        self.msg_t = s;
        self.out.msg = Some((t.into(), s));
    }
    pub fn snd(&mut self, n: &'static str, v: f32) {
        self.out.snd.push(Snd { n, d: 0.0, pan: 0.0, v });
    }
    pub fn snd_at(&mut self, n: &'static str, p: Vec3, v: f32) {
        let (d, pan) = (p.distance(self.me.p), self.pan(p));
        self.out.snd.push(Snd { n, d, pan, v });
    }
    pub fn pan(&self, p: Vec3) -> f32 {
        let (dx, dz) = (p.x - self.me.p.x, p.z - self.me.p.z);
        (dx * self.me.yaw.cos() - dz * self.me.yaw.sin()) / dx.hypot(dz).max(0.01)
    }
    pub fn folk(&self) -> impl Iterator<Item = &Npc> {
        self.npcs.iter().flatten()
    }
    pub fn find(&self, uid: u32) -> Option<&Npc> {
        self.folk().find(|n| n.uid == uid)
    }
    pub fn find_mut(&mut self, uid: u32) -> Option<&mut Npc> {
        self.npcs.iter_mut().flatten().find(|n| n.uid == uid)
    }
    pub fn friends(&self) -> i64 {
        self.folk().filter(|n| n.st == St::Follow).count() as i64
    }
    pub fn dust(&mut self, p: Vec3, c: u32, n: usize) {
        for _ in 0..n {
            let r = &mut self.rng;
            let v = Vec3::new(r.r() - 0.5, 0.8 + r.r() * 1.2, r.r() - 0.5);
            let (life, r1) = (0.5 + r.r() * 0.5, 0.8 + r.r() * 0.5);
            self.out.fx.push(Fx::Puff { p, v, life, a: 0.55, r: [0.12, r1], c, g: 1.5 });
        }
    }
    pub fn blood(&mut self, p: Vec3) {
        for _ in 0..3 {
            let r = &mut self.rng;
            let v = Vec3::new(r.r() - 0.5, r.r() * 0.6, r.r() - 0.5);
            self.out.fx.push(Fx::Puff { p, v, life: 0.35, a: 0.75, r: [0.08, 0.42], c: 0x5e0c08, g: 3.0 });
        }
    }
    pub fn smoke(&mut self, p: Vec3, n: usize, c: u32) {
        for _ in 0..n {
            let r = &mut self.rng;
            let q = p + Vec3::new(r.r() - 0.5, r.r() * 0.8, r.r() - 0.5);
            let v = Vec3::new(r.r() - 0.5, 0.5 + r.r(), r.r() - 0.5);
            let life = 1.6 + r.r();
            self.out.fx.push(Fx::Puff { p: q, v, life, a: 0.5, r: [0.5, 2.4], c, g: 0.0 });
        }
    }

    // 챕터 준비
    pub fn begin(&mut self, i: usize) {
        self.s.ch = i;
        self.ch = mapgen::shuffle(&self.all[i], self.s.seed + i as i64 * 977);
        self.isle = mapgen::build(&self.ch);
        self.save();
        self.run = self.s.clone();
        self.npcs.clear();
        self.items.clear();
        self.crates.clear();
        self.flares.clear();
        self.nades.clear();
        self.notes.clear();
        self.bullets.clear();
        self.plane = None;
        self.tm = 0.0;
        self.last = false;
        self.no_ammo = 0.0;
        self.last_drop = 0.0;
        self.near = Near::None;
        self.inp = Inp::default();
        self.out.stage = true;
        self.out.fx.clear();
        let (s, goal) = (self.land().start, self.land().goal);
        self.me = Me::new(s, if self.ch.survive > 0.0 { 0.0 } else { yaw_to(s, goal) });
        self.me.cur = (self.s.guns[0].is_none() && self.s.guns[1].is_some()) as usize;
        let survive = self.ch.survive > 0.0;
        let first = self.s.guns.iter().all(|g| g.is_none()).then(|| self.ch.villages.first().map(|v| [v[0] as f32, v[1] as f32])).flatten();
        let mut used: Vec<[f32; 2]> = vec![];
        for k in 0..self.ch.foes + self.ch.pals {
            let foe = k < self.ch.foes;
            let min = match (foe, survive) { (true, true) => 34.0, (true, false) => 80.0, (false, true) => 28.0, _ => 50.0 };
            let [x, z] = self.spot(min, survive, first, &mut used);
            self.npc(if foe { Kind::Foe } else { Kind::Pal }, x, z);
        }
        self.scatter_loot(first);
        for q in self.ch.notes.clone() {
            let (x, z) = (q[0] as f32, q[1] as f32);
            let p = Vec3::new(x, self.land().height(x, z), z);
            let uid = self.uid();
            self.notes.push(Note { uid, p, got: false });
        }
        let z0 = self.ch.zones[0];
        self.z = Zone { x: goal.x * 0.1, z: goal.z * 0.1, r: z0[0], t: z0[1], dmg: 0.8, len: 1.0, ..default() };
        self.next_circle();
    }
    fn spot(&mut self, min: f32, survive: bool, first: Option<[f32; 2]>, used: &mut Vec<[f32; 2]>) -> [f32; 2] {
        let s = self.land().start;
        for k in 0..400 {
            let a = self.rng.r() * 6.28;
            let d = self.rng.r().sqrt() * if survive { 60.0 } else { 165.0 };
            let (x, z) = (a.cos() * d, a.sin() * d);
            let l = self.land();
            let mut q = Vec3::new(x, l.height(x, z), z);
            let o = q;
            if q.y < 2.6 {
                continue;
            }
            l.push(&mut q, 0.8, 1.7);
            if q.distance(o) > 0.01
                || l.houses.iter().any(|h| (h[0] - x).abs() < h[2] / 2.0 + 1.0 && (h[1] - z).abs() < h[3] / 2.0 + 1.0)
                || (x - s.x).hypot(z - s.z) < min
                || first.is_some_and(|b| !survive && min > 60.0 && (x - b[0]).hypot(z - b[1]) < 62.0)
                || used.iter().any(|u| (u[0] - x).hypot(u[1] - z) < 34.0 - k as f32 * 0.09)
            {
                continue;
            }
            used.push([x, z]);
            return [x, z];
        }
        [0.0, -40.0]
    }
    fn scatter_loot(&mut self, first: Option<[f32; 2]>) {
        let tot: f32 = LOOT.iter().map(|l| l.1).sum();
        let r = &mut self.rng;
        let mut sure = vec![r.pick(&["m416", "akm", "ump45"]), r.pick(&["m416", "akm", "ump45", "kar98"]), r.pick(&["dot", "holo", "x2"]), r.pick(&["helm1", "vest1"]), "bandage", r.pick(&["comp", "vgrip", "extmag"])];
        sure.reverse();
        let mut spots = self.isle.land.loot.clone();
        if let Some(f) = first {
            // 첫 마을에는 총이 꼭 있다
            spots.sort_by(|a, b| (a.x - f[0]).hypot(a.z - f[1]).total_cmp(&(b.x - f[0]).hypot(b.z - f[1])));
            for i in (1..spots.len().min(12)).rev() {
                spots.swap(i, r.n(i + 1));
            }
        }
        for p in spots {
            let id = if first.is_some() && !sure.is_empty() {
                sure.pop().unwrap()
            } else {
                let mut q = self.rng.r() * tot;
                LOOT.iter().find(|l| { q -= l.1; q < 0.0 }).map_or("5.56", |l| l.0)
            };
            self.put(id, p, 0, None);
            if let Some(w) = fire(id) {
                self.put(w.ammo, p + Vec3::new(0.45, 0.0, 0.2), 0, None);
                if self.rng.r() < 0.6 {
                    self.put(w.ammo, p + Vec3::new(-0.4, 0.0, 0.3), 0, None);
                }
            }
        }
    }
    /// n이 0이면 그 물건의 기본 개수
    pub fn put(&mut self, id: Id, p: Vec3, n: i32, gun: Option<Gun>) {
        let n = if n > 0 { n } else { item(id).map_or(1, |i| i.2) };
        let (uid, yaw) = (self.uid(), self.rng.r() * 6.28);
        self.items.push(Item { uid, id, n, gun, p, yaw });
    }
    pub fn npc(&mut self, kind: Kind, x: f32, z: f32) -> usize {
        let uid = self.uid();
        let y = self.land().height(x, z);
        let r = &mut self.rng;
        let last = kind == Kind::Last;
        let mut gun = Gun::new(if last { "mutant" } else { r.pick(&["m416", "akm", "ump45", "m416", "kar98"]) });
        gun.sc = if last { [Some("dot"), Some("x4")] } else { [r.pick(&[None, Some("dot"), Some("holo")]), None] };
        let mut lv = |p: f32| if r.r() < 0.5 { 1 } else if r.r() < p { 2 } else { 0 };
        let arm = [lv(0.5), lv(0.4)];
        let p = Vec3::new(x, y, z);
        let yaw = r.r() * 6.28;
        let n = Npc {
            uid, kind, who: if last { 0 } else { 1 + r.n(7) }, gun, name: r.pick(&NAMES), p, yaw, st: St::Idle, hp: 100.0, arm, aware: 0.0, cd: r.r() * 0.3, t: 0.0, wait: r.r() * 4.0, home: [x, z], w: [0.0; 2], stance: 0, call: kind == Kind::Foe, gift: kind == Kind::Pal, pitch: 0.0,
            los: false, see: false, seen: -9.0, shot_at: -9.0, look: 0.0, to: None, tw: 0.0, hold: false, torch: false, foe: None, tg: None, strafe: 0.0, sd: 0.0, fire: None, burst: None, lost: 0.0, mark: 0.0, told: false, meds: 2, gave: -99.0, cry: 6.0, stop: 0.0, off: [0.0; 2], go: false,
            av: 0.0, side: 1.0, say: (String::new(), 0.0), alert: false, chute: None, fall: 0.0, kick: false, foot: 0.0, pose: Pose { pos: p, yaw, ..default() },
        };
        self.npcs.push(Some(n));
        self.npcs.len() - 1
    }
    pub fn drop_pair(&mut self, mut x: f32, mut z: f32) {
        let l = x.hypot(z);
        if l > 175.0 {
            x *= 175.0 / l;
            z *= 175.0 / l;
        }
        self.snd("plane", 1.0);
        let a = self.rng.r() * 6.28;
        self.plane = Some(Plane { t: 0.0, x, z, a });
        for i in 0..2 {
            let b = self.rng.r() * 6.28;
            let d = 5.0 + i as f32 * 5.0;
            let k = self.npc(Kind::Foe, x + b.cos() * d, z + b.sin() * d);
            let n = self.npcs[k].as_mut().unwrap();
            n.st = St::Drop;
            n.call = false;
            n.alert = true;
            n.p.y += 62.0 + i as f32 * 9.0;
            n.chute = Some(0.01);
        }
    }

    // 가방과 부품
    pub fn give(&mut self, id: Id, n: i32) {
        if scope(id).is_some() || part(id).is_some() {
            *self.s.bag.entry(id).or_default() += 1;
            self.equip(id, None);
        } else if let Some((k, l)) = armor(id) {
            self.s.arm[k] = self.s.arm[k].max(l);
        } else {
            *self.s.inv.entry(id).or_default() += n;
        }
    }
    /// 부품을 맞는 총의 빈 칸에 끼운다. 지금 든 총이 먼저
    pub fn equip(&mut self, id: Id, only: Option<usize>) -> bool {
        let cur = self.me.cur;
        for i in only.map_or(vec![cur, 1 - cur], |i| vec![i]) {
            let Some(o) = self.s.guns[i].as_mut() else { continue };
            if let Some(s) = scope(id) {
                let k = if o.mutant() && s.tube && o.sc[1].is_none() {
                    1
                } else if o.sc[0].is_none() {
                    0
                } else if o.mutant() && o.sc[1].is_none() {
                    1
                } else {
                    continue;
                };
                o.sc[k] = Some(id);
            } else if let Some(q) = part(id) {
                if !rig(o.id).contains(&q.slot) || o.part[q.slot].is_some() || !q.guns.is_empty() && !q.guns.contains(&o.id) {
                    continue;
                }
                o.part[q.slot] = Some(id);
            }
            if let Some(n) = self.s.bag.get_mut(id) {
                *n = (*n - 1).max(0);
            }
            return true;
        }
        false
    }
    pub fn unequip(&mut self, i: usize, k: usize) {
        let Some(o) = self.s.guns[i].as_mut() else { return };
        let Some(id) = (if k < 2 { o.sc[k].take() } else { o.part[k - 2].take() }) else { return };
        let w = o.stats();
        let extra = (o.mag - w.mag).max(0);
        o.mag -= extra;
        *self.s.bag.entry(id).or_default() += 1;
        *self.s.inv.entry(w.ammo).or_default() += extra;
        self.me.sk = 0.0;
        self.inp.scope = false;
    }
    fn by_feet(&mut self) -> Vec3 {
        self.me.p + Vec3::new(self.rng.r() - 0.5, 0.0, self.rng.r() - 0.5)
    }
    pub fn drop_gun(&mut self, i: usize) {
        let Some(o) = self.s.guns[i].take() else { return };
        let p = self.by_feet();
        self.put(o.id, p, 1, Some(o));
        self.me.rel = 0.0;
        self.inp.scope = false;
        self.me.sk = 0.0;
        if self.me.cur == i && self.s.guns[1 - i].is_some() {
            self.me.cur = 1 - i;
        }
    }
    /// 하나 집는다. 총은 빈 칸에, 없으면 든 총과 바꾼다. 부품은 맞는 총에 바로 끼운다
    pub fn take(&mut self, id: Id, n: i32, g: Option<Gun>, at: Vec3) -> bool {
        if let Some((k, l)) = armor(id) {
            let o = self.s.arm[k];
            if o >= l {
                self.say("지금 것보다 좋지 않다.", 1.4);
                return false;
            }
            self.s.arm[k] = l;
            if o > 0 {
                self.put(intern(&format!("{}{o}", ["helm", "vest"][k])).unwrap(), at + Vec3::X * 0.3, 0, None);
            }
        } else if fire(id).is_some() {
            let bare = self.bare();
            let k = self.s.guns.iter().position(|g| g.is_none()).unwrap_or_else(|| {
                let k = self.me.cur;
                self.drop_gun(k);
                k
            });
            self.s.guns[k] = Some(g.unwrap_or_else(|| Gun::new(id)));
            self.me.rel = 0.0;
            if bare || self.s.guns[1 - k].is_none() || k == self.me.cur {
                self.me.cur = k;
                self.me.away = false;
                self.me.cd = 0.45;
            }
            for q in self.s.bag.keys().copied().collect::<Vec<_>>() {
                if self.s.b(q) > 0 {
                    self.equip(q, Some(k));
                }
            }
        } else {
            self.give(id, n);
        }
        self.say(if n > 1 { format!("{} {n}", nm(id)) } else { nm(id).into() }, 1.4);
        true
    }
    pub fn pickup(&mut self, what: Near) {
        match what {
            Near::None => {}
            Near::Rev(n) => {
                if self.me.cast.is_none() {
                    self.inp.scope = false;
                    self.me.cast = Some((Cast::Rev(n), 4.0, 4.0));
                }
            }
            Near::Crate(_) => self.open_bag(),
            Near::Item(u) => {
                let Some(i) = self.items.iter().position(|i| i.uid == u) else { return };
                let it = self.items.remove(i);
                if self.take(it.id, it.n, it.gun.clone(), it.p) {
                    self.snd("pick", 0.8);
                    if self.near == what {
                        self.near = Near::None;
                    }
                } else {
                    self.items.push(it);
                }
            }
        }
    }
    pub fn find_item(&self) -> Near {
        let (p, c, f) = (self.me.p, self.me.cam.translation, fwd(self.me.yaw, self.me.pitch));
        if let Some(n) = self.folk().find(|n| n.st == St::Down && n.p.distance(p) < 2.4) {
            return Near::Rev(n.uid);
        }
        let all = self.items.iter().map(|i| (i.p, Near::Item(i.uid))).chain(self.crates.iter().map(|i| (i.p, Near::Crate(i.uid))));
        let mut best = (2.3, Near::None);
        for (q, n) in all {
            let d = (q.x - p.x).hypot(q.z - p.z);
            if d > 2.3 || (q.y - p.y).abs() > 1.5 {
                continue;
            }
            let s = d * 0.4 + (1.0 - (q + Vec3::Y * 0.1 - c).normalize_or_zero().dot(f)) * 6.0;
            if s < best.0 {
                best = (s, n);
            }
        }
        best.1
    }
    /// 발밑에 있는 것: 이름, 개수, 어디에서
    pub fn around(&self) -> Vec<(Id, i32, Near, usize)> {
        let p = self.me.p;
        let mut v: Vec<_> = self.items.iter().filter(|i| i.p.distance(p) < 3.2).map(|i| (i.id, i.n, Near::Item(i.uid), 0)).collect();
        for c in self.crates.iter().filter(|c| c.p.distance(p) < 3.2) {
            v.extend(c.v.iter().enumerate().map(|(k, e)| (e.id, e.n, Near::Crate(c.uid), k)));
        }
        v
    }
    pub fn open_bag(&mut self) {
        if self.mode != Mode::Play {
            return;
        }
        self.mode = Mode::Bag;
        self.inp = Inp::default();
        self.show(Card::Bag);
    }
    pub fn show(&mut self, c: Card) {
        self.card = Some(c);
        self.out.ui = true;
    }
    pub fn play(&mut self) {
        self.mode = Mode::Play;
        self.card = None;
        self.out.ui = true;
        self.inp = Inp::default();
    }
    pub fn save(&mut self) {
        self.out.save = Some(Some(self.s.save()));
        self.saved = Some(self.s.clone());
    }

    // 챕터 카드, 상점, 끝
    pub fn intro(&mut self, i: usize) {
        self.begin(i);
        self.mode = Mode::Card;
        self.later.clear();
        let c = self.ch.clone();
        let card = Card::Text { small: format!("{}장 · {}", i + 1, c.time), title: c.name.into(), p: c.card.iter().map(|s| s.to_string()).collect(), tally: vec![], btns: vec![("눈을 뜬다".into(), Act::Play, false)] };
        self.show(card);
        let goal = c.goal_text;
        self.later.push((0.05, Act::Say(goal, 5.0)));
        if i == 0 {
            self.later.push((5.5, Act::Say("맨손이다. 가까운 집에 들어가 총과 부품을 줍자.", 6.0)));
            self.later.push((12.5, Act::Say("앉거나 엎드리면 늦게 들킨다. 손을 드는 사람을 잘 볼 것.", 6.0)));
        }
    }
    /// 지금 가진 총에 쓸 수 있는 것만 판다
    pub fn fits(&self, id: Id) -> bool {
        let mine: Vec<&Gun> = self.s.guns.iter().flatten().collect();
        if is_ammo(id) {
            return mine.is_empty() || mine.iter().any(|o| fire(o.id).unwrap().ammo == id);
        }
        if let Some(q) = part(id) {
            return self.s.b(id) == 0 && mine.iter().any(|o| rig(o.id).contains(&q.slot) && o.part[q.slot].is_none() && (q.guns.is_empty() || q.guns.contains(&o.id)));
        }
        if scope(id).is_some() {
            return self.s.b(id) == 0 && !mine.iter().any(|o| o.sc.contains(&Some(id)));
        }
        if fire(id).is_some() {
            return mine.len() < 2 && !mine.iter().any(|o| o.id == id);
        }
        armor(id).is_none_or(|(k, l)| self.s.arm[k] < l)
    }
    pub fn clear_ch(&mut self) {
        let fr = self.friends();
        self.s.spared += fr;
        let next = self.s.ch + 1;
        if fr == 0 {
            return self.act(Act::Shop(next));
        }
        self.mode = Mode::Card;
        self.show(Card::Text { small: String::new(), title: format!("{fr}명이 배웅했다"), p: vec!["\"먼저 가. 우리는 여기까지야.\" 다들 손을 흔들었다. 이번에는 확실히, 흔드는 쪽이었다.".into()], tally: vec![], btns: vec![("돌아보지 않고 간다".into(), Act::Shop(next), false)] });
    }
    pub fn finish(&mut self, shot: bool) {
        self.mode = Mode::End;
        self.out.save = Some(None);
        self.saved = None;
        self.later.push((if shot { 2.6 } else { 1.8 }, Act::EndCard(shot)));
    }
    pub fn die(&mut self, why: Option<&'static str>) {
        if self.mode != Mode::Play {
            return;
        }
        self.me.nade = None;
        self.mode = Mode::Dead;
        self.me.dead_t = 0.0;
        self.inp = Inp::default();
        self.snd("hurt", 1.0);
        self.out.feed.push((format!("{}  [처치]  나", why.unwrap_or("자기장")), false));
        self.later.clear();
        self.later.push((2.3, Act::DeadCard));
    }
    pub fn pause(&mut self) {
        if self.mode == Mode::Play {
            self.mode = Mode::Pause;
            self.inp = Inp::default();
            self.show(Card::Pause);
        }
    }
    pub fn act(&mut self, a: Act) {
        self.out.ui = true;
        match a {
            Act::New => {
                self.s = Save::new((self.rng.r() * 1e9) as i64);
                self.kills = 0;
                self.intro(0);
            }
            Act::Continue => {
                if let Some(s) = self.saved.clone() {
                    self.s = s;
                    let c = self.s.ch;
                    self.intro(c);
                }
            }
            Act::Diff => {
                self.opt.diff = (self.opt.diff + 1) % 3;
                self.out.opt = true;
            }
            Act::Gfx => {
                self.opt.low ^= true;
                self.out.opt = true;
            }
            Act::Sound => {
                self.opt.sound ^= true;
                self.out.opt = true;
            }
            Act::Sens(d) => {
                self.opt.sens = ((self.opt.sens * 10.0).round() / 10.0 + d as f32 * 0.1).clamp(0.2, 3.0);
                self.out.opt = true;
            }
            Act::Play => self.play(),
            Act::Intro(i) => self.intro(i),
            Act::Shop(i) => {
                self.mode = Mode::Shop;
                self.s.ch = i;
                self.save();
                self.show(Card::Shop(i));
            }
            Act::Buy(id, n, cost) => {
                if self.s.money < cost || !self.fits(id) {
                    return;
                }
                self.s.money -= cost;
                if let Some(w) = fire(id) {
                    if let Some(k) = self.s.guns.iter().position(|g| g.is_none()) {
                        self.s.guns[k] = Some(Gun::new(id));
                        *self.s.inv.entry(w.ammo).or_default() += 30;
                    }
                } else {
                    self.give(id, n);
                }
                self.save();
                self.snd("pick", 0.8);
            }
            Act::Restart | Act::RestartEasy => {
                if a == Act::RestartEasy {
                    self.opt.diff = 0;
                    self.out.opt = true;
                }
                self.s = self.run.clone();
                let c = self.s.ch;
                self.intro(c);
            }
            Act::Pause => self.show(Card::Pause),
            Act::Keys => self.show(Card::Keys),
            Act::Quit => self.out.quit = true,
            Act::Say(t, s) => self.say(t, s),
            Act::DeadCard => {
                let mut btns = vec![("다시 시작".to_string(), Act::Restart, false)];
                if self.opt.diff != 0 {
                    btns.push(("쉬움으로 다시".into(), Act::RestartEasy, true));
                }
                self.show(Card::Text { small: String::new(), title: "꿈에서는 죽지 않는다".into(), p: vec!["베개를 뒤집고 다시 눈을 감는다. 이 장의 처음으로 돌아간다.".into()], tally: vec![], btns });
            }
            Act::EndCard(shot) => {
                let (t, p) = ending(self.s.pal, shot);
                let row = |a: &str, n: i64| (a.to_string(), format!("{n}명, {}", won(n * REWARD_MONEY)));
                let tally = vec![row("신호탄을 던지던 사람", self.s.foe), row("손을 흔들던 사람", self.s.pal), ("끝까지 같이 걸은 사람".into(), format!("{}명", self.s.spared))];
                self.show(Card::Text { small: String::new(), title: t.into(), p, tally, btns: vec![("처음부터 다시".into(), Act::New, false)] });
            }
            Act::Get(n, k) => match n {
                Near::Crate(u) => {
                    let Some(i) = self.crates.iter().position(|c| c.uid == u) else { return };
                    if k >= self.crates[i].v.len() {
                        return;
                    }
                    let (e, p) = (self.crates[i].v.remove(k), self.crates[i].p);
                    if self.take(e.id, e.n, e.gun.clone(), p) {
                        self.snd("pick", 0.8);
                        if self.crates[i].v.is_empty() {
                            self.crates.remove(i);
                        }
                    } else {
                        self.crates[i].v.insert(k, e);
                    }
                }
                n => self.pickup(n),
            },
            Act::Use(id) => {
                self.play();
                self.use_item(id);
            }
            Act::Equip(id) => {
                if !self.equip(id, None) {
                    self.say("끼울 자리가 없다.", 1.4);
                }
            }
            Act::DropInv(id) => {
                let n = self.s.n(id).min(item(id).map_or(1, |i| i.2));
                if n > 0 {
                    *self.s.inv.get_mut(id).unwrap() -= n;
                    let p = self.by_feet();
                    self.put(id, p, n, None);
                }
            }
            Act::DropBag(id) => {
                if self.s.b(id) > 0 {
                    *self.s.bag.get_mut(id).unwrap() -= 1;
                    let p = self.by_feet();
                    self.put(id, p, 1, None);
                }
            }
            Act::Unequip(i, k) => self.unequip(i, k),
            Act::DropGun(i) => self.drop_gun(i),
        }
    }

    // 자기장과 챕터 규칙
    fn next_circle(&mut self) {
        let Some(n) = self.ch.zones.get(self.z.i + 1).copied() else {
            self.z.nr = 0.0;
            return;
        };
        let g = self.land().goal;
        let slack = (self.z.r - n[0]).min(n[0] * 0.55).max(0.0);
        let (a, d) = (self.rng.r() * 6.28, self.rng.r() * slack);
        let (mut x, mut z) = (g.x + a.cos() * d, g.z + a.sin() * d);
        let (q, mx) = ((x - self.z.x).hypot(z - self.z.z), self.z.r - n[0]);
        if q > mx {
            x = self.z.x + (x - self.z.x) * mx / q;
            z = self.z.z + (z - self.z.z) * mx / q;
        }
        if (x - g.x).hypot(z - g.z) > n[0] - 6.0 {
            (x, z) = (g.x, g.z);
        }
        (self.z.nx, self.z.nz, self.z.nr) = (x, z, n[0]);
    }
    fn step_zone(&mut self, dt: f32) {
        let next = self.ch.zones.get(self.z.i + 1).is_some();
        let shrink_t = self.ch.zones[self.z.i][2];
        let z = &mut self.z;
        z.t -= dt;
        if z.t <= 0.0 {
            if next && !z.shrink {
                z.shrink = true;
                z.len = shrink_t;
                z.t = shrink_t;
                z.o = [z.x, z.z, z.r];
                self.say("자기장이 줄어들기 시작한다!", 2.6);
            } else if z.shrink {
                z.shrink = false;
                z.i += 1;
                (z.x, z.z, z.r) = (z.nx, z.nz, z.nr);
                let t = self.ch.zones[z.i][1];
                z.t = if t > 0.0 { t } else { 9999.0 };
                z.dmg *= 1.9;
                self.next_circle();
            }
        }
        let z = &mut self.z;
        if z.shrink {
            let k = 1.0 - z.t / z.len;
            z.x = lerp(z.o[0], z.nx, k);
            z.z = lerp(z.o[1], z.nz, k);
            z.r = lerp(z.o[2], z.nr, k);
        }
        if !self.last && (self.me.p.x - z.x).hypot(self.me.p.z - z.z) > z.r {
            self.me.hp -= z.dmg * dt;
            self.out.hurt = Some(self.out.hurt.unwrap_or(0.0).max(0.3));
            if self.msg_t <= 0.0 {
                self.say("안전구역 밖이다!", 1.2);
            }
            if self.me.hp <= 0.0 {
                self.die(None);
            }
        }
    }
    fn step_rules(&mut self, dt: f32) {
        self.tm += dt;
        self.step_zone(dt);
        if self.mode != Mode::Play {
            return;
        }
        let p = self.me.p;
        let goal = self.land().goal;
        let gd = (p.x - goal.x).hypot(p.z - goal.z);
        let fr = self.friends();
        for i in 0..self.notes.len() {
            let n = &mut self.notes[i];
            if !n.got && (n.p.x - p.x).hypot(n.p.z - p.z) < 1.9 {
                n.got = true;
                let t = self.ch.note_lines[self.me.notes % self.ch.note_lines.len()];
                self.me.notes += 1;
                self.say(t, 6.5);
                self.snd("pick", 0.8);
            }
        }
        let left_notes = self.notes.iter().filter(|n| !n.got).count();
        if self.ch.survive > 0.0 {
            let left = self.ch.survive - self.tm;
            if self.last {
                return;
            }
            if left > 12.0 && self.tm - self.last_drop > 24.0 {
                self.last_drop = self.tm;
                let a = self.rng.r() * 6.28;
                self.drop_pair(self.z.x + a.cos() * 24.0, self.z.z + a.sin() * 24.0);
                self.say("수송기 접근. 두 명이 낙하한다.", 3.0);
                if self.rng.r() < 0.6 {
                    let b = a + 2.5;
                    let k = self.npc(Kind::Pal, b.cos() * 45.0, b.sin() * 45.0);
                    self.npcs[k].as_mut().unwrap().aware = 1.0;
                }
            }
            if left <= 0.0 {
                self.s.spared += fr;
                for n in std::mem::take(&mut self.npcs).into_iter().flatten().filter(|n| n.st != St::Dead) {
                    self.smoke(n.p + Vec3::Y * 0.6, 5, 0xdfe3e6);
                }
                for f in &mut self.flares {
                    f.done = true;
                }
                self.inp.scope = false;
                self.last = true;
                let q = p + fwd(self.me.yaw, 0.0) * 36.0;
                let k = self.npc(Kind::Last, q.x, q.z);
                let mut n = self.npcs[k].take().unwrap();
                n.st = St::Last;
                n.call = false;
                n.name = "나";
                n.arm = [0, 0];
                self.land().push(&mut n.p, 0.5, 1.7);
                self.npcs[k] = Some(n);
                self.say("총성이 멎었다. 안개 속에서 한 사람이 걸어온다.", 6.0);
            }
        } else if self.ch.fare > 0 {
            let have = self.s.money + fr * self.ch.share;
            if gd < 6.0 {
                if have >= self.ch.fare {
                    self.s.money -= (self.ch.fare - fr * self.ch.share).max(0);
                    return self.clear_ch();
                }
                if self.msg_t <= 0.0 {
                    self.say(format!("뱃사공이 고개를 젓는다. {} 모자라다.", won(self.ch.fare - have)), 2.4);
                }
            }
            if have < self.ch.fare && self.tm - self.last_drop > 25.0 && !self.folk().any(|n| n.kind == Kind::Foe && n.st != St::Dead && (gd > 40.0 || n.p.distance(p) < 80.0)) {
                self.last_drop = self.tm;
                let (a, b) = (self.rng.r() * 40.0 - 20.0, 25.0 + self.rng.r() * 20.0);
                self.drop_pair(p.x + a, p.z + b);
                self.say("부르지도 않았는데 수송기가 온다.", 3.0);
            }
        } else if gd < 3.6 {
            if left_notes == 0 {
                return self.clear_ch();
            }
            if self.msg_t <= 0.0 {
                self.say(format!("문이 열리지 않는다. 수첩이 {left_notes}장 남았다."), 2.4);
            }
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.msg_t -= dt;
        if matches!(self.mode, Mode::Play | Mode::Dead | Mode::End) {
            for l in &mut self.later {
                l.0 -= dt;
            }
            while let Some(i) = self.later.iter().position(|l| l.0 <= 0.0) {
                let a = self.later.remove(i).1;
                self.act(a);
            }
        }
        match self.mode {
            Mode::Title => {
                self.tm += dt;
                for i in 0..self.npcs.len() {
                    let Some(mut n) = self.npcs[i].take() else { continue };
                    n.p.y -= dt * 1.4;
                    if n.p.y < self.land().height(n.p.x, n.p.z) {
                        n.p.y += 34.0;
                    }
                    n.pose.pos = n.p;
                    self.npcs[i] = Some(n);
                }
            }
            Mode::Play | Mode::Dead | Mode::End => {
                if self.mode == Mode::Play {
                    self.step_me(dt);
                }
                self.step_folk(dt);
                self.step_bullets(dt);
                self.step_nades(dt);
                self.step_flares(dt);
                if self.mode == Mode::Play {
                    self.step_rules(dt);
                }
                if let Some(p) = &mut self.plane {
                    p.t += dt;
                    if p.t > 8.0 {
                        self.plane = None;
                    }
                }
            }
            _ => {}
        }
        self.step_cam(dt);
    }
}
static SCOPES_IRON: Scope = Scope { id: "iron", name: "기계식 조준기", mag: 1.15, tube: false };
