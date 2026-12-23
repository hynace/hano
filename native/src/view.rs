//! 게임 상태를 화면에 옮긴다: 사람, 손에 든 총, 물건, 낙하산, 연기, 카메라, 소리
use crate::{
    Ev,
    body::{Body, Grip, Hold, Pose, Skel, clean},
    data::*,
    game::*,
    scene::{Alert, Kit, Tex, hex, mesh, model, read},
    world::{Blob, Geo, Span},
};
use bevy::{
    audio::{SpatialScale, Volume},
    camera::visibility::NoFrustumCulling,
    core_pipeline::tonemapping::Tonemapping,
    light::NotShadowCaster,
    prelude::*,
};
use serde::Deserialize;
use std::{collections::HashMap, f32::consts::FRAC_PI_4};

#[derive(Deserialize)]
struct PartFile {
    m: String,
    p: Span,
    n: Span,
}
#[derive(Deserialize)]
struct GunFile {
    mats: HashMap<String, [f32; 5]>,
    guns: HashMap<String, OneFile>,
    scopes: HashMap<String, ScopeFile>,
    items: HashMap<String, Vec<PartFile>>,
}
#[derive(Deserialize)]
struct OneFile {
    parts: Vec<PartFile>,
    gear: HashMap<String, Vec<PartFile>>,
    r: Vec<[f32; 3]>,
    l: Vec<[f32; 3]>,
    mz: [f32; 3],
    mount: Vec<[f32; 3]>,
}
#[derive(Deserialize)]
struct ScopeFile {
    parts: Vec<PartFile>,
    y: f32,
    eye: f32,
}
type Parts = Vec<(Handle<Mesh>, Handle<StandardMaterial>)>;
struct One {
    parts: Parts,
    gear: HashMap<String, Parts>,
    grip: Grip,
    mz: Vec3,
    mount: Vec<Vec3>,
}
#[derive(Resource)]
pub struct Guns {
    one: HashMap<String, One>,
    /// 모양, 조준선 높이, 눈까지 거리
    scopes: HashMap<String, (Parts, f32, f32)>,
    items: HashMap<String, Parts>,
    red: Handle<StandardMaterial>,
    stick: Handle<Mesh>,
    page: (Handle<Mesh>, Handle<StandardMaterial>),
    dot: (Handle<Mesh>, Handle<StandardMaterial>),
}
fn cant(k: usize) -> Quat {
    Quat::from_rotation_z(if k == 1 { -FRAC_PI_4 } else { 0.0 })
}
fn add(p: &mut ChildSpawnerCommands, parts: &Parts) {
    for (m, t) in parts {
        p.spawn((Mesh3d(m.clone()), MeshMaterial3d(t.clone())));
    }
}
impl Guns {
    /// 총 하나를 부품과 조준경까지 붙여 만든다
    fn put(&self, c: &mut Commands, a: &AssetServer, g: &Gun) -> Entity {
        let o = &self.one[g.id];
        c.spawn((Transform::default(), Visibility::Hidden))
            .with_children(|p| {
                if g.id == "kar98" {
                    p.spawn((WorldAssetRoot(model(a, "kar98")), Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2))));
                }
                add(p, &o.parts);
                for q in g.part.iter().flatten() {
                    if let Some(x) = o.gear.get(*q) {
                        add(p, x);
                    }
                }
                for (k, m) in o.mount.iter().enumerate() {
                    let r = cant(k);
                    p.spawn((Transform { translation: r * *m, rotation: r, scale: Vec3::ONE }, Visibility::default())).with_children(|p| add(p, &self.scopes[g.sc[k].unwrap_or("iron")].0));
                }
            })
            .id()
    }
    /// 총 기준 조준선 자리와 눈까지 거리
    fn sight(&self, g: &Gun) -> (Vec3, f32) {
        let k = g.trig.min(self.one[g.id].mount.len() - 1);
        let s = &self.scopes[g.sc[k].unwrap_or("iron")];
        (cant(k) * (self.one[g.id].mount[k] + Vec3::Y * s.1), s.2)
    }
    fn item(&self, c: &mut Commands, a: &AssetServer, id: Id, g: Option<&Gun>) -> Entity {
        let root = c.spawn((Transform::default(), Visibility::default(), Flat)).id();
        let kid = if fire(id).is_some() {
            let e = self.put(c, a, g.unwrap_or(&Gun::new(id)));
            c.entity(e).insert((Transform::from_xyz(0.0, 0.05, 0.0).with_rotation(Quat::from_rotation_z(1.5)), Visibility::Inherited));
            e
        } else if is_ammo(id) {
            c.spawn((WorldAssetRoot(model(a, "ammo")), Transform::from_scale(Vec3::splat(1.25)))).id()
        } else if id == "nade" {
            c.spawn((WorldAssetRoot(model(a, "nade")), Transform::from_xyz(0.0, 0.05, 0.0).with_rotation(Quat::from_rotation_z(1.5)))).id()
        } else {
            let (p, s) = match self.scopes.get(id) {
                Some(s) => (&s.0, 1.5),
                None => (&self.items[id], 1.0),
            };
            c.spawn((Transform::from_scale(Vec3::splat(s)), Visibility::default())).with_children(|q| add(q, p)).id()
        };
        c.entity(root).add_child(kid);
        root
    }
}

