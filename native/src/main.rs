//! 피아식별. Windows 첫 판: 1장 맵, 이동, 두 방아쇠 뮤턴트, 서 있는 사람들.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
mod body;
mod hud;
mod player;
mod scene;
mod selftest;
mod world;

use bevy::{
    asset::AssetPlugin,
    audio::Volume,
    light::DirectionalLightShadowMap,
    log::LogPlugin,
    prelude::*,
    window::{PresentMode, WindowResolution},
};
use std::collections::HashMap;

pub const TITLE: &str = "피아식별";

#[derive(Resource, PartialEq, Clone, Copy, Debug)]
pub enum Mode {
    Title,
    Play,
    Pause,
}
pub fn playing(m: Res<Mode>) -> bool {
    *m == Mode::Play
}

/// 소리 이름을 넣으면 그 프레임에 재생한다
#[derive(Resource, Default)]
pub struct Sfx {
    pub q: Vec<(&'static str, f32)>,
    h: HashMap<&'static str, Handle<AudioSource>>,
}
impl Sfx {
    pub fn play(&mut self, n: &'static str, v: f32) {
        self.q.push((n, v));
    }
}
fn load_sounds(mut c: Commands, a: Res<AssetServer>, mut s: ResMut<Sfx>) {
    for n in ["ar", "sr", "hit", "head", "reload", "swap", "step", "stepw", "tick", "money", "thud"] {
        s.h.insert(n, a.load(format!("sounds/{n}.wav")));
    }
    c.spawn((AudioPlayer::new(a.load("sounds/wind.wav")), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.5))));
}
fn sounds(mut c: Commands, mut s: ResMut<Sfx>) {
    for (n, v) in std::mem::take(&mut s.q) {
        c.spawn((AudioPlayer::new(s.h[n].clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(v))));
    }
}

fn main() {
    // 콘솔 창이 없으니, 멈추면 이유를 파일로 남긴다
    std::panic::set_hook(Box::new(|i| {
        let t = format!("{i}\n");
        eprint!("{t}");
        let _ = std::fs::write(scene::root_dir().join("error.txt"), t);
    }));
    let size = if selftest::cheap() { WindowResolution::new(800, 450) } else { WindowResolution::new(1280, 720) };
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
    .add_plugins(MaterialPlugin::<scene::GroundMat>::default())
    .insert_resource(DirectionalLightShadowMap { size: if selftest::cheap() { 1024 } else { 2048 } })
    .insert_resource(GlobalAmbientLight { brightness: 120.0, ..default() })
    .insert_resource(Mode::Title)
    .init_resource::<Sfx>()
    .init_resource::<scene::Tex>()
    .init_resource::<hud::Hud>()
    .add_systems(Startup, (scene::build, player::setup, hud::setup, load_sounds).chain())
    .add_systems(Update, (scene::mipmaps, scene::sky, scene::freeze_light, scene::rocks, scene::waves, scene::grass, player::bind_bones))
    .add_systems(
        Update,
        (hud::menu, player::control.run_if(playing), player::bullets, player::people, player::camera, player::pose, player::effects, hud::draw, sounds).chain(),
    );
    selftest::install(&mut app);
    app.run();
}
