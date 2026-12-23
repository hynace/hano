//! 첫 화면, 장 카드, 상점, 가방, 일시정지. 버튼은 게임에 할 일(Act)을 넘긴다
use crate::{
    Ev, Ready, TITLE,
    data::*,
    game::*,
    hud::{Font, GOLD},
};
use bevy::{input::mouse::AccumulatedMouseScroll, prelude::*, ui::FocusPolicy};

#[derive(Component)]
pub struct Root;
#[derive(Component)]
pub struct Btn(pub Act, Color);
/// 내용이 길면 휠로 넘긴다. 다시 그려도 자리를 기억한다
#[derive(Component)]
pub struct Scroll(usize);
#[derive(Resource, Default)]
pub struct Scrolls([f32; 4]);

const PAPER: Color = Color::srgb(0.91, 0.9, 0.875);
const INK: Color = Color::srgb(0.086, 0.098, 0.106);
const DIM: Color = Color::srgb(0.79, 0.8, 0.79);

const KEYS: [(&str, &str); 24] = [
    ("WASD", "이동"),
    ("Shift", "달리기, 조준 중 숨 참기"),
    ("= / `", "자동 달리기 / 걷기"),
    ("Space", "점프, 넘기, 일어서기"),
    ("C / Z", "앉기 / 엎드리기"),
    ("Q / E", "몸 기울이기"),
    ("왼쪽 클릭", "사격. 맨손이면 주먹"),
    ("우클릭", "짧게 조준경, 길게 어깨 조준"),
    ("Alt+우클릭", "뮤턴트 앞뒤 방아쇠 전환"),
    ("Alt", "주변 둘러보기"),
    ("B", "단발 / 연사"),
    ("R", "장전. 수류탄은 핀 뽑기"),
    ("1 / 2, 휠", "총 바꾸기. 6배율부터 휠로 배율"),
    ("PgUp / PgDn", "영점 조절"),
    ("X", "총 넣기"),
    ("G / 5", "수류탄. 우클릭으로 위아래"),
    ("F", "줍기, 일으키기, 상자"),
    ("Tab / I", "가방"),
    ("7 8 9 0", "키트, 구급상자, 붕대, 드링크"),
    ("H", "알맞은 치료 쓰기"),
    ("M / N", "큰 지도 / 작은 지도 넓게"),
    ("V", "1인칭 / 3인칭"),
    ("F11", "전체 화면"),
    ("Esc", "일시정지"),
];

struct Ui<'a> {
    f: &'a Font,
}
impl Ui<'_> {
    fn btn(&self, p: &mut ChildSpawnerCommands, t: impl Into<String>, a: Act, quiet: bool) {
        let c = if quiet { PAPER } else { GOLD };
        p.spawn((Interaction::None, FocusPolicy::Block, Btn(a, c), Node { padding: UiRect::axes(px(24), px(12)), border_radius: BorderRadius::all(px(2)), ..default() }, BackgroundColor(c))).with_child(self.f.flat(t, 16.0, INK));
    }
    fn small(&self, p: &mut ChildSpawnerCommands, t: impl Into<String>, a: Act) {
        let c = Color::srgba(1.0, 1.0, 1.0, 0.12);
        p.spawn((Interaction::None, FocusPolicy::Block, Btn(a, c), Node { padding: UiRect::axes(px(9), px(7)), flex_shrink: 0.0, border_radius: BorderRadius::all(px(2)), ..default() }, BackgroundColor(c))).with_child(self.f.flat(t, 13.0, DIM));
    }
    fn keys(&self, p: &mut ChildSpawnerCommands, rows: usize) {
        p.spawn(Node { display: Display::Grid, grid_template_rows: RepeatedGridTrack::auto(rows as u16), grid_auto_flow: GridAutoFlow::Column, column_gap: px(28), row_gap: px(4), ..default() }).with_children(|p| {
            for (k, v) in KEYS {
                p.spawn(Node { column_gap: px(8), ..default() }).with_children(|p| {
                    p.spawn(self.f.tx(k, 14.0, GOLD));
                    p.spawn(self.f.tx(v, 14.0, Color::WHITE));
                });
            }
        });
    }
}
/// 한글이 낱말 중간에서 끊기지 않게 띄어쓰기 자리에서 줄을 바꾼다
fn wrap(t: &str, size: f32, width: f32) -> String {
    let wide = |s: &str| s.chars().map(|c| if c as u32 > 0x2e80 { 1.0 } else if c == ' ' || c.is_ascii_punctuation() { 0.32 } else { 0.62 }).sum::<f32>() * size;
    let (mut out, mut x) = (String::new(), 0.0);
    for w in t.split(' ') {
        let k = wide(w);
        if x > 0.0 && x + k > width {
            out.push('\n');
            x = 0.0;
        } else if x > 0.0 {
            out.push(' ');
        }
        out += w;
        x += k + size * 0.32;
    }
    out
}
fn col(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}
fn row(gap: f32) -> Node {
    Node { column_gap: px(gap), row_gap: px(gap), flex_wrap: FlexWrap::Wrap, align_items: AlignItems::Center, ..default() }
}
fn scroll(k: usize, h: f32, s: &Scrolls) -> impl Bundle + use<> {
    (Scroll(k), Node { max_height: px(h), overflow: Overflow::scroll_y(), padding: UiRect::right(px(4)), ..col(3.0) }, ScrollPosition(Vec2::new(0.0, s.0[k])))
}