/// 그림자를 드리우지 않는 작은 것
#[derive(Component)]
pub struct Flat;
/// 눈앞의 총
#[derive(Component)]
pub struct Vm;
#[derive(Component)]
pub struct Puff {
    v: Vec3,
    t: f32,
    life: f32,
    r: [f32; 2],
    a: f32,
    g: f32,
    spin: f32,
    mat: Handle<StandardMaterial>,
}
#[derive(Component)]
pub struct FlashLight(f32);
#[derive(Resource)]
pub struct FxKit {
    quad: Handle<Mesh>,
    tracer: (Handle<Mesh>, Handle<StandardMaterial>),
    glow: Handle<StandardMaterial>,
}
struct Actor {
    root: Entity,
    gun: Option<(Entity, String)>,
    mz: Vec3,
    seen: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum K {
    Item,
    Crate,
    Chute,
    Torch,
    Flare,
    Nade,
    Note,
    Page,
    Plane,
    Shot,
    Dot,
}
#[derive(Resource, Default)]
pub struct Actors {
    /// 0은 나
    who: HashMap<u32, Actor>,
    vm: Option<(Entity, String)>,
    things: HashMap<(K, u32), (Entity, bool)>,
}
impl Actors {
    pub fn bodies_ready(&self, q: &Query<&Body>) -> bool {
        !self.who.is_empty() && self.who.values().all(|a| q.get(a.root).is_ok_and(|b| !b.bones.is_empty()))
    }
}

pub fn setup(mut c: Commands, tex: Res<Tex>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    c.insert_resource(Skel::load(&read("world/people.json"), &Blob(read("world/people.bin"))));
    let f: GunFile = serde_json::from_slice(&read("world/guns.json")).unwrap();
    let b = Blob(read("world/guns.bin"));
    let ms: HashMap<String, Handle<StandardMaterial>> = f
        .mats
        .iter()
        .map(|(k, c)| (k.clone(), mats.add(StandardMaterial { base_color: Color::linear_rgb(c[0], c[1], c[2]), perceptual_roughness: c[3], metallic: c[4] * 0.7, cull_mode: None, double_sided: true, ..default() })))
        .collect();
    let stick = meshes.add(Capsule3d::new(0.02, 0.2).mesh().build().rotated_by(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)));
    let page = (meshes.add(Cuboid::new(0.3, 0.02, 0.42)), mats.add(StandardMaterial { base_color: hex(0xd9cfae), perceptual_roughness: 1.0, ..default() }));
    let dot = (meshes.add(Sphere::new(0.035).mesh().ico(1).unwrap()), mats.add(StandardMaterial { base_color: Color::linear_rgba(2.0, 2.0, 2.0, 0.75), alpha_mode: AlphaMode::Blend, unlit: true, fog_enabled: false, ..default() }));
    let mut parts = |v: &Vec<PartFile>| -> Parts { v.iter().map(|p| (meshes.add(mesh(&Geo { p: p.p, n: p.n, u: None, i: None }, &b, false)), ms[&p.m].clone())).collect() };
    let v3 = |v: &Vec<[f32; 3]>| v.iter().map(|&v| Vec3::from(v)).collect::<Vec<_>>();
    c.insert_resource(Guns {
        one: f.guns.iter().map(|(k, o)| (k.clone(), One { parts: parts(&o.parts), gear: o.gear.iter().map(|(k, v)| (k.clone(), parts(v))).collect(), grip: Grip { r: v3(&o.r), l: v3(&o.l), roll: [0.0, FRAC_PI_4] }, mz: o.mz.into(), mount: v3(&o.mount) })).collect(),
        scopes: f.scopes.iter().map(|(k, s)| (k.clone(), (parts(&s.parts), s.y, s.eye))).collect(),
        items: f.items.iter().map(|(k, v)| (k.clone(), parts(v))).collect(),
        red: ms["red"].clone(),
        stick,
        page,
        dot,
    });
    c.insert_resource(FxKit {
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        tracer: (meshes.add(Cuboid::new(0.025, 0.025, 1.0)), mats.add(StandardMaterial { base_color: Color::linear_rgba(3.0, 2.2, 1.0, 0.75), unlit: true, alpha_mode: AlphaMode::Blend, fog_enabled: false, ..default() })),
        glow: mats.add(StandardMaterial { base_color: Color::linear_rgba(6.0, 0.5, 0.25, 1.0), base_color_texture: Some(tex.get("flash")), alpha_mode: AlphaMode::Add, unlit: true, cull_mode: None, fog_enabled: false, ..default() }),
    });
    c.spawn((Camera3d::default(), Tonemapping::AgX, Projection::from(PerspectiveProjection { near: 0.04, far: 1800.0, ..default() }), Transform::default(), DistanceFog::default(), SpatialListener::new(0.24)));
    c.spawn((PointLight { color: Color::srgb(1.0, 0.75, 0.4), intensity: 0.0, range: 14.0, ..default() }, FlashLight(0.0), Transform::default()));
}

