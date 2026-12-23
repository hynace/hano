//! 전투 화면 표시: 나침반, 지도, 체력, 탄약, 표식, 말풍선, 조준경
use crate::{
    Ev,
    data::*,
    game::*,
    scene::{Kit, Own, Tex, hex},
    view::full_scope,
};
use bevy::{asset::RenderAssetUsages, prelude::*, render::render_resource::*};

pub const GOLD: Color = Color::srgb(0.941, 0.706, 0.161);
const RED: Color = Color::srgb(1.0, 0.35, 0.28);
const MINI: f32 = 180.0;
const BIG: f32 = 640.0;
const MARKS: usize = 48;
const FOES: usize = 24;
const BUBS: usize = 14;
const TICKS: usize = 27;

#[derive(Resource, Default)]
pub struct Hud {
    msg: (String, f32),
    kill: ([String; 4], f32),
    feed: Vec<(String, bool, f32)>,
    hit: (f32, bool),
    hurt: f32,
    dir: (Vec3, f32),
    pub big: bool,
    pub wide: bool,
}
#[derive(Resource)]
pub struct Font(pub Handle<bevy::prelude::Font>);
impl Font {
    pub fn tx<S: Into<String>>(&self, s: S, size: f32, col: Color) -> impl Bundle + use<S> {
        let s: String = s.into();
        (Text::new(s), TextFont { font: self.0.clone().into(), font_size: FontSize::Px(size), ..default() }, TextColor(col), TextShadow { offset: Vec2::splat(1.2), color: Color::srgba(0.0, 0.0, 0.0, 0.8) })
    }
    /// 그림자 없는 글씨
    pub fn flat<S: Into<String>>(&self, s: S, size: f32, col: Color) -> impl Bundle + use<S> {
        let s: String = s.into();
        (Text::new(s), TextFont { font: self.0.clone().into(), font_size: FontSize::Px(size), ..default() }, TextColor(col))
    }
}

#[derive(Component, PartialEq, Clone, Copy, Debug)]
pub enum Tx {
    Goal,
    Alive,
    Quest,
    Feed(usize),
    Msg,
    Prompt,
    Kill(usize),
    Sorry,
    Fire,
    Mag,
    Spare,
    Gear(usize),
    Gun(usize),
    GunSub(usize),
    Cast,
    Zone,
    Zero,
    Tick(usize),
    Aim,
    Foe(usize),
    Bub(usize),
}
#[derive(Component, PartialEq, Clone, Copy, Debug)]
pub enum Bx {
    Play,
    Scope,
    Lens(bool),
    Dot,
    Holo,
    Cross(u8),
    Hit(u8),
    Hurt,
    Dir,
    Hp,
    Boost,
    Prompt,
    Cast,
    Tick(usize),
    Aim,
    Foe(usize),
    Bub(usize),
    BigMap,
}
#[derive(Component, Clone, Copy, PartialEq)]
pub enum Mp {
    Pic,
    Shade,
    Ring,
    Next,
    Mark(usize),
    Arrow,
}
#[derive(Component)]
pub struct Ring;
/// 작은 지도인지 큰 지도인지
#[derive(Component)]
pub struct IsBig(bool);

/// 흰 그림을 계산해서 만든다. f는 -1..1 자리의 진하기
fn paint(images: &mut Assets<Image>, own: &mut Own, w: u32, h: u32, f: impl Fn(f32, f32) -> f32) -> Handle<Image> {
    let mut d = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let mut s = 0.0;
            for k in 0..9 {
                let (a, b) = ((k % 3) as f32 / 3.0 + 0.17, (k / 3) as f32 / 3.0 + 0.17);
                s += f((x as f32 + a) / w as f32 * 2.0 - 1.0, (y as f32 + b) / h as f32 * 2.0 - 1.0);
            }
            d.extend([255, 255, 255, (s / 9.0 * 255.0) as u8]);
        }
    }
    let im = images.add(Image::new(Extent3d { width: w, height: h, depth_or_array_layers: 1 }, TextureDimension::D2, d, TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD));
    own.0.push(im.id());
    im
}
fn abs() -> Node {
    Node { position_type: PositionType::Absolute, ..default() }
}
fn mid(top: f32) -> Node {
    Node { width: percent(100), top: percent(top), justify_content: JustifyContent::Center, ..abs() }
}

