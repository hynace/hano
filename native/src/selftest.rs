//! 자동 점검. PIA_TEST=폴더 로 켜면 정해진 입력을 넣고, 화면과 결과를 그 폴더에 남긴 뒤 끝난다.
use crate::{Ready, body::Body, data::*, game::*, menu::Btn, view::Actors};
use bevy::{input::InputSystems, prelude::*, render::view::screenshot::{Screenshot, save_to_disk}, ui::UiSystems, window::PrimaryWindow};

#[derive(Resource, Default)]
struct Test {
    dir: String,
    step: usize,
    wait: f32,
    log: Vec<String>,
    fails: u32,
    mark: f32,
    n: u32,
    snap: (String, u32),
}
pub fn on() -> bool {
    std::env::var_os("PIA_TEST").is_some()
}
pub fn dir() -> Option<std::path::PathBuf> {
    std::env::var_os("PIA_TEST").map(|d| d.into())
}
/// 소프트웨어 렌더링에서 버틸 만큼 화질을 낮춘다. PIA_FULL=1 이면 실제 화질 그대로 찍는다
pub fn cheap() -> bool {
    on() && std::env::var_os("PIA_FULL").is_none()
}
pub fn install(app: &mut App) {
    if let Ok(dir) = std::env::var("PIA_TEST") {
        app.insert_resource(Test { dir, ..default() }).add_systems(PreUpdate, run.after(InputSystems).before(UiSystems::Focus));
    }
}

/// 보이는 자리에 사람을 하나 세운다
fn stand(g: &mut Game, kind: Kind, d: f32) -> u32 {
    let (p, eye) = (g.me.p, g.me.p + Vec3::Y * 1.6);
    let q = (0..300)
        .find_map(|k| {
            let a = g.me.yaw + (k as f32 / 2.0).ceil() * 0.03 * if k % 2 == 0 { 1.0 } else { -1.0 };
            let q = p + fwd(a, 0.0) * d;
            let mut q = Vec3::new(q.x, g.land().height(q.x, q.z), q.z);
            let o = q;
            g.land().push(&mut q, 0.6, 1.7);
            (q == o && q.y > 2.6 && g.land().sees(eye, q + Vec3::Y * 1.2) && g.land().sees(eye, q + Vec3::Y * 0.5)).then_some(q)
        })
        .unwrap_or(p + fwd(g.me.yaw, 0.0) * d);
    let k = g.npc(kind, q.x, q.z);
    let n = g.npcs[k].as_mut().unwrap();
    n.yaw = yaw_to(q, p);
    n.uid
}
fn face(g: &mut Game, u: u32) -> f32 {
    let Some(n) = g.find(u) else { return 0.0 };
    let d = n.p + Vec3::Y * 1.2 - g.me.cam.translation;
    g.me.yaw = (-d.x).atan2(-d.z);
    g.me.pitch = d.y.atan2(d.x.hypot(d.z));
    d.length()
}
/// 조용한 장면을 만든다
fn alone(g: &mut Game) {
    g.npcs.clear();
    g.bullets.clear();
    g.flares.clear();
    g.me.hp = 100.0;
}
fn armed(g: &mut Game) {
    let mut a = Gun::new("mutant");
    a.sc = [Some("dot"), Some("x4")];
    a.part[0] = Some("comp");
    let mut b = Gun::new("m416");
    b.sc = [Some("holo"), None];
    b.part = [Some("supp"), Some("vgrip"), Some("extmag"), Some("tstock")];
    g.s.guns = [Some(a), Some(b)];
    for (i, n) in [("7.62", 90), ("5.56", 120), ("kit", 1), ("bandage", 4), ("drink", 2), ("nade", 2)] {
        g.s.inv.insert(i, n);
    }
    g.s.bag.insert("x8", 1);
    g.s.arm = [2, 1];
    g.me.cur = 0;
}