/// 모델이 다 읽히면 이름으로 뼈를 찾아 잇는다
pub fn bind_bones(mut c: Commands, sk: Res<Skel>, mut q: Query<(Entity, &mut Body)>, kids: Query<&Children>, names: Query<&Name>, meshes: Query<(), With<Mesh3d>>) {
    for (e, mut b) in &mut q {
        if !b.bones.is_empty() {
            continue;
        }
        let all: Vec<Entity> = kids.iter_descendants(e).collect();
        let mut v = vec![None; sk.names.len()];
        for &k in &all {
            if let Ok(n) = names.get(k)
                && let Some(&i) = sk.id.get(&clean(n.as_str()))
            {
                v[i] = Some(k);
            }
            if meshes.contains(k) {
                c.entity(k).insert(NoFrustumCulling);
            }
        }
        if v[sk.id["Hips"]].is_some() {
            b.bones = v;
        }
    }
}
/// 눈앞의 총과 바닥의 작은 물건은 그림자를 드리우지 않는다
pub fn shades(mut c: Commands, new: Query<Entity, Added<Mesh3d>>, up: Query<&ChildOf>, vm: Query<(), With<Vm>>, flat: Query<(), With<Flat>>) {
    for e in &new {
        for a in up.iter_ancestors(e) {
            if vm.contains(a) {
                c.entity(e).insert((NotShadowCaster, NoFrustumCulling));
            } else if flat.contains(a) {
                c.entity(e).insert(NotShadowCaster);
            }
        }
    }
}

fn vis(b: bool) -> Visibility {
    if b { Visibility::Visible } else { Visibility::Hidden }
}
/// 멀리 보는 조준경은 화면 전체를 렌즈로 바꾼다
pub fn full_scope(g: &Game) -> bool {
    g.mode == Mode::Play && g.me.sk > 0.85 && g.optic().tube
}