pub fn setup(mut c: Commands, a: Res<AssetServer>, tex: Res<Tex>, mut images: ResMut<Assets<Image>>, mut own: ResMut<Own>) {
    let font = Font(a.load("fonts/GothicA1-Bold.ttf"));
    let on = |b: bool| b as u8 as f32;
    // 아래를 가리키는 세모, 화면 밖 화살표, 지도의 나, 맞은 방향, 가장자리 붉은 빛
    let tri = paint(&mut images, &mut own, 36, 26, |x, y| on(x.abs() < (1.0 - y) / 2.0));
    let tip = paint(&mut images, &mut own, 68, 44, |x, y| on(x.abs() < (1.0 + y) / 2.0 && y < 1.0 - (1.0 - x.abs()) * 0.64));
    let arrow = paint(&mut images, &mut own, 40, 52, |x, y| on(x.abs() < (1.0 + y) / 2.0 && y < 1.0 - (1.0 - x.abs()) * 0.46));
    let arc = paint(&mut images, &mut own, 160, 24, |x, y| on(y > x * x * 1.6 - 0.8 && y < x * x * 0.9 + 0.1));
    let edge = paint(&mut images, &mut own, 160, 90, |x, y| ((x.hypot(y) / 1.414 - 0.42) / 0.58).clamp(0.0, 1.0));
    let white = Color::WHITE;
    let dim = Color::srgb(0.95, 0.95, 0.93);
    let full = Node { width: percent(100), height: percent(100), ..abs() };
    let tx = |s: &'static str, size: f32, col: Color| font.tx(s, size, col);
    c.spawn((Bx::Play, full.clone(), Visibility::Hidden, GlobalZIndex(1))).with_children(|p| {
        p.spawn((Bx::Scope, Node { justify_content: JustifyContent::Center, ..full.clone() }, Visibility::Hidden)).with_children(|p| {
            let side = || (Node { flex_grow: 1.0, height: percent(100), ..default() }, BackgroundColor(Color::srgb_u8(4, 5, 5)));
            p.spawn(side());
            p.spawn(Node { height: percent(100), aspect_ratio: Some(1.0), flex_shrink: 0.0, ..default() }).with_children(|p| {
                for (six, n) in [(false, "x4"), (true, "x6")] {
                    p.spawn((Bx::Lens(six), full.clone(), ImageNode::new(tex.get(n))));
                }
                p.spawn(mid(84.0)).with_children(|p| {
                    p.spawn((Tx::Zero, font.flat("", 15.0, Color::srgb(0.1, 0.1, 0.1))));
                });
            });
            p.spawn(side());
        });
        p.spawn((Bx::Hurt, full.clone(), ImageNode::new(edge).with_color(Color::srgba(0.55, 0.06, 0.03, 0.0))));
        // 밝은 하늘 위에서도 글씨가 읽히게 위아래를 살짝 어둡게 한다
        for (up, h) in [(true, 110.0), (false, 130.0)] {
            let (a, b) = (Color::srgba(0.02, 0.03, 0.04, 0.42), Color::srgba(0.02, 0.03, 0.04, 0.0));
            let (a, b) = if up { (a, b) } else { (b, a) };
            p.spawn((Node { width: percent(100), height: px(h), top: if up { px(0) } else { auto() }, bottom: if up { auto() } else { px(0) }, ..abs() }, BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::new(a, percent(0)), ColorStop::new(b, percent(100))]))));
        }
        // 가운데를 기준으로 놓는 것들
        let at = |w: f32, h: f32, x: f32, y: f32| Node { width: px(w), height: px(h), left: percent(50), top: percent(50), margin: UiRect { left: px(x - w / 2.0), top: px(y - h / 2.0), ..default() }, ..abs() };
        p.spawn((Bx::Dir, at(80.0, 12.0, 0.0, 0.0), ImageNode::new(arc).with_color(Color::srgba(0.88, 0.19, 0.12, 0.0))));
        for i in 0..4u8 {
            let (w, h) = if i < 2 { (8.0, 2.0) } else { (2.0, 8.0) };
            p.spawn((Bx::Cross(i), at(w, h, 0.0, 0.0), BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.95)), BoxShadow::new(Color::srgba(0.0, 0.0, 0.0, 0.6), px(0), px(0), px(1), px(1))));
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            let (dx, dy) = if i < 2 { (9.0 * s, 9.0 * s) } else { (9.0 * s, -9.0 * s) };
            p.spawn((Bx::Hit(i), at(10.0, 2.0, dx, dy), UiTransform::from_rotation(Rot2::degrees(if i < 2 { 45.0 } else { -45.0 })), BackgroundColor(white), Visibility::Hidden));
        }
        p.spawn((Bx::Holo, Node { border: UiRect::all(px(2)), border_radius: BorderRadius::MAX, ..at(38.0, 38.0, 0.0, 0.0) }, BorderColor::all(Color::srgb(1.0, 0.18, 0.12)), Visibility::Hidden));
        p.spawn((Bx::Dot, Node { border_radius: BorderRadius::MAX, ..at(6.0, 6.0, 0.0, 0.0) }, BackgroundColor(Color::srgb(1.0, 0.18, 0.12)), Visibility::Hidden));
        // 표식, 말풍선
        for i in 0..FOES {
            p.spawn((Bx::Foe(i), Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(1), ..abs() }, Visibility::Hidden)).with_children(|p| {
                p.spawn((FoePic(i, false), Node { width: px(18), height: px(13), ..default() }, ImageNode::new(tri.clone())));
                p.spawn((FoePic(i, true), Node { width: px(34), height: px(22), display: Display::None, ..default() }, ImageNode::new(tip.clone())));
                p.spawn((Tx::Foe(i), tx("", 13.0, white)));
            });
        }
        for i in 0..BUBS {
            p.spawn((Bx::Bub(i), Node { padding: UiRect::bottom(px(30)), ..abs() }, Visibility::Hidden)).with_children(|p| {
                p.spawn((Tx::Bub(i), tx("", 15.0, white)));
            });
        }
        p.spawn((Bx::Aim, Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(5), ..abs() }, Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { width: px(10), height: px(10), ..default() }, UiTransform::from_rotation(Rot2::degrees(45.0)), BackgroundColor(GOLD), Outline::new(px(2), px(0), Color::srgba(0.0, 0.0, 0.0, 0.6))));
            p.spawn((Tx::Aim, tx("", 14.0, white)));
        });
        // 나침반
        p.spawn(Node { width: px(360), height: px(34), left: percent(50), margin: UiRect::left(px(-180)), top: px(8), overflow: Overflow::clip(), ..abs() }).with_children(|p| {
            for i in 0..TICKS {
                p.spawn((Bx::Tick(i), Node { width: px(40), height: px(34), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, justify_content: JustifyContent::End, padding: UiRect::bottom(px(8)), row_gap: px(1), ..abs() })).with_children(|p| {
                    p.spawn((Tx::Tick(i), tx("", 13.0, white)));
                    p.spawn((Node { width: px(1), height: px(5), ..default() }, BackgroundColor(white)));
                });
            }
        });
        p.spawn((Node { width: px(9), height: px(7), left: percent(50), margin: UiRect::left(px(-4.5)), top: px(35), ..abs() }, ImageNode { flip_y: true, ..ImageNode::new(tri.clone()).with_color(GOLD) }));
        p.spawn(Node { left: px(16), top: px(12), flex_direction: FlexDirection::Column, row_gap: px(3), max_width: percent(34), ..abs() }).with_children(|p| {
            p.spawn((Tx::Goal, tx("", 15.0, white)));
            p.spawn((Tx::Alive, tx("", 14.0, dim)));
            p.spawn((Tx::Quest, tx("", 14.0, dim)));
        });
        p.spawn(Node { right: px(16), top: px(12), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(3), ..abs() }).with_children(|p| {
            for i in 0..5 {
                p.spawn((Tx::Feed(i), tx("", 14.0, white)));
            }
        });
        p.spawn(mid(17.0)).with_children(|p| {
            p.spawn((Tx::Msg, tx("", 18.0, white)));
        });
        p.spawn((Bx::Prompt, Node { left: percent(54), top: percent(56), padding: UiRect::axes(px(8), px(4)), column_gap: px(8), align_items: AlignItems::Center, ..abs() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)), Visibility::Hidden)).with_children(|p| {
            p.spawn((Node { padding: UiRect::axes(px(7), px(1)), ..default() }, BackgroundColor(white))).with_child(font.flat("F", 15.0, Color::srgb(0.07, 0.07, 0.07)));
            p.spawn((Tx::Prompt, tx("", 15.0, white)));
        });
        p.spawn(Node { width: percent(100), bottom: percent(27), justify_content: JustifyContent::Center, column_gap: px(6), ..abs() }).with_children(|p| {
            for (i, col) in [RED, white, GOLD].into_iter().enumerate() {
                p.spawn((Tx::Kill(i), tx("", 16.0, col)));
            }
        });
        p.spawn(Node { width: percent(100), bottom: percent(20), justify_content: JustifyContent::Center, ..abs() }).with_children(|p| {
            p.spawn((Tx::Sorry, tx("", 20.0, white)));
        });
        // 치료, 장전
        p.spawn((Bx::Cast, Node { left: percent(50), top: percent(50), width: px(160), margin: UiRect { left: px(-80), top: px(46), ..default() }, flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(4), ..abs() }, Visibility::Hidden)).with_children(|p| {
            p.spawn((Ring, Node { width: px(56), height: px(56), border: UiRect::all(px(4)), border_radius: BorderRadius::MAX, ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.4)), BorderGradient::default()));
            p.spawn((Tx::Cast, tx("", 14.0, white)));
        });
        // 탄약과 체력
        p.spawn(Node { width: px(320), left: percent(50), margin: UiRect::left(px(-160)), bottom: px(18), flex_direction: FlexDirection::Column, ..abs() }).with_children(|p| {
            p.spawn(Node { justify_content: JustifyContent::Center, align_items: AlignItems::End, column_gap: px(9), margin: UiRect::bottom(px(6)), ..default() }).with_children(|p| {
                p.spawn((Tx::Fire, tx("", 14.0, white)));
                p.spawn((Tx::Mag, tx("", 28.0, white)));
                p.spawn((Tx::Spare, tx("", 17.0, dim)));
            });
            p.spawn(Node { height: px(4), margin: UiRect::bottom(px(3)), ..default() }).with_child((Bx::Boost, Node { width: percent(0), height: percent(100), ..default() }, BackgroundColor(GOLD)));
            p.spawn((Node { height: px(18), border: UiRect::all(px(1)), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)), BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.4)))).with_child((Bx::Hp, Node { width: percent(100), height: percent(100), ..default() }, BackgroundColor(white)));
        });
        p.spawn(Node { left: px(16), bottom: px(18), flex_direction: FlexDirection::Column, row_gap: px(4), ..abs() }).with_children(|p| {
            for i in 0..3 {
                p.spawn((Tx::Gear(i), tx("", 14.0, dim)));
            }
        });
        p.spawn(Node { right: px(208), bottom: px(18), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(1), ..abs() }).with_children(|p| {
            for i in 0..2 {
                p.spawn((Tx::Gun(i), tx("", 17.0, white)));
                p.spawn((Tx::GunSub(i), tx("", 13.0, dim), Node { margin: UiRect::bottom(px(5)), ..default() }));
            }
        });
        // 지도 둘
        let map = |p: &mut ChildSpawnerCommands, big: bool| {
            let full = Node { width: percent(100), height: percent(100), ..abs() };
            let round = |w: f32| Node { border: UiRect::all(px(w)), border_radius: BorderRadius::MAX, ..abs() };
            p.spawn((full, IsBig(big), Mp::Pic, ImageNode::default()));
            p.spawn((round(1400.0), IsBig(big), Mp::Shade, BorderColor::all(Color::srgba(0.16, 0.35, 0.86, 0.28))));
            p.spawn((round(2.0), IsBig(big), Mp::Ring, BorderColor::all(hex(0x3d7bff))));
            p.spawn((round(2.0), IsBig(big), Mp::Next, BorderColor::all(white)));
            for i in 0..MARKS {
                p.spawn((Node { width: px(7), height: px(7), ..abs() }, IsBig(big), Mp::Mark(i), BackgroundColor(white), Visibility::Hidden));
            }
            p.spawn((Node { width: px(10), height: px(13), ..abs() }, IsBig(big), Mp::Arrow, ImageNode::new(arrow.clone()).with_color(hex(0xffd21f))));
        };
        let pane = |s: f32| Node { width: px(s), height: px(s), overflow: Overflow::clip(), ..default() };
        let sea = BackgroundColor(Color::srgb_u8(0x34, 0x58, 0x68));
        p.spawn(Node { right: px(14), bottom: px(14), flex_direction: FlexDirection::Column, align_items: AlignItems::End, row_gap: px(4), ..abs() }).with_children(|p| {
            p.spawn((Tx::Zone, tx("", 14.0, white)));
            p.spawn((pane(MINI), sea, Outline::new(px(1), px(0), Color::srgba(1.0, 1.0, 1.0, 0.5)))).with_children(|p| map(p, false));
        });
        p.spawn((Bx::BigMap, Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..full.clone() }, BackgroundColor(Color::srgba(0.04, 0.06, 0.07, 0.82)), Visibility::Hidden)).with_children(|p| {
            p.spawn((pane(BIG), sea)).with_children(|p| map(p, true));
        });
    });
    c.insert_resource(font);
}
#[derive(Component)]
pub struct FoePic(usize, bool);

