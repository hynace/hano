//! 화면 표시와 시작/일시정지 화면
use crate::{Mode, TITLE, player::{FIRE, Me}, scene::Tex, world::Land};
use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, MonitorSelection, PrimaryWindow, WindowMode},
};

#[derive(Resource, Default)]
pub struct Hud {
    msg: (String, f32),
    kill: (String, String, String, f32),
    pub hit: (f32, bool),
}
impl Hud {
    pub fn say(&mut self, t: impl Into<String>, s: f32) {
        self.msg = (t.into(), s);
    }
    pub fn kill(&mut self, a: String, b: String, c: String) {
        self.kill = (a, b, c, 3.2);
    }
}

#[derive(Component, PartialEq, Clone, Copy)]
pub enum Tx {
    Ammo,
    Spare,
    Gun,
    Msg,
    Kill,
    Gain,
    Sorry,
    Money,
    Start,
    Head,
}
#[derive(Component, PartialEq, Clone, Copy)]
pub enum Bx {
    Play,
    Menu,
    Scope,
    Dot,
    Cross(u8),
    Hit(u8),
    Map,
    MapImg,
    Arrow,
}
const MAP: f32 = 200.0;
const SPAN: f32 = 190.0;

const KEYS: [(&str, &str); 15] = [
    ("WASD", "이동"),
    ("Shift / Ctrl", "달리기 / 걷기"),
    ("Space", "점프, 넘어가기"),
    ("C / Z", "앉기 / 엎드리기"),
    ("Q / E", "몸 기울이기"),
    ("우클릭", "조준경 (길게: 어깨 조준)"),
    ("Alt+우클릭", "앞뒤 방아쇠 전환"),
    ("Alt", "주변 둘러보기"),
    ("B", "단발 / 연사"),
    ("R", "장전"),
    ("Shift (조준 중)", "숨 참기"),
    ("PgUp / PgDn, 휠", "4배율 영점"),
    ("V / X", "1인칭 / 총 넣기"),
    ("- / +", "마우스 감도 (이 화면에서)"),
    ("F11 / F10", "전체 화면 / 끝내기"),
];