pub fn people(time: Res<Time>, mut g: ResMut<Game>, sk: Res<Skel>, guns: Res<Guns>, a: Res<AssetServer>, mut act: ResMut<Actors>, mut c: Commands, mut bodies: Query<&mut Body>, mut alert: Query<&mut Alert>, mut tf: Query<(&mut Transform, &mut Visibility)>) {
    let g = &mut *g;
    let dt = if matches!(g.mode, Mode::Play | Mode::Dead | Mode::End | Mode::Title) { time.delta_secs().min(0.05) } else { 0.0 };
    act.who.values_mut().for_each(|a| a.seen = false);
    // 나
    let m = &g.me;
    let (s, co) = m.yaw.sin_cos();
    let title = g.mode == Mode::Title;
    let busy = m.sprint || m.rel > 0.0 || m.cast.is_some();
    let hold = match &m.nade {
        _ if title => Hold::Low,
        Some(n) => if n.hold { Hold::Wind } else { Hold::Back },
        None if m.fist > 0.0 => Hold::Punch,
        None if g.bare() => Hold::Back,
        None if busy || m.cd < -4.0 && m.k < 0.1 => Hold::Low,
        None => Hold::Aim,
    };
    let dead = matches!(g.mode, Mode::Dead);
    let pose = Pose { pos: m.p, yaw: m.yaw, pitch: if title { 0.1 } else { m.pitch }, vx: m.v.x * co - m.v.z * s, vz: m.v.x * s + m.v.z * co, stance: m.st, hold, slot: g.trig(), lean: m.lean };
    let show = title || dead || m.sk < 0.55 && m.dist > 0.55 && !g.opt.fpp;
    let mut all = vec![(0, 0, pose, g.gun().cloned(), if dead { (m.dead_t / 0.6).min(1.0) } else { 0.0 }, m.kick, false, show)];
    g.me.kick = false;
    for n in g.npcs.iter_mut().flatten() {
        all.push((n.uid, n.who, n.pose, Some(n.gun.clone()), n.fall, n.kick, n.alert || n.st == St::Drop && !title, true));
        n.kick = false;
    }
    for (uid, who, pose, gun, fall, kick, hot, show) in all {
        let o = act.who.entry(uid).or_insert_with(|| {
            let mut e = c.spawn((WorldAssetRoot(model(&a, &format!("p{who}"))), Transform::from_translation(pose.pos), Visibility::Hidden, Body::new(&sk, who, Grip::default(), uid as f32 * 0.31)));
            if uid > 0 {
                e.insert(Alert(hot));
            }
            Actor { root: e.id(), gun: None, mz: Vec3::NEG_Z, seen: true }
        });
        o.seen = true;
        let Ok(mut b) = bodies.get_mut(o.root) else { continue };
        let look = gun.as_ref().map(|g| g.look());
        if o.gun.as_ref().map(|g| &g.1) != look.as_ref() {
            if let Some((e, _)) = o.gun.take() {
                c.entity(e).despawn();
            }
            b.grip = gun.as_ref().map(|g| guns.one[g.id].grip.clone()).unwrap_or_default();
            if let Some(g) = &gun {
                o.gun = Some((guns.put(&mut c, &a, g), look.unwrap()));
                o.mz = guns.one[g.id].mz;
            }
        }
        if let Ok(mut q) = alert.get_mut(o.root) {
            q.set_if_neq(Alert(hot));
        }
        if kick {
            b.kick = 1.0;
        }
        b.fall = fall;
        b.update(&sk, dt, &pose);
        let show = show && !b.bones.is_empty();
        if let Ok((mut t, mut v)) = tf.get_mut(o.root) {
            *t = b.root;
            v.set_if_neq(vis(show));
        }
        for (i, k) in b.bones.iter().enumerate() {
            if let Some(k) = k
                && let Ok((mut t, _)) = tf.get_mut(*k)
            {
                *t = b.local[i];
            }
        }
        if let Some((e, _)) = &o.gun
            && let Ok((mut t, mut v)) = tf.get_mut(*e)
        {
            *t = b.gun;
            v.set_if_neq(vis(show && b.gun_shown));
        }
    }
    act.who.retain(|_, a| {
        if !a.seen {
            c.entity(a.root).despawn();
            if let Some((e, _)) = &a.gun {
                c.entity(*e).despawn();
            }
        }
        a.seen
    });
}