/// 적이라고 드러났거나 동행이 짚어 준 사람
fn hot(g: &Game, n: &Npc) -> bool {
    n.kind == Kind::Foe && (n.st == St::Drop || n.mark > g.tm || matches!(n.st, St::Wind | St::Fight) && g.tm - n.seen < 2.5)
}

pub fn events(time: Res<Time>, g: Res<Game>, ev: Res<Ev>, mut h: ResMut<Hud>) {
    let dt = time.delta_secs();
    let o = &ev.0;
    if o.stage {
        *h = Hud { wide: h.wide, ..default() };
    }
    if matches!(g.mode, Mode::Pause | Mode::Bag) {
        h.big = false;
    } else {
        h.msg.1 -= dt;
        h.kill.1 -= dt;
        h.hit.0 -= dt;
        h.hurt = (h.hurt - dt * 1.5).max(0.0);
        h.dir.1 = (h.dir.1 - dt * 0.8).max(0.0);
        h.feed.iter_mut().for_each(|f| f.2 -= dt);
        h.feed.retain(|f| f.2 > 0.0);
    }
    if let Some(m) = &o.msg {
        h.msg = m.clone();
    }
    if let Some((a, b, c, d)) = o.kill.clone() {
        h.kill = ([a, b, c, d], 3.2);
    }
    if let Some(k) = o.hit {
        h.hit = (0.16, k);
    }
    if let Some(k) = o.hurt {
        h.hurt = h.hurt.max(k);
    }
    if let Some(p) = o.dir {
        h.dir = (p, 1.0);
    }
    for (t, me) in &o.feed {
        h.feed.push((t.clone(), *me, 7.0));
        if h.feed.len() > 5 {
            h.feed.remove(0);
        }
    }
}