pub fn build(mut c: Commands, g: Res<Game>, ev: Res<Ev>, ready: Res<Ready>, f: Res<Font>, old: Query<Entity, With<Root>>, mut sc: ResMut<Scrolls>, mut was: Local<(bool, bool)>) {
    let title = g.mode == Mode::Title && g.card.is_none();
    if !ev.0.ui && *was == (ready.0, title) {
        return;
    }
    if was.1 != title || !matches!(g.card, Some(Card::Bag | Card::Shop(_))) {
        sc.0 = [0.0; 4];
    }
    *was = (ready.0, title);
    for e in &old {
        c.entity(e).despawn();
    }
    let ui = Ui { f: &f };
    let full = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    if title {
        c.spawn((Root, GlobalZIndex(5), Node { padding: UiRect::all(px(48)), flex_direction: FlexDirection::Column, justify_content: JustifyContent::SpaceBetween, ..full }, BackgroundGradient::from(LinearGradient::to_bottom(vec![ColorStop::new(Color::srgba(0.05, 0.07, 0.08, 0.6), percent(0)), ColorStop::new(Color::srgba(0.05, 0.07, 0.08, 0.0), percent(40)), ColorStop::new(Color::srgba(0.05, 0.07, 0.08, 0.0), percent(48)), ColorStop::new(Color::srgba(0.05, 0.07, 0.08, 0.9), percent(100))])))).with_children(|p| {
            p.spawn(Node { max_width: px(560), ..col(14.0) }).with_children(|p| {
                p.spawn(f.tx(TITLE, 88.0, Color::WHITE));
                p.spawn(f.tx(wrap("꿈에서 본 배틀로얄. 매번 다른 섬에 맨손으로 떨어진다. 집을 뒤져 총을 줍고 부품을 맞춘다. 멀리서 누가 손을 든다. 신호탄일까, 인사일까.", 17.0, 560.0), 17.0, Color::WHITE));
            });
            p.spawn(col(16.0)).with_children(|p| {
                p.spawn(row(10.0)).with_children(|p| {
                    if !ready.0 {
                        p.spawn(f.tx("불러오는 중…", 18.0, GOLD));
                        return;
                    }
                    ui.btn(p, "게임 시작", Act::New, false);
                    if g.saved.is_some() {
                        ui.btn(p, "이어하기", Act::Continue, true);
                    }
                    ui.btn(p, format!("난이도: {}", g.diff().name), Act::Diff, true);
                    ui.btn(p, format!("그래픽: {}", if g.opt.low { "낮음" } else { "높음" }), Act::Gfx, true);
                    ui.btn(p, "끝내기", Act::Quit, true);
                });
                ui.keys(p, 6);
            });
        });
        return;
    }
    let Some(card) = &g.card else { return };
    c.spawn((Root, GlobalZIndex(5), Node { justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..full }, BackgroundColor(Color::srgba(0.06, 0.075, 0.08, 0.92)))).with_children(|p| {
        let head = |p: &mut ChildSpawnerCommands, small: &str, t: &str| {
            if !small.is_empty() {
                p.spawn(f.tx(small, 15.0, GOLD));
            }
            p.spawn((f.tx(t, 42.0, Color::WHITE), Node { margin: UiRect::bottom(px(10)), ..default() }));
        };
        match card {
            Card::Text { small, title, p: ps, tally, btns } => {
                p.spawn(Node { width: px(680), ..col(9.0) }).with_children(|p| {
                    head(p, small, title);
                    for t in ps {
                        p.spawn(f.tx(wrap(t, 17.0, 680.0), 17.0, Color::WHITE));
                    }
                    if !tally.is_empty() {
                        p.spawn((Node { border: UiRect::top(px(1)), margin: UiRect::top(px(14)), padding: UiRect::top(px(14)), ..col(8.0) }, BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.33)))).with_children(|p| {
                            for (a, b) in tally {
                                p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..default() }).with_children(|p| {
                                    p.spawn(f.tx(a, 16.0, Color::WHITE));
                                    p.spawn(f.tx(b, 16.0, Color::WHITE));
                                });
                            }
                        });
                    }
                    p.spawn(Node { margin: UiRect::top(px(18)), ..row(10.0) }).with_children(|p| {
                        for (t, a, q) in btns {
                            ui.btn(p, t, a.clone(), *q);
                        }
                    });
                });
            }
            Card::Shop(next) => {
                p.spawn(Node { width: px(860), ..col(8.0) }).with_children(|p| {
                    head(p, "상점", &won(g.s.money));
                    if *next == 2 {
                        p.spawn(f.tx(format!("무전기가 말한다. \"다음엔 뱃삯 {}이 필요할 거야.\"", won(g.all[2].fare)), 16.0, Color::WHITE));
                    }
                    p.spawn(scroll(0, 460.0, &sc)).with_children(|p| {
                        for (t, l) in SHOP {
                            let v: Vec<_> = l.iter().filter(|i| g.fits(i.0)).collect();
                            if v.is_empty() {
                                continue;
                            }
                            p.spawn((f.tx(t, 15.0, GOLD), Node { margin: UiRect::top(px(8)), flex_shrink: 0.0, ..default() }));
                            p.spawn(Node { flex_shrink: 0.0, ..row(6.0) }).with_children(|p| {
                                for &&(id, n, cost) in &v {
                                    let ok = g.s.money >= cost;
                                    let bg = if ok { PAPER } else { PAPER.with_alpha(0.35) };
                                    let name = format!("{}{}{}", nm(id), if is_ammo(id) { format!(" {n}발") } else if n > 1 { format!(" {n}개") } else { String::new() }, if fire(id).is_some() { " + 30발" } else { "" });
                                    let mut e = p.spawn((Node { width: px(208), padding: UiRect::axes(px(13), px(10)), border_radius: BorderRadius::all(px(2)), ..col(4.0) }, BackgroundColor(bg)));
                                    if ok {
                                        e.insert((Interaction::None, FocusPolicy::Block, Btn(Act::Buy(id, n, cost), bg)));
                                    }
                                    e.with_children(|p| {
                                        p.spawn(f.flat(name, 15.0, INK));
                                        p.spawn(f.flat(won(cost), 14.0, Color::srgb(0.56, 0.14, 0.09)));
                                    });
                                }
                            });
                        }
                    });
                    p.spawn(Node { margin: UiRect::top(px(12)), ..row(10.0) }).with_children(|p| ui.btn(p, "다음 장으로", Act::Intro(*next), false));
                });
            }
            Card::Pause => {
                p.spawn(Node { width: px(680), ..col(12.0) }).with_children(|p| {
                    head(p, "", "일시정지");
                    p.spawn(row(10.0)).with_children(|p| {
                        ui.btn(p, "계속하기", Act::Play, false);
                        ui.btn(p, "이 장 다시", Act::Restart, true);
                        ui.btn(p, "조작법", Act::Keys, true);
                        ui.btn(p, "끝내기", Act::Quit, true);
                    });
                    p.spawn(row(10.0)).with_children(|p| {
                        p.spawn(f.tx("감도", 16.0, Color::WHITE));
                        ui.btn(p, "-", Act::Sens(-1), true);
                        p.spawn((f.tx(format!("{:.1}", g.opt.sens), 18.0, GOLD), Node { width: px(32), ..default() }));
                        ui.btn(p, "+", Act::Sens(1), true);
                        ui.btn(p, format!("그래픽: {}", if g.opt.low { "낮음" } else { "높음" }), Act::Gfx, true);
                        ui.btn(p, format!("난이도: {}", g.diff().name), Act::Diff, true);
                        ui.btn(p, if g.opt.sound { "소리: 켜짐" } else { "소리: 꺼짐" }, Act::Sound, true);
                    });
                });
            }
            Card::Keys => {
                p.spawn(col(14.0)).with_children(|p| {
                    head(p, "", "조작법");
                    ui.keys(p, 12);
                    p.spawn(Node { margin: UiRect::top(px(12)), ..row(10.0) }).with_children(|p| ui.btn(p, "돌아가기", Act::Pause, false));
                });
            }
            Card::Bag => bag(p, &g, &ui, &sc),
        }
    });
}