/// 물건, 상자, 낙하산, 신호탄처럼 자리만 옮기면 되는 것들
pub fn things(g: Res<Game>, sk: Res<Skel>, guns: Res<Guns>, fx: Res<FxKit>, kit: Res<Kit>, a: Res<AssetServer>, mut act: ResMut<Actors>, mut c: Commands, bodies: Query<&Body>, mut tf: Query<(&mut Transform, &mut Visibility)>) {
    let act = &mut *act;
    act.things.values_mut().for_each(|t| t.1 = false);
    let cam = g.me.cam;
    let mut put = |c: &mut Commands, k: K, uid: u32, t: Transform, show: bool, make: &dyn Fn(&mut Commands) -> Entity| {
        let o = act.things.entry((k, uid)).or_insert_with(|| (make(c), true));
        o.1 = true;
        if let Ok((mut q, mut v)) = tf.get_mut(o.0) {
            q.set_if_neq(t);
            v.set_if_neq(vis(show));
        } else {
            c.entity(o.0).insert((t, vis(show)));
        }
    };
    let at = |p: Vec3, yaw: f32| Transform::from_translation(p).with_rotation(Quat::from_rotation_y(yaw));
    let flare = |c: &mut Commands| {
        c.spawn((Transform::default(), Visibility::default(), Flat))
            .with_children(|p| {
                p.spawn((Mesh3d(guns.stick.clone()), MeshMaterial3d(guns.red.clone())));
                for r in [0.0, 1.57] {
                    p.spawn((Mesh3d(fx.quad.clone()), MeshMaterial3d(fx.glow.clone()), Transform::from_xyz(0.0, 0.0, -0.14).with_rotation(Quat::from_rotation_y(r)).with_scale(Vec3::splat(0.9))));
                }
            })
            .id()
    };
    let far = if g.me.sk > 0.5 { 160.0 } else { 70.0 };
    for i in &g.items {
        put(&mut c, K::Item, i.uid, at(i.p + Vec3::Y * 0.02, i.yaw), i.p.distance(cam.translation) < far, &|c| guns.item(c, &a, i.id, i.gun.as_ref()));
    }
    for i in &g.crates {
        put(&mut c, K::Crate, i.uid, at(i.p, i.yaw), true, &|c| c.spawn(WorldAssetRoot(model(&a, "milbox"))).id());
    }
    for n in &g.notes {
        put(&mut c, K::Note, n.uid, at(n.p, 0.0), true, &|c| c.spawn(WorldAssetRoot(model(&a, "milbox"))).id());
        put(&mut c, K::Page, n.uid, at(n.p + Vec3::Y * 0.47, 0.4), !n.got, &|c| c.spawn((Mesh3d(guns.page.0.clone()), MeshMaterial3d(guns.page.1.clone()))).id());
    }
    for n in g.folk() {
        if let Some(k) = n.chute {
            let t = Transform { translation: n.p, rotation: Quat::from_rotation_z((g.tm + n.p.x).sin() * 0.06), scale: Vec3::splat(k.max(0.01)) };
            put(&mut c, K::Chute, n.uid, t, true, &|c| {
                c.spawn((Transform::default(), Visibility::default()))
                    .with_children(|p| {
                        // 천의 중심은 줄 위에 있다. 구울 때 자리까지 넣어 두었다
                        add(p, &kit.chute);
                    })
                    .id()
            });
        }
        if n.torch
            && let Some(o) = act.who.get(&n.uid)
            && let Ok(b) = bodies.get(o.root)
        {
            put(&mut c, K::Torch, n.uid, Transform::from_translation(b.hand(&sk) + Vec3::Y * 0.12).with_rotation(Quat::from_rotation_x(1.57)), true, &flare);
        }
    }
    for f in &g.flares {
        put(&mut c, K::Flare, f.uid, Transform::from_translation(f.p).with_rotation(Quat::from_rotation_x(f.t.min(1.5) * 13.0)), true, &flare);
    }
    let nade = |c: &mut Commands| c.spawn(WorldAssetRoot(model(&a, "nade"))).id();
    for n in &g.nades {
        put(&mut c, K::Nade, n.uid, Transform::from_translation(n.p).with_rotation(Quat::from_rotation_x(n.spin)), true, &nade);
    }
    if g.me.nade.is_some()
        && let Some(o) = act.who.get(&0)
        && let Ok(b) = bodies.get(o.root)
    {
        let t = if g.opt.fpp { cam * Transform::from_xyz(0.16, -0.14, -0.42) } else { Transform::from_translation(b.hand(&sk) - Vec3::Y * 0.05) };
        put(&mut c, K::Nade, 0, t, g.mode == Mode::Play, &nade);
        for (i, p) in g.nade_arc().into_iter().enumerate().skip(1).step_by(2) {
            let s = 1.0 + p.distance(cam.translation) * 0.06;
            put(&mut c, K::Dot, i as u32, Transform::from_translation(p).with_scale(Vec3::splat(s)), g.mode == Mode::Play, &|c| c.spawn((Mesh3d(guns.dot.0.clone()), MeshMaterial3d(guns.dot.1.clone()), NotShadowCaster)).id());
        }
    }
    if let Some(p) = &g.plane {
        let u = (p.t - 2.2) * 62.0;
        put(&mut c, K::Plane, 0, at(Vec3::new(p.x - p.a.sin() * u, 96.0, p.z - p.a.cos() * u), p.a), true, &|c| c.spawn((Transform::default(), Visibility::default())).with_children(|q| add(q, &kit.plane)).id());
    }
    for b in &g.bullets {
        let Some((s, e)) = b.seg else { continue };
        let k = 1.0 + e.distance(cam.translation) * 0.02;
        let t = Transform::from_translation((s + e) / 2.0).looking_to((e - s).normalize_or(Vec3::Z), Vec3::Y).with_scale(Vec3::new(k, k, s.distance(e)));
        put(&mut c, K::Shot, b.uid, t, true, &|c| c.spawn((Mesh3d(fx.tracer.0.clone()), MeshMaterial3d(fx.tracer.1.clone()), NotShadowCaster)).id());
    }
    act.things.retain(|_, t| {
        if !t.1 {
            c.entity(t.0).despawn();
        }
        t.1
    });
}

