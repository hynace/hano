//! 피아식별. 규칙은 game, me, folk, mapgen에 있고 scene, view, hud, menu가 그것을 보여 준다.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
#![allow(deprecated)] // Interaction은 0.20에서도 돌아가고, 대체품은 아직 쓰기 번거롭다
mod body;
#[cfg(test)]
mod bot;
mod data;
mod folk;
mod game;
mod hud;
mod mapgen;
mod me;
mod menu;
mod scene;
mod selftest;
mod view;
mod world;

use bevy::{
    asset::AssetPlugin,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    log::LogPlugin,
    prelude::*,
    window::{CursorGrabMode, CursorOptions, MonitorSelection, PresentMode, PrimaryWindow, WindowMode, WindowResolution},
};
use game::*;

pub const TITLE: &str = "피아식별";

/// 이번 프레임에 게임이 내놓은 것
#[derive(Resource, Default)]
pub struct Ev(pub Out);
/// 그림과 모델을 다 읽었는지
#[derive(Resource, Default)]
pub struct Ready(pub bool);

fn save_path(n: &str) -> std::path::PathBuf {
    selftest::dir().unwrap_or(scene::root_dir()).join(n)
}
fn start(mut c: Commands) {
    let file = |n: &str| std::fs::read_to_string(save_path(n)).unwrap_or_default();
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos() ^ d.as_secs() as u32);
    c.insert_resource(Game::new(if selftest::on() { 77 } else { seed }, Opt::load(&file("options.json")), Save::load(&file("save.json"))));
}