/// 가방: 왼쪽은 발밑, 가운데는 배낭, 오른쪽은 총과 부품. 누르면 줍고, 끼우고, 뺀다
fn bag(p: &mut ChildSpawnerCommands, g: &Game, ui: &Ui, sc: &Scrolls) {
    let f = ui.f;
    let info = |id: Id| part(id).map(|p| p.info).or(scope(id).map(|_| "조준경")).or(fire(id).map(|w| w.ammo)).unwrap_or("");
    let line = |p: &mut ChildSpawnerCommands, id: Id, n: i32, a: Option<Act>, x: Option<Act>| {
        p.spawn(Node { column_gap: px(4), flex_shrink: 0.0, ..default() }).with_children(|p| {
            let bg = Color::srgba(1.0, 1.0, 1.0, 0.09);
            let mut e = p.spawn((Node { flex_grow: 1.0, padding: UiRect::axes(px(10), px(6)), justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, column_gap: px(8), ..default() }, BackgroundColor(bg)));
            if let Some(a) = a {
                e.insert((Interaction::None, FocusPolicy::Block, Btn(a, bg)));
            }
            e.with_children(|p| {
                p.spawn(col(0.0)).with_children(|p| {
                    p.spawn(f.flat(nm(id), 14.0, Color::WHITE));
                    let i = info(id);
                    if !i.is_empty() {
                        p.spawn(f.flat(i, 11.5, DIM));
                    }
                });
                if n > 1 || item(id).is_some() {
                    p.spawn(f.flat(n.to_string(), 14.0, GOLD));
                }
            });
            if let Some(x) = x {
                ui.small(p, "버리기", x);
            }
        });
    };
    p.spawn(Node { width: percent(94), max_width: px(1180), ..col(14.0) }).with_children(|p| {
        p.spawn(Node { column_gap: px(22), align_items: AlignItems::Start, ..default() }).with_children(|p| {
            let sec = |w: f32| Node { width: percent(w), ..col(8.0) };
            p.spawn(sec(29.0)).with_children(|p| {
                p.spawn(f.tx("주변", 24.0, Color::WHITE));
                p.spawn(scroll(1, 500.0, sc)).with_children(|p| {
                    let v = g.around();
                    if v.is_empty() {
                        p.spawn(f.tx("발밑에 아무것도 없다.", 15.0, DIM));
                    }
                    for (id, n, at, k) in v {
                        line(p, id, n, Some(Act::Get(at, k)), None);
                    }
                });
            });
            p.spawn(sec(33.0)).with_children(|p| {
                p.spawn(f.tx("배낭", 24.0, Color::WHITE));
                p.spawn(scroll(2, 500.0, sc)).with_children(|p| {
                    let mut none = true;
                    for (id, n) in INV.iter().map(|i| (*i, g.s.n(i))).filter(|e| e.1 > 0) {
                        none = false;
                        line(p, id, n, matches!(id, "medkit" | "kit" | "bandage" | "drink").then_some(Act::Use(id)), Some(Act::DropInv(id)));
                    }
                    for (id, n) in g.s.bag.iter().filter(|e| *e.1 > 0) {
                        none = false;
                        line(p, id, *n, Some(Act::Equip(id)), Some(Act::DropBag(id)));
                    }
                    if none {
                        p.spawn(f.tx("배낭이 비어 있다.", 15.0, DIM));
                    }
                });
            });
            p.spawn(sec(38.0)).with_children(|p| {
                p.spawn(f.tx("무기", 24.0, Color::WHITE));
                for i in 0..2 {
                    let on = g.me.cur == i && g.s.guns[i].is_some();
                    p.spawn((Node { padding: UiRect::all(px(11)), border: UiRect::left(px(3)), ..col(8.0) }, BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.06)), BorderColor::all(if on { GOLD } else { Color::srgba(1.0, 1.0, 1.0, 0.2) }))).with_children(|p| {
                        let Some(o) = &g.s.guns[i] else {
                            p.spawn(f.tx(format!("{}  빈 무기 칸", i + 1), 15.0, DIM));
                            return;
                        };
                        let w = o.stats();
                        p.spawn(Node { justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() }).with_children(|p| {
                            p.spawn(Node { column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(|p| {
                                p.spawn(f.tx(format!("{}  {}", i + 1, fire(o.id).unwrap().name), 18.0, Color::WHITE));
                                p.spawn(f.tx(format!("{} · {} / {}", w.ammo, o.mag, g.s.n(w.ammo)), 13.0, DIM));
                            });
                            ui.small(p, "버리기", Act::DropGun(i));
                        });
                        p.spawn(row(5.0)).with_children(|p| {
                            let mut slot = |t: &str, v: Option<Id>, k: usize| {
                                let bg = if v.is_some() { Color::srgba(0.94, 0.7, 0.16, 0.22) } else { Color::srgba(1.0, 1.0, 1.0, 0.07) };
                                let mut e = p.spawn((Node { width: px(130), padding: UiRect::axes(px(9), px(6)), ..col(1.0) }, BackgroundColor(bg)));
                                if v.is_some() {
                                    e.insert((Interaction::None, FocusPolicy::Block, Btn(Act::Unequip(i, k), bg)));
                                }
                                e.with_children(|p| {
                                    p.spawn(f.flat(t, 11.5, DIM));
                                    p.spawn(f.flat(v.map_or("비어 있음", nm), 13.0, if v.is_some() { Color::WHITE } else { DIM }));
                                });
                            };
                            slot(if o.mutant() { "앞 조준경" } else { "조준경" }, o.sc[0], 0);
                            if o.mutant() {
                                slot("뒤 조준경 45도", o.sc[1], 1);
                            }
                            for &k in rig(o.id) {
                                slot(SLOT[k], o.part[k], k + 2);
                            }
                        });
                    });
                }
                let lv = |n: usize| if n > 0 { format!("{n}레벨") } else { "없음".into() };
                p.spawn(f.tx(format!("헬멧 {}    조끼 {}", lv(g.s.arm[0]), lv(g.s.arm[1])), 15.0, Color::WHITE));
            });
        });
        p.spawn(row(10.0)).with_children(|p| ui.btn(p, "닫기", Act::Play, false));
    });
}

