//! 화면 없이 게임을 돌려 규칙을 점검한다. cargo test --release
use crate::{data::*, folk::At, game::*};
use bevy::prelude::*;

const DT: f32 = 1.0 / 30.0;
fn game(seed: u32, diff: usize) -> Game {
    let mut g = Game::new(seed.wrapping_mul(2654435761), Opt { sens: 1.0, low: true, fpp: false, diff, sound: true }, None);
    g.act(Act::New);
    g
}
fn run(g: &mut Game, s: f32) {
    for _ in 0..(s / DT) as usize {
        g.step(DT);
    }
}
fn quiet(seed: u32) -> Game {
    let mut g = game(seed, 1);
    g.play();
    g.npcs.clear();
    g
}
/// 파밍하고, 보이는 적과 싸우고, 목적지로 가는 자동 플레이어
struct Bot {
    stuck: f32,
    side: f32,
    old: Vec3,
    skip: Vec<u32>,
    aim: f32,
}
impl Bot {
    /// 집에 드나들 때는 문을 거친다
    fn via(g: &Game, p: Vec3, to: Vec3) -> Vec3 {
        let l = g.land();
        let house = |q: Vec3| l.houses.iter().position(|h| (h[0] - q.x).abs() < h[2] / 2.0 + 0.1 && (h[1] - q.z).abs() < h[3] / 2.0 + 0.1);
        let (a, b) = (house(p), house(to));
        let Some(k) = a.or(b) else { return to };
        let h = l.houses[k];
        let mine: Vec<_> = l.doors.iter().filter(|d| (d[0] - h[0]).abs() < h[2] / 2.0 && (d[2] - h[1]).abs() < h[3] / 2.0 + 0.1).collect();
        let edge = |d: &[f32; 3]| (d[2] - h[1]).abs() > h[3] / 2.0 - 0.05;
        let wall = mine.iter().find(|d| !edge(d)).map(|d| Vec3::new(d[0], p.y, d[2]));
        // 칸막이 건너편이면 가운데 문으로
        let cross = |from: Vec3, to: Vec3| -> Option<Vec3> {
            let w = wall?;
            let s = (from.x - w.x).signum();
            if s == (to.x - w.x).signum() {
                return None;
            }
            Some(if (from.z - w.z).abs() < 0.3 { w - Vec3::X * s * 0.7 } else { w + Vec3::X * s * 0.6 })
        };
        if a == b {
            return cross(p, to).unwrap_or(to);
        }
        let Some(d) = mine.iter().filter(|d| edge(d)).min_by(|x, y| (x[0] - p.x).hypot(x[2] - p.z).total_cmp(&(y[0] - p.x).hypot(y[2] - p.z))) else { return to };
        let out = (d[2] - h[1]).signum();
        let (front, back) = (Vec3::new(d[0], p.y, d[2] + out * 1.6), Vec3::new(d[0], p.y, d[2] - out * 0.8));
        if a.is_some() {
            return cross(p, back).unwrap_or(if (p.x - d[0]).abs() < 0.3 { front } else { back });
        }
        let side = (p.z - h[1]) * out;
        if (p.x - d[0]).abs() < 0.35 && side > 0.0 {
            back
        } else if side < h[3] / 2.0 + 0.9 {
            Vec3::new(if (p.x - h[0]).abs() < h[2] / 2.0 + 1.0 { h[0] + (p.x - h[0]).signum() * (h[2] / 2.0 + 1.8) } else { p.x }, p.y, front.z + out)
        } else {
            front
        }
    }
    fn go(&mut self, g: &mut Game, to: Vec3, sprint: bool) {
        let way = Self::via(g, g.me.p, to);
        let sprint = sprint && way == to;
        let to = way;
        self.stuck -= DT;
        let mut y = yaw_to(g.me.p, to);
        if self.stuck > 0.0 {
            y += self.side * 1.3;
        }
        g.me.yaw += wrap(y - g.me.yaw) * 0.4;
        g.me.pitch *= 0.8;
        (g.inp.mx, g.inp.my, g.inp.shift) = (0.0, -1.0, sprint);
        let v = g.me.v.x.hypot(g.me.v.z);
        if v < 0.6 && self.stuck < -0.8 {
            self.stuck = 0.8 + g.rng.r();
            self.side = if g.rng.r() < 0.5 { 1.0 } else { -1.0 };
            g.inp.jump = true;
        }
    }
    fn think(&mut self, g: &mut Game) {
        g.inp.fire = false;
        (g.inp.mx, g.inp.my, g.inp.shift) = (0.0, 0.0, false);
        let p = g.me.p;
        let eye = p + Vec3::Y * g.me.h;
        if g.me.cast.is_some() {
            return;
        }
        let armed = g.gun().is_some_and(|o| o.mag + g.s.n(fire(o.id).unwrap().ammo) > 0);
        let foe = g.folk().filter(|n| n.kind == Kind::Foe && n.st != St::Dead && n.los && n.p.distance(p) < 110.0 && g.land().sees(eye, n.p + Vec3::Y * 1.1)).min_by(|a, b| a.p.distance(p).total_cmp(&b.p.distance(p))).map(|n| (n.p, n.stance, n.w));
        if let Some((q, st, v)) = foe
            && armed
        {
            let c = g.me.cam.translation;
            let d = c.distance(q);
            let w = g.w().unwrap();
            let lead = Vec3::new(v[0], 0.0, v[1]) * d / w.v;
            let t = q + lead + Vec3::Y * if st > 0 { 0.7 } else { 1.15 };
            let e = t - c;
            let (y, pt) = ((-e.x).atan2(-e.z), e.y.atan2(e.x.hypot(e.z)));
            let k = 0.16;
            g.me.yaw += wrap(y - g.me.yaw) * k;
            g.me.pitch += (pt - g.me.pitch) * k;
            g.inp.scope = true;
            self.aim = wrap(y - g.me.yaw).abs() + (pt - g.me.pitch).abs();
            if g.gun().unwrap().mag == 0 {
                g.reload();
            }
            g.inp.fire = self.aim < 0.03 && g.me.sk > 0.9 && (w.auto || (g.tm * 4.0) as i32 % 2 == 0);
            g.inp.mx = if (g.tm * 0.7).sin() > 0.0 { 0.6 } else { -0.6 };
            return;
        }
        g.inp.scope = false;
        if g.me.hp < 70.0 && (g.s.n("kit") > 0 || g.s.n("bandage") > 0) {
            return g.best();
        }
        if let Some(o) = g.gun()
            && o.mag < 10
        {
            g.reload();
        }
        let down = g.folk().find(|n| n.st == St::Down).map(|n| (n.uid, n.p));
        if let Some(n) = down {
            if n.1.distance(p) < 2.2 { g.pickup(Near::Rev(n.0)) } else { self.go(g, n.1, true) }
            return;
        }
        // 줍기: 시간이 있을 때만
        let want = |g: &Game, i: &Item| fire(i.id).is_some() && g.s.guns.iter().any(|x| x.is_none()) || is_ammo(i.id) && g.s.n(i.id) < 90 || matches!(i.id, "kit" | "bandage" | "medkit") || armor(i.id).is_some_and(|(k, l)| g.s.arm[k] < l) || part(i.id).is_some() || scope(i.id).is_some();
        let rich = g.gun().is_some() && g.tm > 150.0;
        let it = g.items.iter().filter(|i| !self.skip.contains(&i.uid) && !rich && i.p.distance(p) < 70.0 && want(g, i)).min_by(|a, b| a.p.distance(p).total_cmp(&b.p.distance(p))).map(|i| (i.uid, i.p));
        let z = &g.z;
        let safe = (p.x - z.x).hypot(p.z - z.z) < z.r - 12.0;
        if let Some((u, q)) = it
            && safe
        {
            if (q.x - p.x).hypot(q.z - p.z) < 1.8 {
                if (q.y - p.y).abs() < 1.6 {
                    g.pickup(Near::Item(u));
                }
                self.skip.push(u);
            } else {
                self.old.x += DT;
                if self.old.x > 25.0 {
                    self.old.x = 0.0;
                    self.skip.push(u);
                }
                self.go(g, q, false);
            }
            return;
        }
        self.old.x = 0.0;
        let to = g.notes.iter().filter(|n| !n.got).map(|n| n.p).min_by(|a, b| a.distance(p).total_cmp(&b.distance(p))).unwrap_or(g.land().goal);
        if g.ch.survive > 0.0 || g.ch.fare > 0 && p.distance(to) < 5.0 {
            return;
        }
        self.go(g, to, true);
    }
}
/// 결과: 도달한 장, 죽은 횟수, 끝까지 갔는지
fn play(seed: u32, diff: usize) -> (usize, u32, bool, Game) {
    let mut g = game(seed, diff);
    let mut deaths = 0;
    let mut t = 0.0;
    let mut b = Bot { stuck: 0.0, side: 1.0, old: Vec3::ZERO, skip: vec![], aim: 9.0 };
    while t < 3600.0 && deaths < 15 {
        match g.mode {
            Mode::Play => {
                b.think(&mut g);
                if g.mode != Mode::Play {
                    continue;
                }
                let o = g.me.p;
                g.step(DT);
                t += DT;
                assert!(g.me.p.is_finite() && g.me.p.distance(o) < 6.0, "순간이동 {o} {}", g.me.p);
                assert!(g.s.inv.values().chain(g.s.bag.values()).all(|n| *n >= 0), "{:?}", g.s);
                assert!(g.folk().all(|n| n.p.is_finite() && n.p.length() < 400.0));
                g.out = Out::default();
            }
            Mode::Card => {
                b = Bot { stuck: 0.0, side: 1.0, old: Vec3::ZERO, skip: vec![], aim: 9.0 };
                let Some(Card::Text { btns, .. }) = &g.card else { panic!() };
                let a = btns[0].1.clone();
                g.act(a);
            }
            Mode::Shop => {
                let Some(Card::Shop(n)) = g.card else { panic!() };
                for (_, l) in SHOP {
                    for (id, k, c) in l {
                        if g.fits(id) && g.s.money > c + 60000 {
                            g.act(Act::Buy(id, *k, *c));
                        }
                    }
                }
                g.act(Act::Intro(n));
            }
            Mode::Dead => {
                g.step(DT);
                if g.card.is_some() {
                    deaths += 1;
                    g.act(Act::Restart);
                }
            }
            Mode::End => {
                g.step(DT);
                if g.card.is_some() {
                    return (4, deaths, true, g);
                }
            }
            m => panic!("{m:?}"),
        }
    }
    (g.s.ch, deaths, false, g)
}