fn input(time: Res<Time>, key: Res<ButtonInput<KeyCode>>, mb: Res<ButtonInput<MouseButton>>, mm: Res<AccumulatedMouseMotion>, wheel: Res<AccumulatedMouseScroll>, mut g: ResMut<Game>, mut hud: ResMut<hud::Hud>, mut win: Query<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>, mut held: Local<f32>) {
    use KeyCode::*;
    let Ok((mut w, mut cur)) = win.single_mut() else { return };
    if key.just_pressed(F11) {
        w.mode = if w.mode == WindowMode::Windowed { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    }
    let g = &mut *g;
    let hit = |k| key.just_pressed(k);
    if g.mode == Mode::Bag && (hit(Tab) || hit(KeyI) || hit(Escape)) {
        g.play();
    } else if g.mode == Mode::Pause && hit(Escape) {
        g.play();
    } else if g.mode == Mode::Play {
        if hit(Escape) || hit(KeyP) || !w.focused {
            g.pause();
        } else if hit(Tab) || hit(KeyI) {
            g.open_bag();
        }
    }
    let lock = w.focused && g.card.is_none() && matches!(g.mode, Mode::Play | Mode::Dead | Mode::End);
    let want = if lock { CursorGrabMode::Locked } else { CursorGrabMode::None };
    if cur.grab_mode != want {
        cur.grab_mode = want;
        cur.visible = !lock;
    }
    if g.mode != Mode::Play {
        return;
    }
    g.look(mm.delta);
    let any = |k: [KeyCode; 2]| key.any_pressed(k) as i32 as f32;
    let alt = key.any_pressed([AltLeft, AltRight]);
    g.inp.mx = any([KeyD, ArrowRight]) - any([KeyA, ArrowLeft]);
    g.inp.my = any([KeyS, ArrowDown]) - any([KeyW, ArrowUp]);
    g.inp.shift = key.any_pressed([ShiftLeft, ShiftRight]);
    g.inp.alt = alt;
    g.inp.lean = key.pressed(KeyE) as i32 as f32 - key.pressed(KeyQ) as i32 as f32;
    // 왼쪽 버튼: 사격, 또는 수류탄을 쥐었다가 놓기
    if mb.just_pressed(MouseButton::Left) {
        if let Some(n) = &mut g.me.nade {
            n.hold = true;
        } else if g.me.away && g.gun().is_some() {
            g.holster();
        } else {
            g.inp.fire = true;
        }
    }
    if !mb.pressed(MouseButton::Left) {
        g.inp.fire = false;
        if let Some(n) = &mut g.me.nade
            && n.hold
        {
            n.cook.get_or_insert(3.6);
            g.drop_nade();
        }
    }
    // 오른쪽 버튼: 짧게 누르면 조준경, 누르고 있으면 어깨 조준. Alt와 함께면 방아쇠 전환
    if mb.just_pressed(MouseButton::Right) {
        *held = -1.0;
        if alt {
            g.switch_trigger();
        } else if let Some(n) = &mut g.me.nade {
            n.low ^= true;
        } else if g.gun().is_some() {
            if g.me.away {
                g.holster();
            }
            if g.inp.scope {
                g.inp.scope = false;
            } else {
                g.inp.aim = true;
                *held = 0.0;
            }
        }
    }
    if mb.pressed(MouseButton::Right) && *held >= 0.0 {
        *held += time.delta_secs().min(0.05);
    }
    if mb.just_released(MouseButton::Right) {
        g.inp.scope |= (0.0..0.22).contains(&*held);
        *held = -1.0;
    }
    if !mb.pressed(MouseButton::Right) {
        g.inp.aim = false;
    }
    if wheel.delta.y != 0.0 {
        g.wheel(-wheel.delta.y.signum());
    }
    if hit(Space) {
        g.inp.jump = true;
    }
    if hit(KeyC) { g.stance(1) }
    if hit(KeyZ) { g.stance(2) }
    if hit(KeyR) { g.reload() }
    if hit(KeyH) { g.best() }
    if hit(KeyB) { g.fire_mode() }
    if hit(KeyG) || hit(Digit5) { g.take_nade() }
    if hit(KeyX) { g.holster() }
    if hit(KeyF) { let n = g.near; g.pickup(n) }
    if hit(Digit1) { g.swap(0) }
    if hit(Digit2) { g.swap(1) }
    for (k, id) in [(Digit7, "medkit"), (Digit8, "kit"), (Digit9, "bandage"), (Digit0, "drink")] {
        if hit(k) { g.use_item(id) }
    }
    if hit(PageUp) { g.set_zero(1.0) }
    if hit(PageDown) { g.set_zero(-1.0) }
    if hit(Equal) { g.me.run ^= true }
    if hit(Backquote) {
        g.me.walk ^= true;
        let t = if g.me.walk { "걷기" } else { "뛰기" };
        g.say(t, 1.0);
    }
    if hit(KeyV) {
        g.opt.fpp ^= true;
        g.out.opt = true;
    }
    if hit(KeyM) { hud.big ^= true }
    if hit(KeyN) { hud.wide ^= true }
}

/// 게임을 한 걸음 움직이고, 나온 것을 다른 시스템이 볼 수 있게 내놓는다
fn step(time: Res<Time>, mut g: ResMut<Game>, mut ev: ResMut<Ev>, mut exit: MessageWriter<AppExit>) {
    g.step(time.delta_secs().min(0.05));
    ev.0 = std::mem::take(&mut g.out);
    match &ev.0.save {
        Some(Some(t)) => drop(std::fs::write(save_path("save.json"), t)),
        Some(None) => drop(std::fs::remove_file(save_path("save.json"))),
        None => {}
    }
    if ev.0.opt {
        let _ = std::fs::write(save_path("options.json"), g.opt.save());
    }
    if ev.0.quit {
        exit.write(AppExit::Success);
    }
}
fn ready(mut r: ResMut<Ready>, tex: Res<scene::Tex>, kit: Res<scene::Kit>, a: Res<AssetServer>) {
    if !r.0 {
        r.0 = tex.ready() && kit.keep.iter().all(|h| a.is_loaded_with_dependencies(h.id()) || a.load_state(h.id()).is_failed());
    }
}
/// 창 크기가 달라도 같은 배치가 되게 한다
fn ui_scale(win: Query<&Window>, mut s: ResMut<UiScale>) {
    if let Ok(w) = win.single() {
        let k = (w.height() / 720.0).clamp(0.5, 4.0);
        if (s.0 - k).abs() > 0.001 {
            s.0 = k;
        }
    }
}

fn main() {
    // 콘솔 창이 없으니, 멈추면 이유를 파일로 남긴다
    std::panic::set_hook(Box::new(|i| {
        let t = format!("{i}\n");
        eprint!("{t}");
        // 뒤따라 나는 오류가 첫 원인을 덮지 않게 한 번만 쓴다
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(|| drop(std::fs::write(scene::root_dir().join("error.txt"), &t)));
    }));
    let size = if selftest::cheap() { WindowResolution::new(960, 540) } else { WindowResolution::new(1280, 720) };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window { title: TITLE.into(), resolution: size, present_mode: PresentMode::AutoVsync, ..default() }),
                ..default()
            })
            .set(AssetPlugin { file_path: scene::root_dir().join("assets").to_string_lossy().into_owned(), ..default() })
            .set(LogPlugin { filter: "warn,wgpu=error,naga=error,symphonia=error".into(), ..default() }),
    )
    .add_plugins((MaterialPlugin::<scene::GroundMat>::default(), MaterialPlugin::<scene::RimMat>::default()))
    .insert_resource(GlobalAmbientLight { brightness: 120.0, ..default() })
    .init_resource::<Ev>()
    .init_resource::<Ready>()
    .init_resource::<scene::Own>()
    .init_resource::<scene::Rims>()
    .init_resource::<view::Actors>()
    .init_resource::<view::Sounds>()
    .init_resource::<hud::Hud>()
    .init_resource::<menu::Scrolls>()
    .add_systems(Startup, (start, scene::setup, view::setup, hud::setup, view::load_sounds).chain())
    .add_systems(Update, (scene::textures, scene::mipmaps, scene::freeze_light, scene::quality, scene::rocks, scene::waves, scene::skins, view::bind_bones, view::shades, ui_scale, ready))
    .add_systems(
        Update,
        (input, menu::wheel, menu::click, step, scene::stage, view::people, view::things, view::camera, view::effects, view::sounds, scene::grass, hud::events, hud::draw, hud::maps, menu::build).chain(),
    );
    selftest::install(&mut app);
    app.run();
}