pub fn setup(mut c: Commands, a: Res<AssetServer>, mut tex: ResMut<Tex>) {
    let font: Handle<Font> = a.load("fonts/GothicA1-Bold.ttf");
    let tx = |s: &str, size: f32, col: Color| (Text::new(s), TextFont { font: font.clone().into(), font_size: FontSize::Px(size), ..default() }, TextColor(col), TextShadow { offset: Vec2::splat(1.5), color: Color::srgba(0.0, 0.0, 0.0, 0.75) });
    let abs = Node { position_type: PositionType::Absolute, ..default() };
    let full = Node { width: percent(100), height: percent(100), ..abs.clone() };
    let mid = |top: f32| Node { width: percent(100), top: percent(top), justify_content: JustifyContent::Center, ..abs.clone() };
    let white = Color::WHITE;
    c.spawn((Bx::Play, full.clone(), Visibility::Hidden)).with_children(|p| {
        p.spawn((Bx::Scope, Node { justify_content: JustifyContent::Center, ..full.clone() }, Visibility::Hidden)).with_children(|p| {
            let side = Node { flex_grow: 1.0, height: percent(100), ..default() };
            let black = BackgroundColor(Color::srgb_u8(5, 6, 6));
            p.spawn((side.clone(), black));
            p.spawn((Node { height: percent(100), aspect_ratio: Some(1.0), flex_shrink: 0.0, ..default() }, ImageNode::new(tex.get(&a, "scope4"))));
            p.spawn((side, black));
        });
        // 조준점: 가운데를 기준으로 놓는다
        let at = |w: f32, h: f32, x: f32, y: f32| Node { width: px(w), height: px(h), left: percent(50), top: percent(50), margin: UiRect { left: px(x - w / 2.0), top: px(y - h / 2.0), ..default() }, ..abs.clone() };
        for i in 0..4u8 {
            let (w, h) = if i < 2 { (9.0, 2.0) } else { (2.0, 9.0) };
            p.spawn((Bx::Cross(i), at(w, h, 0.0, 0.0), BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.9)), BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.5), px(0), px(0), px(1), px(1))));
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (dx, dy) = if i < 2 { (11.0 * s, 11.0 * s) } else { (11.0 * s, -11.0 * s) };
            p.spawn((Bx::Hit(i), at(12.0, 2.5, dx, dy), UiTransform::from_rotation(Rot2::degrees(if i < 2 { 45.0 } else { -45.0 })), BackgroundColor(white), Visibility::Hidden));
        }
        p.spawn((Bx::Dot, Node { border_radius: BorderRadius::MAX, ..at(5.0, 5.0, 0.0, 0.0) }, BackgroundColor(Color::srgb(1.0, 0.13, 0.08)), BoxShadow::new(Color::srgba(1.0, 0.1, 0.05, 0.8), px(0), px(0), px(1), px(4)), Visibility::Hidden));
        p.spawn(mid(1.5)).with_children(|p| {
            p.spawn((Tx::Head, tx("", 18.0, white)));
        });
        p.spawn(mid(24.0)).with_children(|p| {
            p.spawn((Tx::Msg, tx("", 24.0, white)));
        });
        p.spawn(mid(66.0)).with_children(|p| {
            p.spawn((Tx::Kill, tx("", 21.0, Color::srgb(1.0, 0.36, 0.28))));
        });
        p.spawn(mid(70.5)).with_children(|p| {
            p.spawn((Tx::Gain, tx("", 18.0, Color::srgb(0.96, 0.84, 0.46))));
        });
        p.spawn(mid(76.0)).with_children(|p| {
            p.spawn((Tx::Sorry, tx("", 26.0, white)));
        });
        p.spawn(Node { bottom: px(26), width: percent(100), justify_content: JustifyContent::Center, align_items: AlignItems::End, column_gap: px(14), ..abs.clone() }).with_children(|p| {
            p.spawn((Tx::Gun, tx("", 18.0, Color::srgb(0.82, 0.84, 0.82))));
            p.spawn((Tx::Ammo, tx("", 40.0, white)));
            p.spawn((Tx::Spare, tx("", 22.0, Color::srgb(0.75, 0.77, 0.75))));
        });
        p.spawn(Node { left: px(24), bottom: px(28), ..abs.clone() }).with_children(|p| {
            p.spawn((Tx::Money, tx("", 22.0, Color::srgb(0.96, 0.84, 0.46))));
        });
        p.spawn((Bx::Map, Node { right: px(20), bottom: px(20), width: px(MAP), height: px(MAP), overflow: Overflow::clip(), border: UiRect::all(px(1)), ..abs.clone() }, BackgroundColor(Color::srgb_u8(0x34, 0x58, 0x68)), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.5)))).with_children(|p| {
            p.spawn((Bx::MapImg, Node { width: px(MAP * 600.0 / SPAN), height: px(MAP * 600.0 / SPAN), ..abs.clone() }, ImageNode::new(tex.get(&a, "map1"))));
            p.spawn((Bx::Arrow, Node { left: px(MAP / 2.0 - 4.0), top: px(MAP / 2.0 - 8.0), width: px(8), height: px(16), border_radius: BorderRadius::new(px(8), px(8), px(1), px(1)), ..abs.clone() }, BackgroundColor(Color::srgb(1.0, 0.85, 0.2)), Outline::new(px(1), px(0), Color::BLACK)));
        });
    });
    c.spawn((Bx::Menu, Node { padding: UiRect::axes(vw(6), vh(9)), justify_content: JustifyContent::SpaceBetween, ..full }, BackgroundColor(Color::srgba(0.02, 0.03, 0.03, 0.42)))).with_children(|p| {
        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(10), ..default() }).with_children(|p| {
            p.spawn(tx(TITLE, 76.0, white));
            p.spawn((Tx::Start, tx("불러오는 중…", 24.0, Color::srgb(0.96, 0.84, 0.46))));
        });
        p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(5), justify_content: JustifyContent::End, ..default() }).with_children(|p| {
            for (k, v) in KEYS {
                p.spawn(Node::default()).with_children(|p| {
                    p.spawn(Node { width: px(150), ..default() }).with_child(tx(k, 16.0, white));
                    p.spawn(tx(v, 16.0, Color::srgb(0.8, 0.82, 0.8)));
                });
            }
        });
    });
}

