//! 자동 점검. PIA_TEST=폴더 로 켜면 정해진 입력을 넣고, 화면과 결과를 그 폴더에 남긴 뒤 끝난다.
use crate::{Mode, body::Body, player::{Me, Person}};
use bevy::{input::InputSystems, prelude::*, render::view::screenshot::{Screenshot, save_to_disk}, window::PrimaryWindow};

#[derive(Resource)]
struct Test {
    dir: String,
    step: usize,
    wait: f32,
    log: Vec<String>,
    fails: u32,
    mark: Vec3,
    n: u32,
    snap: (String, u32),
}
pub fn on() -> bool {
    std::env::var_os("PIA_TEST").is_some()
}
/// 소프트웨어 렌더링에서 버틸 만큼 화질을 낮춘다. PIA_FULL=1 이면 실제 화질 그대로 찍는다
pub fn cheap() -> bool {
    on() && std::env::var_os("PIA_FULL").is_none()
}
pub fn install(app: &mut App) {
    if let Ok(dir) = std::env::var("PIA_TEST") {
        app.insert_resource(Test { dir, step: 0, wait: 0.0, log: vec![], fails: 0, mark: Vec3::ZERO, n: 0, snap: (String::new(), 0) }).add_systems(PreUpdate, run.after(InputSystems));
    }
}