fn run(ready: Res<Ready>, act: Res<Actors>, bodies: Query<&Body>, (time, real): (Res<Time>, Res<Time<Real>>), mut t: ResMut<Test>, mut g: ResMut<Game>, mut key: ResMut<ButtonInput<KeyCode>>, mut mb: ResMut<ButtonInput<MouseButton>>, btns: Query<(&Btn, &UiGlobalTransform)>, mut win: Query<&mut Window, With<PrimaryWindow>>, mut cam: Query<&mut Camera>, mut c: Commands, mut exit: MessageWriter<AppExit>) {
    use KeyCode::*;
    use MouseButton::{Left, Right};
    let Ok(mut w) = win.single_mut() else { return };
    w.focused = true; // 가상 화면에는 창 관리자가 없다
    t.n += 1;
    if t.step == 0 && (!ready.0 || !act.bodies_ready(&bodies)) {
        return; // 모델을 다 읽을 때까지 기다린다
    }
    // GPU 없이도 빨리 돌도록, 사진을 찍는 동안에만 화면을 그린다
    if let Ok(mut k) = cam.single_mut() {
        k.is_active = t.snap.1 > 0 || t.step == 0;
    }
    if t.snap.1 > 0 {
        t.snap.1 -= 1;
        if t.snap.1 == 1 {
            c.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{}.png", t.dir, t.snap.0)));
        }
        if t.snap.1 > 0 {
            return;
        }
    }
    // 느린 소프트웨어 렌더링에서도 게임 시간이 같게 흐르도록, 게임이 쓰는 dt 상한에 맞춰 잰다
    t.wait -= time.delta_secs().min(0.05);
    if t.wait > 0.0 {
        return;
    }
    t.step += 1;
    let s = t.step;
    eprintln!("step {s} frame {} real {:.1}s", t.n, real.elapsed_secs());
    let g = &mut *g;
    let mut snap: Option<&str> = None;
    let mut wait = 0.1;
    let mut say: Option<(String, bool)> = None;
    // 화면의 버튼에 마우스를 올린다
    let mut aim_at = |a: Act| -> bool {
        let p = btns.iter().find(|b| b.0.0 == a).map(|b| b.1.translation);
        w.set_physical_cursor_position(p.map(|p| p.as_dvec2()));
        p.is_some()
    };
    match s {
        1 => wait = 1.0,
        2 => snap = Some("01_title"),
        3 => { say = Some(("start button on screen".into(), aim_at(Act::New))); mb.press(Left) }
        4 => { mb.release(Left); say = Some((format!("click start -> {:?} ch{} items {}", g.mode, g.s.ch + 1, g.items.len()), g.mode == Mode::Card && g.items.len() > 20)); wait = 0.3 }
        5 => snap = Some("02_card"),
        6 => { aim_at(Act::Play); mb.press(Left) }
        7 => { mb.release(Left); wait = 0.7 }
        8 => { say = Some((format!("mode {:?} mag {:?}", g.mode, g.gun()), g.mode == Mode::Play && g.gun().is_none())); g.npcs.clear(); snap = Some("03_field"); t.mark = g.me.p.x.hypot(g.me.p.z); }
        9 => { key.press(KeyW); key.press(ShiftLeft); t.mark = g.me.p.z; wait = 1.5 }
        10 => { let d = (g.me.p.z - t.mark).abs(); say = Some((format!("sprint 1.5s = {d:.1}m"), d > 3.0)); key.release(KeyW); key.release(ShiftLeft); wait = 0.3 }
        11 => {
            // 집 안의 총 앞에 선다
            let it = g.items.iter().find(|i| fire(i.id).is_some()).map(|i| (i.uid, i.p)).unwrap();
            let l = g.land();
            let spot = (0..32).map(|k| it.1 + fwd(k as f32 * 0.196, 0.0) * 1.7).find(|q| { let mut p = *q; l.push(&mut p, 0.4, 1.7); p.distance(*q) < 0.01 && l.sees(*q + Vec3::Y, it.1 + Vec3::Y * 0.3) }).unwrap_or(it.1);
            g.me.p = spot;
            g.me.yaw = yaw_to(spot, it.1);
            g.me.pitch = -0.5;
            wait = 0.7;
        }
        12 => { say = Some((format!("near {:?}", g.near), g.near != Near::None)); snap = Some("04_loot") }
        13 => key.press(KeyF),
        14 => { key.release(KeyF); wait = 0.5 }
        15 => { let n = g.items.len(); say = Some((format!("picked: gun {:?}, items {n}", g.gun().map(|g| g.id)), g.gun().is_some())); armed(g); g.s.guns[1].as_mut().unwrap().sc[0] = None; wait = 0.2 }
        16 => key.press(Tab),
        17 => { key.release(Tab); wait = 0.3 }
        18 => { say = Some((format!("bag {:?}", g.mode), g.mode == Mode::Bag)); aim_at(Act::Equip("x8")); mb.press(Left); }
        19 => { mb.release(Left); say = Some((format!("equip x8 {:?}", g.s.guns[1].as_ref().map(|o| o.sc)), g.s.b("x8") == 0 && g.s.guns[1].as_ref().unwrap().sc[0] == Some("x8"))); wait = 0.2; }
        20 => snap = Some("05_bag"),
        21 => key.press(Tab),
        22 => { key.release(Tab); say = Some((format!("closed {:?}", g.mode), g.mode == Mode::Play)); armed(g); alone(g); let s = g.land().start; g.me.p = s; g.me.pitch = 0.0; g.me.yaw = yaw_to(s, g.land().goal); wait = 0.4 }
        23 => { let u = stand(g, Kind::Foe, 24.0); g.find_mut(u).unwrap().aware = 1.0; t.mark = u as f32; face(g, u); wait = 0.6 }
        24 => { face(g, t.mark as u32); wait = 0.1 }
        25 => { say = Some(("enemy raises a flare".into(), g.folk().any(|n| n.torch))); snap = Some("06_flare_hand") }
        26 => { g.me.hp = 1e5; wait = 5.6 }
        27 => { g.me.hp = 1e5; let n = g.folk().filter(|n| n.chute.is_some()).count(); say = Some((format!("dropped {n}, plane {}", g.plane.is_some()), n == 2)); let u = g.folk().find(|n| n.chute.is_some()).map(|n| n.uid); if let Some(u) = u { face(g, u); g.me.pitch += 0.05; } wait = 0.1 }
        28 => snap = Some("07_drop"),
        29 => { alone(g); let u = stand(g, Kind::Foe, 18.0); t.mark = u as f32; g.find_mut(u).unwrap().cd = 9.0; face(g, u); wait = 0.3 }
        30 => { face(g, t.mark as u32); mb.press(Left); wait = 0.25 }
        31 => { face(g, t.mark as u32); snap = Some("08_fire") }
        32 => { mb.release(Left); let u = t.mark as u32; let dead = g.find(u).is_none_or(|n| n.hp < 100.0); say = Some((format!("hip fire mag {}", g.gun().unwrap().mag), dead)); face(g, u); mb.press(Right) }
        33 => { mb.release(Right); wait = 0.6 }
        34 => { let u = t.mark as u32; g.find_mut(u).map(|n| n.hp = 100.0); face(g, u); wait = 0.1 }
        35 => { say = Some((format!("scope sk {:.2}", g.me.sk), g.me.sk > 0.95)); snap = Some("09_dot") }
        36 => { t.wait = 0.0; key.press(AltLeft); mb.press(Right) }
        37 => { mb.release(Right); key.release(AltLeft); alone(g); let u = stand(g, Kind::Foe, 75.0); t.mark = u as f32; wait = 0.6 }
        38 => { face(g, t.mark as u32); key.press(ShiftLeft); wait = 0.15 }
        39 => { let u = t.mark as u32; face(g, u); say = Some((format!("rear trigger {} {}", g.trig(), g.optic().id), g.trig() == 1 && g.optic().id == "x4")); snap = Some("10_x4") }
        40 => { let u = t.mark as u32; g.find_mut(u).map(|n| { n.arm = [0, 0]; n.hp = 40.0; n.cd = 9.0; }); face(g, u); g.me.sway = Vec2::ZERO; wait = 0.05 }
        41 => { face(g, t.mark as u32); mb.press(Left); wait = 0.1 }
        42 => { mb.release(Left); wait = 0.5 }
        43 => { let u = t.mark as u32; if g.find(u).is_some_and(|n| n.st != St::Dead) { face(g, u); mb.press(Left); } wait = 1.4 }
        44 => { mb.release(Left); key.release(ShiftLeft); say = Some((format!("SR kills {} money {}", g.kills, g.s.money), g.kills >= 1 && g.s.money >= REWARD_MONEY)); g.inp.scope = false; g.out.kill = Some((NAMES[0].into(), "처치 75m".into(), format!("+{} · 7.62 탄약 +10", won(REWARD_MONEY)), "나: \"미안하다.\"".into())); wait = 0.4 }
        45 => { snap = Some("11_sorry") }
        46 => { alone(g); for d in [5.0, 7.0] { let u = stand(g, Kind::Pal, d); let n = g.find_mut(u).unwrap(); n.st = St::Follow; n.off = [2.0, 2.0]; n.say = ("같이 가자. 나도 길을 잃었어.".into(), 6.0); t.mark = u as f32; } let f = stand(g, Kind::Foe, 40.0); let tm = g.tm; g.find_mut(f).unwrap().mark = tm + 60.0; face(g, t.mark as u32); key.press(KeyC); wait = 0.7 }
        47 => { key.release(KeyC); say = Some((format!("crouch {}", g.me.st), g.me.st == 1)); snap = Some("12_friends") }
        48 => { alone(g); g.swap(1); key.press(KeyV); wait = 0.7 }
        49 => { key.release(KeyV); snap = Some("13_fpp_m416") }
        50 => { key.press(KeyV); }
        51 => { key.release(KeyV); g.take_nade(); g.me.pitch = 0.1; mb.press(Left); wait = 0.5 }
        52 => { say = Some((format!("nade arc {}", g.nade_arc().len()), g.nade_arc().len() > 4)); snap = Some("14_nade") }
        53 => { mb.release(Left); wait = 0.3 }
        54 => { say = Some((format!("nades in air {}", g.nades.len()), g.nades.len() == 1)); key.press(KeyM); wait = 0.2 }
        55 => { key.release(KeyM); snap = Some("15_map") }
        56 => { key.press(KeyM); }
        57 => { key.release(KeyM); key.press(Escape); wait = 0.2 }
        58 => { key.release(Escape); say = Some((format!("esc {:?}", g.mode), g.mode == Mode::Pause)); snap = Some("16_pause") }
        59 => { g.play(); g.s.money = 130_000; g.act(Act::Shop(1)); wait = 0.2 }
        60 => snap = Some("17_shop"),
        61 => { g.act(Act::Intro(1)); g.play(); g.npcs.clear(); wait = 0.8 }
        62 => { say = Some((format!("ch2 notes {}", g.notes.len()), g.notes.len() == 3)); snap = Some("18_ch2") }
        63 => { let q = g.land().goal; g.me.p = q + Vec3::new(1.5, 0.0, 6.0); g.me.p.y = g.land().height(g.me.p.x, g.me.p.z); g.me.yaw = yaw_to(g.me.p, q); g.me.pitch = 0.0; wait = 0.4 }
        64 => snap = Some("19_door"),
        65 => { g.act(Act::Intro(2)); g.play(); g.npcs.clear(); wait = 0.2 }
        66 => { let q = g.land().goal; g.me.p = q + Vec3::new(-0.6, 0.6, 9.0); g.me.p.y = g.me.p.y.max(g.land().height(g.me.p.x, g.me.p.z)); g.me.yaw = -0.25; g.me.pitch = 0.0; wait = 0.8 }
        67 => snap = Some("20_boat"),
        68 => { g.act(Act::Intro(3)); g.play(); g.npcs.clear(); wait = 0.8 }
        69 => snap = Some("21_ch4"),
        70 => { g.me.hp = 1e5; g.tm = 200.0; wait = 0.8 }
        71 => { say = Some(("last person".into(), g.last && g.folk().any(|n| n.st == St::Last))); g.finish(false); wait = 2.4 }
        72 => { say = Some((format!("ending {:?}", g.mode), g.mode == Mode::End && g.card.is_some())); snap = Some("22_end") }
        73 => { g.act(Act::Restart); wait = 0.3 }
        74 => { g.play(); g.npcs.clear(); wait = 0.3 }
        75 => { g.me.hp = 0.5; let u = stand(g, Kind::Foe, 12.0); g.hurt_me(90.0, Some(u), crate::folk::At::Body); wait = 0.5 }
        76 => { say = Some((format!("dead {:?}", g.mode), g.mode == Mode::Dead)); snap = Some("23_dead") }
        77 => wait = 0.4,
        _ => {
            let (f, n) = (t.fails, t.n);
            t.log.push(format!("frames {n}, fails {f}"));
            let _ = std::fs::write(format!("{}/log.txt", t.dir), t.log.join("\n") + "\n");
            exit.write(if f == 0 { AppExit::Success } else { AppExit::from_code(3) });
            wait = 99.0;
        }
    }
    if let Some((m, ok)) = say {
        t.fails += !ok as u32;
        t.log.push(format!("{} {m}", if ok { "ok  " } else { "FAIL" }));
    }
    t.wait = wait;
    if let Some(n) = snap {
        t.snap = (n.into(), if s == 2 { 12 } else { 5 });
    }
}