pub fn camera(g: Res<Game>, guns: Res<Guns>, a: Res<AssetServer>, mut act: ResMut<Actors>, mut c: Commands, mut cam: Query<(&mut Transform, &mut Projection), With<Camera3d>>, mut vm: Query<(&mut Transform, &mut Visibility), (With<Vm>, Without<Camera3d>)>) {
    let Ok((mut tr, mut pr)) = cam.single_mut() else { return };
    let m = &g.me;
    *tr = m.cam;
    if let Projection::Perspective(p) = &mut *pr {
        p.fov = m.fov.to_radians();
    }
    let look = g.gun().map(|g| g.look());
    if act.vm.as_ref().map(|v| &v.1) != look.as_ref() {
        if let Some((e, _)) = act.vm.take() {
            c.entity(e).despawn();
        }
        if let Some(o) = g.gun() {
            let e = guns.put(&mut c, &a, o);
            c.entity(e).insert(Vm);
            act.vm = Some((e, look.unwrap()));
        }
        return;
    }
    let (Some((e, _)), Some(o)) = (&act.vm, g.gun()) else { return };
    let Ok((mut t, mut v)) = vm.get_mut(*e) else { return };
    let live = !matches!(g.mode, Mode::Title | Mode::Dead | Mode::End);
    v.set_if_neq(vis(live && (m.sk > 0.5 || g.opt.fpp) && m.nade.is_none() && !g.bare() && !full_scope(&g)));
    let hip = if g.opt.fpp { 1.0 - smooth(0.0, 1.0, m.sk) } else { 0.0 };
    let dip = m.dip * hip;
    let roll = Quat::from_rotation_z(if o.trig == 1 { FRAC_PI_4 } else { 0.0 });
    let (s, eye) = guns.sight(o);
    let s = roll * s;
    let bob = if m.v.length() > 0.7 { (m.bob * 3.0).sin() * 0.0016 } else { 0.0 };
    let mut p = Vec3::new(bob - s.x, -s.y - (1.0 - m.sk) * 0.12, -s.z - eye - 0.06 + m.vk * 0.034);
    p += Vec3::new(0.13 * hip, -0.03 * hip - 0.1 * dip, -0.3 * hip - 0.12 * dip);
    *t = m.cam * Transform { translation: p, rotation: Quat::from_euler(EulerRot::XYZ, m.vk * 0.03 - dip * 0.16, dip * 0.42, 0.0) * roll, scale: Vec3::ONE };
}