fn run(tex: Res<crate::scene::Tex>, srv: Res<AssetServer>, time: Res<Time>, mut t: ResMut<Test>, mut me: ResMut<Me>, mode: Res<Mode>, mut key: ResMut<ButtonInput<KeyCode>>, mut mb: ResMut<ButtonInput<MouseButton>>, mut people: Query<(&mut Person, &Body)>, mut win: Query<&mut Window, With<PrimaryWindow>>, mut cam: Query<&mut Camera>, mut c: Commands, mut exit: MessageWriter<AppExit>) {
    use KeyCode::*;
    use MouseButton::{Left, Right};
    if let Ok(mut w) = win.single_mut() {
        w.focused = true; // 가상 화면에는 창 관리자가 없다
    }
    t.n += 1;
    if t.step == 0 && (!tex.ready(&srv) || people.iter().any(|(_, b)| b.bones.is_empty())) {
        return; // 모델을 다 읽을 때까지 기다린다
    }
    // GPU 없이도 빨리 돌도록, 사진을 찍는 동안에만 화면을 그린다
    if let Ok(mut k) = cam.single_mut() {
        k.is_active = t.snap.1 > 0;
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
    eprintln!("step {s} frame {} real {:.1}s", t.n, time.elapsed_secs());
    let mut snap = None;
    let mut shot = |n: &'static str, _: &mut Commands| snap = Some(n);
    let mut wait = 0.1;
    let mut say: Option<(String, bool)> = None;
    // 가장 가까운 조건의 사람을 바라본다
    let mut face = |me: &mut Me, k: usize| -> f32 {
        let mut v: Vec<_> = people.iter_mut().filter(|n| n.0.hp > 0.0).collect();
        v.sort_by(|a, b| a.0.p.distance(me.p).total_cmp(&b.0.p.distance(me.p)));
        let i = k.min(v.len() - 1);
        let n = &mut v[i].0;
        let d = n.p + Vec3::Y * 1.2 - me.cam.translation;
        me.yaw = (-d.x).atan2(-d.z);
        me.pitch = d.y.atan2(d.x.hypot(d.z));
        d.length()
    };
    match s {
        1 => wait = 3.0,
        2 => shot("01_title", &mut c),
        3 => mb.press(Left),
        4 => { mb.release(Left); wait = 0.6 }
        5 => { say = Some((format!("start mode {:?}", *mode), *mode == Mode::Play)); shot("02_tpp", &mut c); wait = 0.3 }
        6 => { t.mark = me.p; key.press(KeyW); key.press(ShiftLeft); wait = 1.5 }
        7 => { let d = me.p.distance(t.mark); say = Some((format!("sprint 1.5s = {d:.2}m"), (7.0..11.0).contains(&d))); shot("03_run", &mut c) }
        8 => { key.release(ShiftLeft); key.release(KeyW); wait = 0.5 }
        9 => { key.press(Space); wait = 0.25 }
        10 => { key.release(Space); let up = me.p.y; t.mark.y = up; say = Some((format!("jump vy {:.1}", me.v.y), me.v.y.abs() > 0.1)); wait = 1.0 }
        11 => { let d = face(&mut me, 0); say = Some((format!("person at {d:.0}m"), d > 5.0)); wait = 0.25 }
        12 => { face(&mut me, 0); shot("04_person", &mut c); wait = 0.2 }
        13 => { t.mark.x = me.mag as f32; mb.press(Left); wait = 0.35 }
        14 => { shot("05_fire", &mut c); wait = 0.4 }
        15 => { mb.release(Left); let n = t.mark.x - me.mag as f32; say = Some((format!("auto fired {n}, kills {}, money {}", me.kills, me.money), n >= 4.0)); wait = 0.6 }
        16 => { shot("06_after", &mut c); key.press(KeyB) }
        17 => { key.release(KeyB); t.mark.x = me.mag as f32; mb.press(Left); wait = 0.5 }
        18 => { mb.release(Left); let n = t.mark.x - me.mag as f32; say = Some((format!("semi fired {n}"), me.semi && n == 1.0)); key.press(KeyR); wait = 0.3 }
        19 => { key.release(KeyR); shot("07_reload", &mut c); wait = 2.4 }
        20 => { say = Some((format!("reload mag {} spare {}", me.mag, me.ammo), me.mag == 30)); face(&mut me, 1); mb.press(Right) }
        21 => { mb.release(Right); wait = 0.7 }
        22 => { face(&mut me, 1); wait = 0.15 }
        23 => { say = Some((format!("front scope sk {:.2}", me.sk), me.trig == 0 && me.sk > 0.95)); shot("08_dot", &mut c); wait = 0.2 }
        24 => { key.press(AltLeft); mb.press(Right) }
        25 => { mb.release(Right); key.release(AltLeft); wait = 0.7 }
        26 => { let d = face(&mut me, 2); wait = 0.15; say = Some((format!("rear trigger {} at {d:.0}m", me.trig), me.trig == 1 && me.scoped)) }
        27 => { shot("09_scope4", &mut c); wait = 0.2 }
        28 => { me.kills = 0; key.press(ShiftLeft); wait = 0.3 }
        29 => { face(&mut me, 2); wait = 0.06 }
        30 => { face(&mut me, 2); mb.press(Left); wait = 0.15 }
        31 => { mb.release(Left); wait = 1.6 }
        32 => { face(&mut me, 2); wait = 0.06 }
        33 => { face(&mut me, 2); if me.kills == 0 { mb.press(Left) } wait = 0.15 }
        34 => { mb.release(Left); key.release(ShiftLeft); wait = 0.7; }
        35 => { say = Some((format!("SR kills {} money {}", me.kills, me.money), me.kills >= 1)); shot("10_sr_kill", &mut c); wait = 0.2 }
        36 => { mb.press(Right) }
        37 => { mb.release(Right); key.press(KeyV); wait = 0.6 }
        38 => { key.release(KeyV); shot("11_fpp", &mut c); wait = 0.2 }
        39 => { key.press(KeyV); }
        40 => { key.release(KeyV); key.press(KeyC); wait = 0.8 }
        41 => { key.release(KeyC); shot("12_crouch", &mut c); say = Some((format!("crouch {}", me.stance), me.stance == 1)); key.press(KeyZ); wait = 1.0 }
        42 => { key.release(KeyZ); shot("13_prone", &mut c); say = Some((format!("prone {}", me.stance), me.stance == 2)); key.press(KeyZ) }
        43 => { key.release(KeyZ); let h = me.p; t.mark = h; me.p = Vec3::new(-6.0, 0.0, 0.0) + h; key.press(KeyQ); wait = 0.6 }
        44 => { shot("14_lean", &mut c); key.release(KeyQ); wait = 0.5 }
        45 => { me.p.x = t.mark.x; me.p.z = t.mark.z; me.p.y = t.mark.y; key.press(KeyX); wait = 0.6 }
        46 => { key.release(KeyX); say = Some((format!("holster {}", me.holster), me.holster)); key.press(Escape) }
        47 => { key.release(Escape); wait = 0.3 }
        48 => { say = Some((format!("esc mode {:?}", *mode), *mode == Mode::Pause)); shot("15_pause", &mut c); wait = 0.5 }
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
        t.snap = (n.into(), if s == 2 { 8 } else { 3 });
    }
}