#[test]
fn whole_game() {
    let v: Vec<_> = std::thread::scope(|s| {
        let h: Vec<_> = (0..9u32).map(|i| s.spawn(move || (i, play(i + 3, (i % 3) as usize)))).collect();
        h.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut won = 0;
    for (i, (ch, deaths, end, g)) in &v {
        println!("{} #{i}: {} 죽음 {deaths} 적 {} 아군 {} 동행 {} 돈 {}", DIFF[*i as usize % 3].name, if *end { "끝까지".into() } else { format!("{}장", ch + 1) }, g.s.foe, g.s.pal, g.s.spared, g.s.money);
        won += *end as u32;
    }
    assert!(won >= 5, "끝까지 간 판이 너무 적다: {won}/9");
}
#[test]
fn flare_calls_two() {
    let mut g = quiet(5);
    let p = g.me.p;
    let k = g.npc(Kind::Foe, p.x + 9.0, p.z);
    g.npcs[k].as_mut().unwrap().aware = 1.0;
    run(&mut g, 1.0);
    assert!(g.folk().any(|n| n.torch), "신호탄을 들어야 한다");
    g.me.hp = 1e6;
    run(&mut g, 4.8);
    assert_eq!(g.flares.len(), 1);
    assert_eq!(g.folk().filter(|n| n.st == St::Drop || n.st == St::Fight).count(), 3, "낙하한 둘이 있어야 한다");
    assert!(g.folk().any(|n| n.chute.is_some()));
    run(&mut g, 14.0);
    assert!(g.folk().all(|n| n.chute.is_none()), "모두 땅에 닿아야 한다");
    // 던지기 전에 잡으면 불발
    let mut g = quiet(6);
    let p = g.me.p;
    let k = g.npc(Kind::Foe, p.x + 9.0, p.z);
    g.npcs[k].as_mut().unwrap().aware = 1.0;
    run(&mut g, 0.5);
    let u = g.folk().next().unwrap().uid;
    g.hurt_npc(u, 999.0, At::Head, None, None, "주먹", 9.0);
    run(&mut g, 4.0);
    assert!(g.flares.is_empty() && g.folk().count() == 1);
}
#[test]
fn same_pay() {
    let mut g = quiet(7);
    for (i, k) in [Kind::Foe, Kind::Pal].into_iter().enumerate() {
        let p = g.me.p;
        let n = g.npc(k, p.x + 12.0 + i as f32 * 3.0, p.z);
        let u = g.npcs[n].as_ref().unwrap().uid;
        let (m, a) = (g.s.money, g.s.n("7.62"));
        g.hurt_npc(u, 999.0, At::Head, None, fire("akm"), "AKM", 12.0);
        assert_eq!((g.s.money - m, g.s.n("7.62") - a), (REWARD_MONEY, REWARD_AMMO));
        assert!(g.out.kill.as_ref().unwrap().3.contains("미안"));
    }
    assert_eq!((g.s.foe, g.s.pal), (1, 1));
    run(&mut g, 6.0);
    assert_eq!(g.crates.len(), 2, "상자를 남겨야 한다");
}
#[test]
fn parts_and_bag() {
    let mut g = quiet(8);
    let p = g.me.p;
    g.take("m416", 1, None, p);
    for i in ["comp", "vgrip", "extmag", "tstock", "x4"] {
        g.take(i, 1, None, p);
    }
    let o = g.gun().unwrap().clone();
    assert!(o.part.iter().all(|p| p.is_some()) && o.sc[0] == Some("x4"), "{o:?}");
    assert_eq!(o.stats().mag, 40);
    assert!(o.stats().rv < 0.0165 * 0.6);
    // 맞는 총이 없으면 배낭에 남았다가, 총을 주우면 끼워진다
    g.take("cheek", 1, None, p);
    assert_eq!(g.s.b("cheek"), 1);
    g.take("mutant", 1, None, p);
    assert_eq!((g.s.b("cheek"), g.s.guns[1].as_ref().unwrap().part[3]), (0, Some("cheek")));
    g.take("x8", 1, None, p);
    g.take("dot", 1, None, p);
    let m = g.s.guns[1].clone().unwrap();
    assert_eq!(m.sc, [Some("dot"), Some("x8")], "뮤턴트는 조준경 두 자리");
    // 방아쇠에 따라 성능이 바뀐다
    g.swap(1);
    let a = g.w().unwrap();
    g.switch_trigger();
    let b = g.w().unwrap();
    assert!(a.auto && !b.auto && b.dmg > a.dmg && g.optic().id == "x8");
    // 탄창을 빼면 남는 탄은 돌아온다
    g.s.guns[0].as_mut().unwrap().mag = 40;
    let n = g.s.n("5.56");
    g.unequip(0, 2 + 2);
    assert_eq!((g.s.guns[0].as_ref().unwrap().mag, g.s.n("5.56") - n, g.s.b("extmag")), (30, 10, 1));
    // 세 번째 총은 든 총과 바뀐다
    let k = g.items.len();
    g.take("akm", 1, None, p);
    assert_eq!((g.s.guns[1].as_ref().unwrap().id, g.items.len()), ("akm", k + 1));
    assert_eq!(g.items.last().unwrap().gun.as_ref().unwrap().sc, [Some("dot"), Some("x8")], "떨어뜨린 총은 부품을 달고 있다");
    let t = Save::load(&g.s.save()).unwrap();
    assert_eq!(t.guns, g.s.guns);
    assert_eq!((t.money, &t.inv, &t.bag), (g.s.money, &g.s.inv, &g.s.bag));
}
#[test]
fn companions() {
    // 동행이 스스로 적을 잡는다
    let mut wins = 0;
    for i in 0..6 {
        let mut g = quiet(20 + i);
        let p = g.me.p;
        for k in 0..2 {
            let n = g.npc(Kind::Pal, p.x + 2.0 + k as f32 * 2.0, p.z + 2.0);
            let n = g.npcs[n].as_mut().unwrap();
            n.st = St::Follow;
            n.off = [2.0 + k as f32, 2.0];
        }
        let d = fwd(g.me.yaw, 0.0) * 22.0;
        g.npc(Kind::Foe, p.x + d.x, p.z + d.z);
        g.npcs.last_mut().unwrap().as_mut().unwrap().aware = 1.0;
        g.me.hp = 1e6;
        run(&mut g, 25.0);
        wins += g.folk().all(|n| n.kind != Kind::Foe || n.st == St::Dead) as u32;
        assert_eq!(g.s.money, 0, "동행이 잡으면 돈은 없다");
    }
    assert!(wins >= 4, "{wins}/6");
    // 쓰러지면 일으킬 수 있다
    let mut g = quiet(30);
    let p = g.me.p;
    let k = g.npc(Kind::Pal, p.x + 1.2, p.z);
    let u = {
        let n = g.npcs[k].as_mut().unwrap();
        n.st = St::Follow;
        n.uid
    };
    g.hurt_npc(u, 999.0, At::Body, Some((9999, Kind::Foe)), None, "AKM", 5.0);
    assert_eq!(g.find(u).unwrap().st, St::Down);
    assert_eq!(g.find_item(), Near::Rev(u));
    g.pickup(Near::Rev(u));
    run(&mut g, 4.3);
    assert_eq!(g.find(u).unwrap().st, St::Follow);
}
#[test]
fn recoil() {
    let climb = |id: Id, parts: &[Id]| {
        let mut g = quiet(9);
        let p = g.me.p;
        g.take(id, 1, None, p);
        for i in parts {
            g.take(i, 1, None, p);
        }
        run(&mut g, 0.6);
        g.inp.scope = true;
        run(&mut g, 0.4);
        let a = g.me.pitch;
        g.inp.fire = true;
        while g.gun().unwrap().mag > 0 {
            g.step(DT / 2.0);
            g.inp.fire = g.gun().unwrap().mag > 0;
        }
        run(&mut g, 0.1);
        (g.me.pitch - a).to_degrees()
    };
    let (m, k, a) = (climb("m416", &[]), climb("m416", &["comp", "vgrip"]), climb("akm", &[]));
    println!("반동 m416 {m:.1} 부품 {k:.1} akm {a:.1}");
    assert!((18.0..32.0).contains(&m) && k < m * 0.75 && a > m);
}
#[test]
fn nade_and_punch() {
    let mut g = quiet(12);
    let p = g.me.p;
    let f = fwd(g.me.yaw, 0.0);
    g.npc(Kind::Foe, p.x + f.x * 1.3, p.z + f.z * 1.3);
    for _ in 0..3 {
        g.inp.fire = true;
        run(&mut g, 0.1);
        g.inp.fire = false;
        run(&mut g, 0.6);
    }
    assert!(g.folk().all(|n| n.st == St::Dead), "주먹 세 번이면 쓰러진다");
    g.npcs.clear();
    g.s.inv.insert("nade", 1);
    g.take_nade();
    g.me.nade.as_mut().unwrap().hold = true;
    assert!(g.nade_arc().len() > 5);
    let end = *g.nade_arc().last().unwrap();
    g.npc(Kind::Foe, end.x, end.z);
    g.me.nade.as_mut().unwrap().cook = Some(1.8);
    g.drop_nade();
    run(&mut g, 2.2);
    assert!(g.nades.is_empty() && g.s.n("nade") == 0);
    assert!(g.folk().all(|n| n.hp < 100.0), "수류탄 피해");
}
#[test]
fn shop_sells_what_fits() {
    let mut g = quiet(13);
    g.act(Act::Shop(1));
    g.s.money = 45000;
    assert!(!g.fits("comp") && g.fits("m416"));
    g.act(Act::Buy("m416", 1, 45000));
    assert_eq!((g.s.money, g.s.n("5.56")), (0, 30));
    assert!(g.fits("comp") && g.fits("5.56") && !g.fits("7.62"));
    g.act(Act::Buy("comp", 1, 20000));
    assert_eq!(g.s.b("comp"), 0);
}