/// 화면 위 자리(UI 단위)와 뒤에 있는지
fn project(g: &Game, aspect: f32, p: Vec3) -> (Vec2, bool) {
    let c = g.me.cam;
    let q = c.rotation.inverse() * (p - c.translation);
    let z = -q.z;
    let t = (g.me.fov.to_radians() / 2.0).tan() * z.abs().max(0.05);
    (Vec2::new(q.x / (t * aspect), q.y / t), z < 0.1)
}

struct Shot {
    pos: Vec2,
    rot: f32,
    off: bool,
    col: Color,
    text: String,
}
/// 누가 나를 봤는지: 노랑은 살피는 중, 빨강은 적, 초록은 다가오는 사람. 화면 밖이면 그쪽 가장자리에 화살표
fn foes(g: &Game, asp: f32) -> Vec<Shot> {
    let mut v = vec![];
    for n in g.folk() {
        let (col, ask) = if hot(g, n) { (Color::srgb(1.0, 0.29, 0.22), false) } else if n.st == St::Idle && n.see && n.aware > 0.12 { (Color::srgb(1.0, 0.82, 0.23), true) } else if n.st == St::Come && n.los { (Color::srgb(0.44, 0.88, 0.54), false) } else { continue };
        let (q, back) = project(g, asp, n.p + Vec3::Y * 2.15);
        let off = back || q.x.abs() > 0.94 || q.y.abs() > 0.9;
        let (w, h) = (720.0 * asp, 720.0);
        if off {
            let a = (n.p.x - g.me.p.x).atan2(-(n.p.z - g.me.p.z)) + g.me.yaw + g.me.free.x;
            let r = h * 0.37;
            v.push(Shot { pos: Vec2::new(w / 2.0 + a.sin() * r * 1.25, h / 2.0 - a.cos() * r), rot: a, off, col, text: String::new() });
        } else {
            v.push(Shot { pos: Vec2::new((q.x * 0.5 + 0.5) * w, (-q.y * 0.5 + 0.5) * h), rot: 0.0, off, col, text: if ask { "?".into() } else { format!("{:.0}m", n.p.distance(g.me.p)) } });
        }
    }
    v.truncate(FOES);
    v
}
fn bubs(g: &Game, asp: f32) -> Vec<(Vec2, String)> {
    let mut v: Vec<_> = g
        .folk()
        .filter(|n| n.say.1 > 0.0 && n.p.distance(g.me.p) < 110.0)
        .filter_map(|n| {
            let (q, back) = project(g, asp, n.p + Vec3::Y * 2.15);
            (!back).then(|| (Vec2::new((q.x * 0.5 + 0.5) * 720.0 * asp, (-q.y * 0.5 + 0.5) * 720.0), n.say.0.clone()))
        })
        .collect();
    v.truncate(BUBS);
    v
}
fn goal(g: &Game) -> Option<(Vec3, f32, String)> {
    if g.ch.survive > 0.0 || g.me.sk > 0.5 {
        return None;
    }
    let p = g.me.p;
    let note = g.notes.iter().filter(|n| !n.got).min_by(|a, b| a.p.distance(p).total_cmp(&b.p.distance(p)));
    let (q, up) = note.map_or((g.land().goal, 5.0), |n| (n.p, 2.0));
    Some((q, up, format!("{}{:.0}m", if note.is_some() { "수첩 " } else { "" }, q.distance(p))))
}