pub fn effects(time: Res<Time>, g: Res<Game>, ev: Res<Ev>, fx: Res<FxKit>, tex: Res<Tex>, act: Res<Actors>, bodies: Query<&Body>, mut c: Commands, mut mats: ResMut<Assets<StandardMaterial>>, mut q: Query<(Entity, &mut Puff, &mut Transform), Without<FlashLight>>, mut light: Query<(&mut FlashLight, &mut PointLight, &mut Transform)>, mut seed: Local<u32>) {
    let dt = if matches!(g.mode, Mode::Pause | Mode::Bag) { 0.0 } else { time.delta_secs().min(0.05) };
    let cam = g.me.cam;
    if ev.0.stage {
        for (e, f, _) in &q {
            mats.remove(&f.mat);
            c.entity(e).despawn();
        }
    }
    for (e, mut f, mut t) in &mut q {
        f.t += dt;
        let k = f.t / f.life;
        if k >= 1.0 {
            mats.remove(&f.mat);
            c.entity(e).despawn();
            continue;
        }
        let g = f.g;
        f.v.y -= g * dt;
        t.translation += f.v * dt;
        f.v *= 1.0 - dt * 0.7;
        t.rotation = cam.rotation * Quat::from_rotation_z(f.spin);
        t.scale = Vec3::splat(lerp(f.r[0], f.r[1], k.sqrt()));
        if let Some(mut m) = mats.get_mut(&f.mat) {
            // 눈앞의 큰 연기는 시야를 가리지 않게 옅게 한다
            let near = if f.r[1] > 1.5 { smooth(1.0, 6.0, t.translation.distance(cam.translation)) } else { 1.0 };
            m.base_color.set_alpha(f.a * ((1.0 - k) * 1.6).min(1.0) * near);
        }
    }
    let mut room = 200usize.saturating_sub(q.iter().len());
    let mut puff = |c: &mut Commands, p: Vec3, flash: bool, col: Color, v: Vec3, life: f32, a: f32, r: [f32; 2], g: f32| {
        if room == 0 {
            return;
        }
        room -= 1;
        *seed = seed.wrapping_add(1);
        let spin = *seed as f32 * 2.4;
        let mat = mats.add(StandardMaterial { base_color: col.with_alpha(a), base_color_texture: Some(tex.get(if flash { "flash" } else { "puff" })), alpha_mode: if flash { AlphaMode::Add } else { AlphaMode::Blend }, unlit: true, cull_mode: None, fog_enabled: !flash, ..default() });
        c.spawn((Puff { v, t: 0.0, life, r, a, g, spin, mat: mat.clone() }, Mesh3d(fx.quad.clone()), MeshMaterial3d(mat), Transform { translation: p, rotation: cam.rotation, scale: Vec3::splat(r[0]) }, NotShadowCaster));
    };
    let mut spark = None;
    for f in &ev.0.fx {
        let (p, big) = match *f {
            Fx::Puff { p, v, life, a, r, c: col, g } => {
                puff(&mut c, p, false, hex(col), v, life, a, r, g);
                continue;
            }
            Fx::Flash { p, life, r } => {
                puff(&mut c, p, true, Color::linear_rgb(6.0, 3.6, 1.6), Vec3::ZERO, life, 1.0, r, 0.0);
                spark = Some(p);
                continue;
            }
            Fx::Muzzle { who, big } => {
                let Some(o) = act.who.get(&who) else { continue };
                let Ok(b) = bodies.get(o.root) else { continue };
                (b.gun * o.mz, big)
            }
            Fx::MuzzleAt { p, big } => (p, big),
        };
        puff(&mut c, p, true, Color::linear_rgb(6.0, 3.6, 1.6), Vec3::ZERO, 0.05, 1.0, if big { [0.75, 0.9] } else { [0.42, 0.5] }, 0.0);
        if g.me.sk < 0.85 || p.distance(cam.translation) > 3.0 {
            puff(&mut c, p, false, hex(0xbbbbbb), Vec3::Y * 0.4, 0.5, 0.16, [0.1, 0.7], 0.0);
        }
        spark = Some(p);
    }
    let Ok((mut l, mut p, mut t)) = light.single_mut() else { return };
    if let Some(s) = spark {
        l.0 = 1.0;
        t.translation = s;
    }
    p.intensity = l.0 * 120_000.0;
    l.0 = (l.0 - dt * 22.0).max(0.0);
}