pub fn menu(tex: Res<Tex>, srv: Res<AssetServer>, key: Res<ButtonInput<KeyCode>>, mb: Res<ButtonInput<MouseButton>>, mut mode: ResMut<Mode>, mut hud: ResMut<Hud>, mut me: ResMut<Me>, mut win: Query<(&mut Window, &mut CursorOptions), With<PrimaryWindow>>, mut exit: MessageWriter<AppExit>, mut wait: Local<bool>) {
    let Ok((mut w, mut cur)) = win.single_mut() else { return };
    if key.just_pressed(KeyCode::F11) {
        w.mode = if w.mode == WindowMode::Windowed { WindowMode::BorderlessFullscreen(MonitorSelection::Current) } else { WindowMode::Windowed };
    }
    if key.just_pressed(KeyCode::F10) {
        exit.write(AppExit::Success);
    }
    if *mode == Mode::Play {
        if key.just_pressed(KeyCode::Escape) || !w.focused {
            *mode = Mode::Pause;
            cur.grab_mode = CursorGrabMode::None;
            cur.visible = true;
        }
        return;
    }
    let d = key.just_pressed(KeyCode::Equal) as i32 - key.just_pressed(KeyCode::Minus) as i32;
    if d != 0 {
        me.sens = (me.sens + d as f32 * 0.1).clamp(0.2, 3.0);
    }
    // 시작 클릭이 첫 발로 나가지 않게, 버튼을 뗄 때 시작한다
    if mb.just_pressed(MouseButton::Left) && tex.ready(&srv) {
        *wait = true;
    }
    if *wait && mb.just_released(MouseButton::Left) {
        *wait = false;
        if *mode == Mode::Title {
            hud.say("사람들이 서 있다. 누구인지는 모른다.", 5.0);
        }
        *mode = Mode::Play;
        cur.grab_mode = CursorGrabMode::Locked;
        cur.visible = false;
    }
}

pub fn draw(tex: Res<Tex>, srv: Res<AssetServer>, time: Res<Time>, mode: Res<Mode>, me: Res<Me>, land: Res<Land>, mut hud: ResMut<Hud>, mut txt: Query<(&Tx, &mut Text)>, mut bx: Query<(&Bx, &mut Visibility, &mut Node, &mut BackgroundColor, Option<&mut UiTransform>)>) {
    let dt = time.delta_secs();
    hud.msg.1 -= dt;
    hud.kill.3 -= dt;
    hud.hit.0 -= dt;
    let deg = (-me.yaw).to_degrees().rem_euclid(360.0);
    let k = hud.kill.3 > 0.0;
    for (t, mut s) in &mut txt {
        let v = match t {
            Tx::Ammo if me.rel > 0.0 => format!("{:.1}", me.rel),
            Tx::Ammo => me.mag.to_string(),
            Tx::Spare => format!("/ {}", me.ammo),
            Tx::Gun if me.hud_scope() => format!("{} · 4배율 · 영점 {:.0}m", FIRE[me.trig].name, me.zero),
            Tx::Gun => format!("{} · {}", FIRE[me.trig].name, if me.trig == 1 || me.semi { "단발" } else { "연사" }),
            Tx::Msg if hud.msg.1 > 0.0 => hud.msg.0.clone(),
            Tx::Kill if k => hud.kill.0.clone(),
            Tx::Gain if k => hud.kill.1.clone(),
            Tx::Sorry if k => hud.kill.2.clone(),
            Tx::Money => format!("{}원", me.money),
            Tx::Head => format!("{}  {deg:.0}", ["북", "북동", "동", "남동", "남", "남서", "서", "북서"][((deg + 22.5) / 45.0) as usize % 8]),
            Tx::Start => if tex.ready(&srv) { "클릭하면 시작합니다" } else { "불러오는 중…" }.into(),
            _ => String::new(),
        };
        if s.0 != v {
            s.0 = v;
        }
    }
    let on = |b: bool| if b { Visibility::Inherited } else { Visibility::Hidden };
    let gap = 7.0 + me.spread * 620.0 + if me.trig == 1 { 8.0 } else { 0.0 };
    for (b, mut v, mut n, mut col, tf) in &mut bx {
        match *b {
            Bx::Play => *v = on(*mode == Mode::Play),
            Bx::Menu => *v = on(*mode != Mode::Play),
            Bx::Scope => *v = on(me.hud_scope()),
            Bx::Dot => *v = on(me.trig == 0 && me.sk > 0.85),
            Bx::Cross(i) => {
                *v = on(me.sk < 0.3 && !me.sprint && !me.holster);
                match i {
                    0 => n.margin.left = px(gap - 4.5),
                    1 => n.margin.left = px(-gap - 4.5),
                    2 => n.margin.top = px(gap - 4.5),
                    _ => n.margin.top = px(-gap - 4.5),
                }
            }
            Bx::Hit(_) => {
                *v = on(hud.hit.0 > 0.0);
                col.0 = if hud.hit.1 { Color::srgb(1.0, 0.25, 0.2) } else { Color::WHITE };
            }
            Bx::MapImg => {
                let s = MAP / SPAN;
                n.left = px(MAP / 2.0 - (me.p.x + land.size / 2.0) * s);
                n.top = px(MAP / 2.0 - (me.p.z + land.size / 2.0) * s);
            }
            Bx::Arrow => {
                if let Some(mut t) = tf {
                    t.rotation = Rot2::radians(-me.yaw);
                }
            }
            Bx::Map => {}
        }
    }
}