pub fn draw(g: Res<Game>, h: Res<Hud>, win: Query<&Window>, mut txt: Query<(&Tx, &mut Text, &mut TextColor)>, mut bx: Query<(&Bx, &mut Visibility, &mut Node, &mut BackgroundColor, &mut UiTransform, Option<&mut ImageNode>), Without<FoePic>>, mut pics: Query<(&FoePic, &mut Node, &mut ImageNode, &mut UiTransform), Without<Bx>>, mut ring: Query<&mut BorderGradient, With<Ring>>) {
    let g = &*g;
    let Ok(w) = win.single() else { return };
    let asp = w.width() / w.height().max(1.0);
    let hud_on = matches!(g.mode, Mode::Play | Mode::Dead | Mode::End);
    if !hud_on {
        for (b, mut v, ..) in &mut bx {
            if *b == Bx::Play {
                v.set_if_neq(Visibility::Hidden);
            }
        }
        return;
    }
    let (m, s) = (&g.me, &g.s);
    let (foes, bubs, aim) = (foes(g, asp), bubs(g, asp), goal(g));
    let wpn = g.w();
    let deg = (-(m.yaw + m.free.x)).to_degrees().rem_euclid(360.0);
    let tick0 = ((deg - 62.0) / 5.0).ceil() as i32 * 5;
    let cast = match &m.cast {
        Some((k, t, all)) => Some((1.0 - t / all, match k { Cast::Rev(_) => "일으키는 중", Cast::Use(id) => nm(id) }.to_string())),
        None if m.rel > 0.0 => Some((1.0 - m.rel / m.rel_t, "장전".into())),
        None => None,
    };
    let near = match g.near {
        Near::None => String::new(),
        Near::Rev(u) => g.find(u).map(|n| format!("{} 일으키기", n.name)).unwrap_or_default(),
        Near::Item(u) => g.items.iter().find(|i| i.uid == u).map(|i| nm(i.id).to_string()).unwrap_or_default(),
        Near::Crate(_) => "상자 열기".into(),
    };
    let fr = g.friends();
    let killed = h.kill.1 > 0.0;
    let lv = |n: usize| if n > 0 { n.to_string() } else { "-".into() };
    for (t, mut s0, mut col) in &mut txt {
        let mut paint = None;
        let v: String = match *t {
            Tx::Goal => g.ch.goal_text.into(),
            Tx::Alive => format!("생존 {} · {}{}", g.folk().filter(|n| n.st != St::Dead).count() + 1, won(s.money), if fr > 0 { format!(" · 동행 {fr}") } else { String::new() }),
            Tx::Quest => {
                if !g.notes.is_empty() {
                    format!("수첩 {} / {}", m.notes, g.notes.len())
                } else if g.ch.fare > 0 {
                    format!("뱃삯 {} / {}{}", won(s.money + fr * g.ch.share), won(g.ch.fare), if fr > 0 { format!(" (동행이 {}씩 보탠다)", won(g.ch.share)) } else { String::new() })
                } else if g.ch.survive > 0.0 && !g.last {
                    format!("아침까지 {:.0}초", (g.ch.survive - g.tm).max(0.0).ceil())
                } else {
                    String::new()
                }
            }
            Tx::Feed(i) => {
                paint = h.feed.get(i).map(|f| if f.1 { GOLD } else { Color::WHITE });
                h.feed.get(i).map(|f| f.0.clone()).unwrap_or_default()
            }
            Tx::Msg if h.msg.1 > 0.0 => h.msg.0.clone(),
            Tx::Prompt => near.clone(),
            Tx::Kill(i) if killed => h.kill.0[i].clone(),
            Tx::Sorry if killed => h.kill.0[3].clone(),
            Tx::Fire => match (&m.nade, g.gun()) {
                (Some(n), _) => format!("수류탄 · {}", if n.low { "아래로" } else { "위로" }),
                (None, Some(o)) if !m.away => format!("{}{}", if o.mutant() { ["AR · ", "SR · "][o.trig] } else { "" }, if g.semi() { "단발" } else { "연사" }),
                _ => "맨손".into(),
            },
            Tx::Mag => match (&m.nade, g.gun()) {
                (Some(_), _) => s.n("nade").to_string(),
                (None, Some(o)) if !m.away => o.mag.to_string(),
                _ => String::new(),
            },
            Tx::Spare => match (&m.nade, &wpn) {
                (Some(n), _) => n.cook.map(|t| format!("{t:.1}초")).unwrap_or_default(),
                (None, Some(w)) if !m.away => s.n(w.ammo).to_string(),
                _ => String::new(),
            },
            Tx::Gear(0) => format!("헬멧 {}  조끼 {}", lv(s.arm[0]), lv(s.arm[1])),
            Tx::Gear(1) => format!("키트 {}  구급상자 {}  붕대 {}", s.n("medkit"), s.n("kit"), s.n("bandage")),
            Tx::Gear(_) => format!("드링크 {}  수류탄 {}", s.n("drink"), s.n("nade")),
            Tx::Gun(i) => {
                paint = Some(if m.cur == i && !g.bare() { GOLD } else { Color::WHITE });
                format!("{}  {}", i + 1, s.guns[i].as_ref().map_or("비어 있음", |o| fire(o.id).unwrap().name))
            }
            Tx::GunSub(i) => s.guns[i].as_ref().map(|o| {
                let sc = |k: usize| scope(o.sc[k].unwrap_or("iron")).unwrap().name;
                let n = o.part.iter().flatten().count();
                format!("{}{}", if o.mutant() { format!("앞 {} · 뒤 {}", sc(0), sc(1)) } else { sc(0).into() }, if n > 0 { format!(" · 부품 {n}") } else { String::new() })
            }).unwrap_or_default(),
            Tx::Cast => cast.as_ref().map(|c| c.1.clone()).unwrap_or_default(),
            Tx::Zone if g.z.nr > 0.0 => {
                let t = g.z.t.max(0.0).ceil() as i32;
                format!("{} {}:{:02}", if g.z.shrink { "축소 중" } else { "축소까지" }, t / 60, t % 60)
            }
            Tx::Zero => {
                let (o, k) = (g.optic(), g.magnify());
                format!("{}{} · 영점 {:.0}m", if g.trig() == 1 { "뒤 스코프 · " } else { "" }, if k == o.mag { o.name.to_string() } else { format!("{k:.0}배율") }, m.zero)
            }
            Tx::Tick(i) => {
                let a = (tick0 + i as i32 * 5).rem_euclid(360);
                if a % 45 == 0 { ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][a as usize / 45].into() } else if a % 15 == 0 { a.to_string() } else { String::new() }
            }
            Tx::Aim => aim.as_ref().map(|a| a.2.clone()).unwrap_or_default(),
            Tx::Foe(i) => {
                paint = foes.get(i).map(|f| f.col);
                foes.get(i).map(|f| f.text.clone()).unwrap_or_default()
            }
            Tx::Bub(i) => bubs.get(i).map(|b| b.1.clone()).unwrap_or_default(),
            _ => String::new(),
        };
        if s0.0 != v {
            s0.0 = v;
        }
        if let Some(p) = paint {
            col.set_if_neq(TextColor(p));
        }
    }
    let on = |b: bool| if b { Visibility::Inherited } else { Visibility::Hidden };
    let up = Val2::percent(-50.0, -100.0);
    let hip = wpn.as_ref().map_or(0.012, |w| w.hip);
    let gap = 9.0 + (hip * if m.k > 0.6 { 0.45 } else { 1.0 } + m.spread) * [1.0, 0.8, 0.6][m.st as usize] * 420.0;
    let op = g.optic();
    for (b, mut v, mut n, mut col, mut tf, im) in &mut bx {
        let show = match *b {
            Bx::Play => true,
            Bx::Scope => full_scope(g),
            Bx::Lens(six) => six == (op.id != "x4"),
            Bx::Dot => {
                let iron = op.id == "iron";
                let d = if iron { 3.0 } else { 6.0 };
                col.0 = if iron { Color::WHITE } else { Color::srgb(1.0, 0.18, 0.12) };
                let w = Node { width: px(d), height: px(d), margin: UiRect { left: px(-d / 2.0), top: px(-d / 2.0), ..default() }, ..n.clone() };
                n.set_if_neq(w);
                m.sk > 0.85 && !op.tube
            }
            Bx::Holo => m.sk > 0.85 && op.id == "holo",
            Bx::Cross(i) => {
                let (k, w) = (if i % 2 == 0 { gap } else { -gap }, if i < 2 { -4.0 } else { -4.0 });
                if i < 2 { n.margin.left = px(k + w) } else { n.margin.top = px(k + w) }
                m.sk < 0.3 && !m.sprint && g.mode == Mode::Play
            }
            Bx::Hit(_) => {
                col.0 = if h.hit.1 { RED } else { Color::WHITE };
                h.hit.0 > 0.0
            }
            Bx::Hurt => {
                if let Some(mut i) = im {
                    i.color.set_alpha(h.hurt * 0.85);
                }
                h.hurt > 0.01
            }
            Bx::Dir => {
                let a = (h.dir.0.x - m.p.x).atan2(-(h.dir.0.z - m.p.z)) + m.yaw;
                *tf = UiTransform { translation: Val2::px(a.sin() * 130.0, -a.cos() * 130.0), rotation: Rot2::radians(a), ..default() };
                if let Some(mut i) = im {
                    i.color.set_alpha(h.dir.1);
                }
                h.dir.1 > 0.0
            }
            Bx::Hp => {
                n.width = percent(m.hp.clamp(0.0, 100.0));
                col.0 = if m.hp < 25.0 { Color::srgb(0.82, 0.22, 0.17) } else if m.hp < 75.0 { hex(0xf0cfae) } else { hex(0xf4f4f0) };
                true
            }
            Bx::Boost => {
                n.width = percent(m.boost.clamp(0.0, 100.0));
                true
            }
            Bx::Prompt => !near.is_empty() && g.mode == Mode::Play,
            Bx::Cast => cast.is_some(),
            Bx::Tick(i) => {
                let a = (tick0 + i as i32 * 5) as f32 - deg;
                n.left = px(180.0 + a * 360.0 / 130.0 - 20.0);
                a <= 62.0
            }
            Bx::Aim => {
                if let Some((p, u, _)) = &aim {
                    let (mut q, back) = project(g, asp, *p + Vec3::Y * *u);
                    if back {
                        q = Vec2::new(if q.x > 0.0 { 1.0 } else { -1.0 }, 0.0);
                    }
                    n.left = px((q.x.clamp(-0.86, 0.86) * 0.5 + 0.5) * 720.0 * asp);
                    n.top = px((-q.y.clamp(-0.4, 0.72) * 0.5 + 0.5) * 720.0);
                    tf.translation = up;
                }
                aim.is_some()
            }
            Bx::Foe(i) => {
                if let Some(f) = foes.get(i) {
                    (n.left, n.top) = (px(f.pos.x), px(f.pos.y));
                    tf.translation = if f.off { Val2::percent(-50.0, -50.0) } else { up };
                }
                i < foes.len()
            }
            Bx::Bub(i) => {
                if let Some(q) = bubs.get(i) {
                    (n.left, n.top) = (px(q.0.x), px(q.0.y));
                    tf.translation = up;
                }
                i < bubs.len()
            }
            Bx::BigMap => h.big && g.mode == Mode::Play,
        };
        v.set_if_neq(on(show));
    }
    for (p, mut n, mut im, mut tf) in &mut pics {
        let Some(f) = foes.get(p.0) else { continue };
        n.display = if p.1 == f.off { Display::Flex } else { Display::None };
        im.color = f.col;
        tf.rotation = Rot2::radians(f.rot);
    }
    if let (Ok(mut r), Some((k, _))) = (ring.single_mut(), &cast) {
        let a = k.clamp(0.0, 1.0) * std::f32::consts::TAU;
        let dim = Color::srgba(1.0, 1.0, 1.0, 0.25);
        *r = BorderGradient::from(ConicGradient::new(UiPosition::CENTER, vec![AngularColorStop::new(Color::WHITE, 0.0), AngularColorStop::new(Color::WHITE, a), AngularColorStop::new(dim, a), AngularColorStop::new(dim, std::f32::consts::TAU)]));
    }
}