/// 소리: 거리만큼 늦고 작게, 방향에 맞춰 좌우로
#[derive(Resource, Default)]
pub struct Sounds {
    h: HashMap<&'static str, Handle<AudioSource>>,
    wait: Vec<(f32, Snd)>,
}
#[derive(Component)]
pub struct Wind;
pub fn load_sounds(mut c: Commands, a: Res<AssetServer>, mut s: ResMut<Sounds>) {
    for n in ["ar", "ak", "smg", "sr", "hush", "ar_far", "ak_far", "smg_far", "sr_far", "bolt", "crack", "boom", "spot", "flare", "plane", "pick", "hit", "head", "reload", "swap", "step", "stepw", "tick", "money", "thud"] {
        s.h.insert(n, a.load(format!("sounds/{n}.wav")));
    }
    c.spawn((Wind, AudioPlayer::new(a.load("sounds/wind.wav")), PlaybackSettings::LOOP.with_volume(Volume::Linear(0.5))));
}
pub fn sounds(time: Res<Time>, g: Res<Game>, ev: Res<Ev>, mut s: ResMut<Sounds>, mut c: Commands, mut wind: Query<&mut AudioSink, With<Wind>>, live: Query<(), (With<AudioPlayer>, Without<Wind>)>) {
    if let Ok(mut w) = wind.single_mut() {
        if g.opt.sound == w.is_muted() {
            w.toggle_mute();
        }
    }
    let dt = time.delta_secs();
    s.wait.iter_mut().for_each(|w| w.0 -= dt);
    s.wait.extend(ev.0.snd.iter().map(|q| (q.d / 340.0, q.clone())));
    let (now, later): (Vec<_>, Vec<_>) = std::mem::take(&mut s.wait).into_iter().partition(|w| w.0 <= 0.0);
    s.wait = later;
    if !g.opt.sound {
        return;
    }
    let mut room = 40usize.saturating_sub(live.iter().len());
    for (_, q) in now {
        let v = q.v / (1.0 + q.d / 34.0);
        if v < 0.01 || room == 0 {
            continue;
        }
        room -= 1;
        let n = match q.n {
            "hurt" => "thud",
            "ar" if q.d > 60.0 => "ar_far",
            "ak" if q.d > 60.0 => "ak_far",
            "smg" if q.d > 60.0 => "smg_far",
            "sr" if q.d > 60.0 => "sr_far",
            n => n,
        };
        let Some(h) = s.h.get(n) else {
            warn!("소리 없음: {n}");
            continue;
        };
        let set = PlaybackSettings::DESPAWN.with_volume(Volume::Linear(v));
        if q.pan == 0.0 {
            c.spawn((AudioPlayer::new(h.clone()), set));
        } else {
            let side = g.me.cam.rotation * Vec3::new(q.pan, 0.0, -(1.0 - q.pan * q.pan).max(0.0).sqrt()) * 0.8;
            c.spawn((AudioPlayer::new(h.clone()), set.with_spatial(true).with_spatial_scale(SpatialScale::new(1.0)), Transform::from_translation(g.me.cam.translation + side)));
        }
    }
}