pub fn click(mut g: ResMut<Game>, q: Query<(&Interaction, &Btn), Changed<Interaction>>, mut look: Query<(&Interaction, &Btn, &mut BackgroundColor)>) {
    for (i, b) in &q {
        if *i == Interaction::Pressed {
            let bag = g.mode == Mode::Bag;
            g.act(b.0.clone());
            if bag || g.mode != Mode::Play {
                g.snd("tick", 0.5);
            }
            break;
        }
    }
    for (i, b, mut c) in &mut look {
        let to = if *i == Interaction::None { b.1 } else { b.1.mix(&Color::WHITE, 0.35).with_alpha((b.1.alpha() + 0.12).min(1.0)) };
        c.set_if_neq(BackgroundColor(to));
    }
}
pub fn wheel(w: Res<AccumulatedMouseScroll>, win: Query<&Window>, mut q: Query<(&Scroll, &mut ScrollPosition, &ComputedNode, &UiGlobalTransform)>, mut sc: ResMut<Scrolls>) {
    let Some(at) = win.single().ok().and_then(|w| w.physical_cursor_position()) else { return };
    for (s, mut p, n, t) in &mut q {
        if w.delta.y != 0.0 && ((at - t.translation).abs() * 2.0).cmple(n.size()).all() {
            let max = ((n.content_size().y - n.size().y) * n.inverse_scale_factor()).max(0.0);
            p.0.y = (p.0.y - w.delta.y.signum() * 60.0).clamp(0.0, max);
            sc.0[s.0] = p.0.y;
        }
    }
}