pub fn maps(g: Res<Game>, h: Res<Hud>, kit: Res<Kit>, mut q: Query<(&Mp, &IsBig, &mut Node, &mut Visibility, &mut UiTransform, &mut BackgroundColor, Option<&mut ImageNode>)>) {
    if !matches!(g.mode, Mode::Play | Mode::Dead | Mode::End) {
        return;
    }
    let m = &g.me;
    let mut mk: Vec<(f32, f32, u32, bool)> = vec![];
    let left: Vec<_> = g.notes.iter().filter(|n| !n.got).collect();
    if left.is_empty() {
        mk.push((g.land().goal.x, g.land().goal.z, 0xf0b429, true));
    }
    mk.extend(left.iter().map(|n| (n.p.x, n.p.z, 0xfff6d0, true)));
    mk.extend(g.folk().filter(|n| matches!(n.st, St::Follow | St::Down)).map(|n| (n.p.x, n.p.z, 0x6fd08a, false)));
    mk.extend(g.flares.iter().map(|f| (f.b.x, f.b.z, 0xffa23a, true)));
    mk.extend(g.folk().filter(|n| n.kind == Kind::Foe && n.st != St::Dead && (hot(&g, n) || g.tm - n.shot_at < 3.0)).map(|n| (n.p.x, n.p.z, 0xff3a28, false)));
    for (p, big, mut n, mut v, mut tf, mut col, im) in &mut q {
        let (size, span, cx, cz) = if big.0 { (BIG, 500.0, 0.0, 0.0) } else { (MINI, if h.wide { 240.0 } else { 130.0 }, m.p.x, m.p.z) };
        if big.0 && !h.big {
            continue;
        }
        let k = size / span;
        let at = |x: f32, z: f32| ((x - cx) * k + size / 2.0, (z - cz) * k + size / 2.0);
        let mut circle = |x: f32, z: f32, r: f32, b: f32| {
            let ((a, c), r) = (at(x, z), (r * k + b).max(0.0));
            (n.left, n.top, n.width, n.height) = (px(a - r), px(c - r), px(r * 2.0), px(r * 2.0));
        };
        match *p {
            Mp::Pic => {
                let s = g.land().size;
                let (a, c) = at(-s / 2.0, -s / 2.0);
                (n.left, n.top, n.width, n.height) = (px(a), px(c), px(s * k), px(s * k));
                if let Some(mut i) = im
                    && i.image != kit.map
                {
                    i.image = kit.map.clone();
                }
            }
            Mp::Shade => circle(g.z.x, g.z.z, g.z.r, 1400.0),
            Mp::Ring => circle(g.z.x, g.z.z, g.z.r, 1.0),
            Mp::Next => {
                circle(g.z.nx, g.z.nz, g.z.nr, 1.0);
                v.set_if_neq(if g.z.nr > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
            }
            Mp::Mark(i) => {
                let Some(&(x, z, c, d)) = mk.get(i) else {
                    v.set_if_neq(Visibility::Hidden);
                    continue;
                };
                let (mut a, mut b) = at(x, z);
                if !big.0 {
                    (a, b) = (a.clamp(6.0, size - 6.0), b.clamp(6.0, size - 6.0));
                }
                (n.left, n.top) = (px(a - 3.5), px(b - 3.5));
                tf.rotation = Rot2::degrees(if d { 45.0 } else { 0.0 });
                col.0 = hex(c);
                v.set_if_neq(Visibility::Inherited);
            }
            Mp::Arrow => {
                let (a, b) = at(m.p.x, m.p.z);
                (n.left, n.top) = (px(a - 5.0), px(b - 6.5));
                tf.rotation = Rot2::radians(-m.yaw);
            }
        }
    }
}
