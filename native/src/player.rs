//! 나: 이동, 조준, 두 방아쇠, 탄도, 카메라. 수치는 웹 버전과 같다.
use crate::{
    Mode, Sfx,
    body::{Body, Hold, Pose, Skel, clean, lerp, smooth},
    hud::Hud,
    scene::{Mutant, Tex, load_guns, read},
    world::{Blob, Land, ray_sphere},
};
use bevy::{
    camera::visibility::NoFrustumCulling,
    core_pipeline::tonemapping::Tonemapping,
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    light::NotShadowCaster,
    prelude::*,
};

pub struct Fire {
    pub name: &'static str,
    pub dmg: f32,
    pub head: f32,
    pub v: f32,
    rpm: f32,
    rv: f32,
    rh: f32,
    hip: f32,
    snd: &'static str,
}
/// 총열과 탄창은 하나, 방아쇠는 둘
pub const FIRE: [Fire; 2] = [
    Fire { name: "뮤턴트 AR", dmg: 46.0, head: 2.3, v: 780.0, rpm: 620.0, rv: 0.019, rh: 0.0095, hip: 0.022, snd: "ar" },
    Fire { name: "뮤턴트 SR", dmg: 80.0, head: 2.6, v: 850.0, rpm: 50.0, rv: 0.09, rh: 0.015, hip: 0.05, snd: "sr" },
];
const MAG: u32 = 30;
const RELOAD: f32 = 2.3;
const SCOPE: [f32; 2] = [1.25, 4.0];
const SORRY: [&str; 9] = ["미안하다.", "…미안하다.", "미안. 정말로.", "미안하다, 진짜.", "미안하다.", "왜 자꾸 미안하지.", "미안하다.", "몇 번째 미안하다는 거지.", "…미안."];
const NAMES: [&str; 6] = ["배낭 멘 사람", "모자 쓴 사람", "처음 보는 사람", "길 잃은 사람", "잠 덜 깬 사람", "이름 모를 사람"];

struct Vault {
    t: f32,
    from: Vec3,
    top: f32,
    dir: Vec3,
}
#[derive(Resource)]
pub struct Me {
    pub p: Vec3,
    pub v: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub trig: usize,
    pub mag: u32,
    pub ammo: u32,
    pub money: u32,
    pub kills: usize,
    pub stance: u8,
    pub semi: bool,
    pub fpp: bool,
    pub holster: bool,
    pub walk: bool,
    pub zero: f32,
    pub sens: f32,
    pub scoped: bool,
    pub sk: f32,
    pub rel: f32,
    pub sprint: bool,
    pub spread: f32,
    run: bool,
    ground: bool,
    vault: Option<Vault>,
    h: f32,
    k: f32,
    lean: f32,
    free: Vec2,
    looking: bool,
    kv: f32,
    kh: f32,
    rec: f32,
    cd: f32,
    held: bool,
    shots: u32,
    breath: f32,
    hold: bool,
    sway: Vec2,
    unscope: f32,
    dist: f32,
    bob: f32,
    foot: f32,
    vk: f32,
    dip: f32,
    fov: f32,
    seed: u32,
    kick: bool,
    vm: Entity,
    pub cam: Transform,
}
impl Me {
    fn r(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / 16777216.0
    }
    pub fn hud_scope(&self) -> bool {
        self.trig == 1 && self.sk > 0.85
    }
    fn mag_level(&self) -> f32 {
        SCOPE[self.trig]
    }
}
pub fn fwd(yaw: f32, pitch: f32) -> Vec3 {
    Vec3::new(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos())
}

/// 몸의 주인. 0은 나
#[derive(Component)]
pub struct Mine;
#[derive(Component)]
pub struct GunOf(pub Entity);
#[derive(Component)]
pub struct Person {
    pub p: Vec3,
    pub yaw: f32,
    pub hp: f32,
    pub name: &'static str,
    dead: f32,
    home: Vec3,
    walk: f32,
    v: f32,
}
#[derive(Component)]
pub struct Bullet {
    p: Vec3,
    v: Vec3,
    from: Vec3,
    trig: usize,
    t: f32,
    done: bool,
}
#[derive(Component)]
pub struct Puff {
    v: Vec3,
    t: f32,
    life: f32,
    r0: f32,
    r1: f32,
    a: f32,
    g: f32,
    spin: f32,
    mat: Handle<StandardMaterial>,
}
#[derive(Component)]
pub struct FlashLight(f32);
#[derive(Resource)]
pub struct Fx {
    quad: Handle<Mesh>,
    tracer: (Handle<Mesh>, Handle<StandardMaterial>),
    puff: Handle<Image>,
    flash: Handle<Image>,
}

pub fn setup(mut c: Commands, assets: Res<AssetServer>, land: Res<Land>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>, mut tex: ResMut<Tex>) {
    let sk = Skel::load(&read("world/people.json"), &Blob(read("world/people.bin")));
    let gun = load_guns(&mut meshes, &mut mats);
    let person = |c: &mut Commands, who: usize, phase: f32| {
        let e = c.spawn((WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(format!("models/p{who}.glb")))), Transform::default(), Visibility::default(), Body::new(&sk, who, gun.grip.clone(), phase))).id();
        let g = gun.spawn(c, true);
        c.entity(g).insert(GunOf(e));
        e
    };
    let me = person(&mut c, 0, 0.0);
    c.entity(me).insert(Mine);
    let s = land.start;
    let yaw = (s.x - land.goal.x).atan2(s.z - land.goal.z);
    // 거리별로 사람을 세운다. 숲이나 집에 가리지 않는 자리를 고른다
    let eye = s + Vec3::Y * 1.6;
    let mut n = 0;
    for d in [22.0f32, 45.0, 70.0, 100.0, 130.0, 160.0, 200.0] {
        let spot = (0..160).map(|k| yaw + (k as f32 / 2.0).ceil() * 0.022 * if k % 2 == 0 { 1.0 } else { -1.0 } + n as f32 * 0.07 - 0.2).find_map(|a| {
            let (x, z) = (s.x - a.sin() * d, s.z - a.cos() * d);
            let mut q = Vec3::new(x, land.height(x, z), z);
            let o = q;
            land.push(&mut q, 0.6, 1.7);
            (q == o && q.y > 2.6 && land.sees(eye, q + Vec3::Y * 1.4)).then_some(q)
        });
        let Some(p) = spot else { continue };
        let e = person(&mut c, n % 7 + 1, n as f32 * 0.31);
        c.entity(e).insert(Person { p, yaw: (p.x - s.x).atan2(p.z - s.z) + std::f32::consts::PI, hp: 100.0, name: NAMES[n % 6], dead: -1.0, home: p, walk: 0.0, v: 0.0 });
        n += 1;
    }
    let vm = gun.spawn(&mut c, false);
    c.spawn((Camera3d::default(), Tonemapping::AgX, if crate::selftest::cheap() { Msaa::Off } else { Msaa::Sample4 }, Projection::from(PerspectiveProjection { near: 0.04, far: 1800.0, ..default() }), Transform::default(), DistanceFog { color: Color::srgb_u8(0xb9, 0xa9, 0xa4), directional_light_color: Color::srgba(1.0, 0.8, 0.62, 0.35), directional_light_exponent: 14.0, falloff: FogFalloff::ExponentialSquared { density: 0.0021 } }));
    c.spawn((PointLight { color: Color::srgb(1.0, 0.75, 0.4), intensity: 0.0, range: 14.0, ..default() }, FlashLight(0.0), Transform::default()));
    c.insert_resource(Fx {
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        tracer: (meshes.add(Cuboid::new(0.025, 0.025, 1.0)), mats.add(StandardMaterial { base_color: Color::linear_rgba(3.0, 2.2, 1.0, 0.75), unlit: true, alpha_mode: AlphaMode::Blend, fog_enabled: false, ..default() })),
        puff: tex.get(&assets, "puff"),
        flash: tex.get(&assets, "flash"),
    });
    c.insert_resource(sk);
    c.insert_resource(gun);
    c.insert_resource(Me {
        p: s, v: Vec3::ZERO, yaw, pitch: 0.0, trig: 0, mag: MAG, ammo: 120, money: 0, kills: 0, stance: 0, semi: false, fpp: false, holster: false, walk: false, zero: 100.0, sens: 1.0, scoped: false, sk: 0.0, rel: 0.0,
        sprint: false, spread: 0.0, run: false, ground: true, vault: None, h: 1.62, k: 0.0, lean: 0.0, free: Vec2::ZERO, looking: false, kv: 0.0, kh: 0.0, rec: 0.0, cd: 0.0, held: false, shots: 0, breath: 1.0, hold: false,
        sway: Vec2::ZERO, unscope: 0.0, dist: 3.0, bob: 0.0, foot: 0.0, vk: 0.0, dip: 0.0, fov: 72.0, seed: 0x9e3779b9, kick: false, vm, cam: Transform::default(),
    });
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

pub fn control(time: Res<Time>, key: Res<ButtonInput<KeyCode>>, mb: Res<ButtonInput<MouseButton>>, mm: Res<AccumulatedMouseMotion>, wheel: Res<AccumulatedMouseScroll>, land: Res<Land>, gun: Res<Mutant>, people: Query<&Person>, fx: Res<Fx>, mut mats: ResMut<Assets<StandardMaterial>>, mut me: ResMut<Me>, mut hud: ResMut<Hud>, mut sfx: ResMut<Sfx>, mut c: Commands, mut rmb: Local<f32>) {
    use KeyCode::*;
    let dt = time.delta_secs().min(0.05);
    let m = &mut *me;
    let alt = key.any_pressed([AltLeft, AltRight]);
    let shift = key.any_pressed([ShiftLeft, ShiftRight]);
    // 시점
    let z = 1.0 / m.mag_level().max(1.0) * 0.8;
    let d = mm.delta * 0.0022 * m.sens * lerp(if m.k > 0.5 { 0.7 } else { 1.0 }, z, m.sk);
    if m.looking {
        m.free.x = (m.free.x - d.x).clamp(-2.5, 2.5);
        m.free.y = (m.free.y - d.y).clamp(-1.2 - m.pitch, 1.2 - m.pitch);
    } else {
        m.yaw -= d.x;
        m.pitch = (m.pitch - d.y).clamp(-1.25, 1.3);
    }
    // 우클릭: 짧게 누르면 조준경, 길게 누르면 어깨 조준. Alt+우클릭은 두 조준경 전환
    let mut aim = false;
    if mb.just_pressed(MouseButton::Right) {
        if alt {
            if !m.holster {
                m.trig ^= 1;
                m.cd = m.cd.max(0.3);
                sfx.play("swap", 0.7);
                hud.say(if m.trig == 1 { "뒤 방아쇠: SR" } else { "앞 방아쇠: AR" }, 1.1);
                if m.scoped {
                    m.sk = 0.3;
                }
            }
            *rmb = -1.0;
        } else if m.scoped {
            m.scoped = false;
            *rmb = -1.0;
        } else {
            *rmb = 0.0;
        }
    }
    if mb.pressed(MouseButton::Right) && *rmb >= 0.0 {
        *rmb += dt;
        aim = *rmb > 0.18;
    }
    if mb.just_released(MouseButton::Right) && *rmb >= 0.0 && *rmb <= 0.18 && !m.holster && m.rel <= 0.0 {
        m.scoped = true;
    }
    // 단발 키
    if key.just_pressed(KeyB) {
        if m.trig == 1 {
            hud.say("뒤 방아쇠는 단발 전용", 1.2);
        } else {
            m.semi = !m.semi;
            hud.say(if m.semi { "단발" } else { "연사" }, 1.0);
        }
        sfx.play("tick", 0.6);
    }
    if key.just_pressed(KeyV) {
        m.fpp = !m.fpp;
    }
    if key.just_pressed(KeyX) {
        m.holster = !m.holster;
        m.scoped = false;
        m.rel = 0.0;
        m.cd = 0.35;
        sfx.play("swap", 0.6);
    }
    if key.just_pressed(Digit1) && m.holster {
        m.holster = false;
        m.cd = 0.35;
        sfx.play("swap", 0.6);
    }
    for (k, s) in [(KeyC, 1), (KeyZ, 2)] {
        if key.just_pressed(k) && m.vault.is_none() {
            m.stance = if m.stance == s { 0 } else { s };
        }
    }
    if key.just_pressed(Equal) {
        m.run = !m.run;
    }
    m.walk = key.any_pressed([ControlLeft, ControlRight]);
    let mut dz = 0.0;
    if key.just_pressed(PageUp) {
        dz += 100.0;
    }
    if key.just_pressed(PageDown) {
        dz -= 100.0;
    }
    if m.trig == 1 && m.sk > 0.5 {
        dz += wheel.delta.y.signum() * if wheel.delta.y != 0.0 { 100.0 } else { 0.0 };
        if dz != 0.0 {
            m.zero = (m.zero + dz).clamp(100.0, 500.0);
            hud.say(format!("영점 {:.0}m", m.zero), 1.0);
            sfx.play("tick", 0.5);
        }
    }
    if key.just_pressed(KeyR) {
        reload(m, &mut sfx);
    }
    // 이동
    let on = |k: [KeyCode; 2]| key.any_pressed(k) as i32 as f32;
    let (mut x, mut z) = (on([KeyD, ArrowRight]) - on([KeyA, ArrowLeft]), on([KeyS, ArrowDown]) - on([KeyW, ArrowUp]));
    if m.run {
        if z != 0.0 { m.run = false } else { z = -1.0 }
    }
    if m.vault.is_some() {
        (x, z) = (0.0, 0.0);
    }
    let l = x.hypot(z);
    if l > 1.0 {
        x /= l;
        z /= l;
    }
    m.looking = alt && !m.scoped && !aim;
    if !m.looking {
        m.free *= (-dt * 14.0).exp();
    }
    m.unscope -= dt;
    let scope = m.scoped && !m.holster && m.vault.is_none() && m.rel <= 0.0 && m.unscope <= 0.0;
    let aiming = (aim && !m.holster) || scope;
    let fire = mb.pressed(MouseButton::Left);
    m.sprint = shift && z < -0.3 && !aiming && m.stance == 0 && !fire;
    let mut sp = match m.stance {
        2 => 1.1,
        1 => 2.7,
        _ if m.sprint => 6.6,
        _ if aiming => 2.4,
        _ if m.walk => 1.7,
        _ => 4.4,
    };
    if m.sprint && m.holster {
        sp *= 1.06;
    }
    if z > 0.3 {
        sp *= 0.8;
    }
    let (s, co) = m.yaw.sin_cos();
    let k = 1.0 - (-dt * if m.ground { 10.0 } else { 2.0 }).exp();
    m.v.x = lerp(m.v.x, (x * co + z * s) * sp, k);
    m.v.z = lerp(m.v.z, (-x * s + z * co) * sp, k);
    if key.just_pressed(Space) && m.ground && m.vault.is_none() {
        if m.stance == 2 {
            m.stance = 0;
        } else if let Some(v) = vault(&land, m.p, m.yaw) {
            m.vault = Some(v);
            m.scoped = false;
        } else {
            m.v.y = 5.2;
            m.ground = false;
            m.stance = 0;
        }
    }
    if let Some(v) = &mut m.vault {
        v.t += dt * 1.9;
        let q = v.t.min(1.0);
        m.p = v.from + v.dir * smooth(0.35, 1.0, q) * 1.05;
        m.p.y = lerp(v.from.y, v.top + 0.02, smooth(0.0, 0.6, q));
        m.v = Vec3::ZERO;
        if q >= 1.0 {
            m.vault = None;
            m.stance = 1;
            m.ground = true;
        }
    } else {
        m.v.y -= 15.0 * dt;
        m.p += m.v * dt;
        land.push(&mut m.p, 0.32, if m.stance > 0 { 1.1 } else { 1.7 });
        let (g, wood) = land.ground(m.p.x, m.p.z, m.p.y + 0.1);
        if m.p.y <= g || (m.ground && m.p.y - g < 0.4 && m.v.y <= 0.0) {
            if !m.ground && m.v.y < -4.0 {
                sfx.play("thud", 0.3);
            }
            m.p.y = g;
            m.v.y = 0.0;
            m.ground = true;
        } else {
            m.ground = false;
        }
        let vs = m.v.x.hypot(m.v.z);
        if m.ground && vs > 0.6 {
            m.bob += vs * dt;
            m.foot += vs * dt;
            if m.foot > if m.sprint { 1.7 } else { 0.95 } {
                m.foot = 0.0;
                sfx.play(if wood { "stepw" } else { "step" }, if m.stance > 0 || m.walk { 0.2 } else if m.sprint { 0.9 } else { 0.55 });
            }
        }
    }
    let e = |r: f32| 1.0 - (-dt * r).exp();
    m.h = lerp(m.h, [1.62, 1.12, 0.42][m.stance as usize], e(9.0));
    m.k = lerp(m.k, aiming as u8 as f32, e(14.0));
    m.sk = (m.sk + if scope { dt / 0.2 } else { -dt / 0.13 }).clamp(0.0, 1.0);
    m.lean = lerp(m.lean, key.pressed(KeyE) as i32 as f32 - key.pressed(KeyQ) as i32 as f32, e(10.0));
    // 반동: 튀고 나서 일부만 돌아온다
    let (kv, kh) = (m.kv * (dt * 22.0).min(1.0), m.kh * (dt * 22.0).min(1.0));
    m.kv -= kv;
    m.kh -= kh;
    m.pitch = (m.pitch + kv).min(1.3);
    m.yaw += kh;
    m.rec += kv;
    if m.cd < -0.05 && m.rec > 0.0 {
        let q = m.rec.min(m.rec * dt * 6.0);
        m.pitch -= q * 0.55;
        m.rec -= q;
    }
    if m.cd < -0.3 {
        m.shots = 0;
    }
    m.hold = shift && m.sk > 0.5 && m.breath > 0.0;
    m.breath = (m.breath + if m.hold { -dt / 5.0 } else { dt / 7.0 }).clamp(0.0, 1.0);
    let sw = if m.sk > 0.5 { [1.0, 0.55, 0.25][m.stance as usize] * if m.hold { 0.12 } else { 1.0 } * 0.0019 } else { 0.0 };
    let t = time.elapsed_secs();
    m.sway = Vec2::new((t * 1.1).cos() * 1.2, (t * 1.7).sin()) * sw;
    m.cd -= dt;
    m.vk = lerp(m.vk, 0.0, e(13.0));
    m.dip = lerp(m.dip, (m.sprint || m.rel > 0.0) as u8 as f32, e(10.0));
    m.spread = (m.spread - dt * 0.05).max((l.min(1.0) * 0.009 + if m.ground { 0.0 } else { 0.03 }).min(0.03));
    if m.rel > 0.0 {
        m.rel -= dt;
        if m.rel <= 0.0 {
            let n = (MAG - m.mag).min(m.ammo);
            m.mag += n;
            m.ammo -= n;
        }
    }
    // 사격
    if !fire {
        m.held = false;
    }
    if fire && !m.holster && m.cd <= 0.0 && m.rel <= 0.0 && !(m.held && (m.trig == 1 || m.semi)) {
        m.held = true;
        if m.mag == 0 {
            m.cd = 0.3;
            sfx.play("tick", 0.7);
            reload(m, &mut sfx);
            return;
        }
        shoot(m, &land, &gun, &people, &fx, &mut mats, &mut sfx, &mut c);
    }
}
fn reload(m: &mut Me, sfx: &mut Sfx) {
    if m.rel <= 0.0 && m.mag < MAG && m.ammo > 0 && !m.holster {
        m.rel = RELOAD;
        m.scoped = false;
        sfx.play("reload", 0.8);
    }
}
fn vault(land: &Land, p: Vec3, yaw: f32) -> Option<Vault> {
    let dir = fwd(yaw, 0.0);
    let a = p + dir * 0.75;
    let near = |m: f32| move |b: &&crate::world::Solid| !b.tree && a.x > b.a[0] - m && a.x < b.b[0] + m && a.z > b.a[2] - m && a.z < b.b[2] + m;
    let top = land.near(a.x, a.z).filter(near(0.15)).map(|b| b.b[1]).filter(|t| *t > p.y + 0.4 && *t < p.y + 1.75).fold(0.0, f32::max);
    if top == 0.0 || land.near(a.x, a.z).filter(near(0.0)).any(|b| b.a[1] < top + 0.9 && b.b[1] > top + 0.2) {
        return None;
    }
    Some(Vault { t: 0.0, from: p, top, dir })
}

fn shoot(m: &mut Me, land: &Land, gun: &Mutant, people: &Query<&Person>, fx: &Fx, mats: &mut Assets<StandardMaterial>, sfx: &mut Sfx, c: &mut Commands) {
    let w = &FIRE[m.trig];
    let ads = m.sk > 0.6;
    m.mag -= 1;
    m.cd = 60.0 / w.rpm;
    m.vk = 1.0;
    m.kick = true;
    let stab = [1.0, 0.8, 0.6][m.stance as usize];
    let sp = if ads { 0.0008 } else { (w.hip * if m.k > 0.6 { 0.45 } else { 1.0 } + m.spread) * stab };
    let (a, b) = (m.r() - 0.5, m.r() - 0.5);
    let mut d = fwd(m.yaw + a * sp * 2.0 + m.sway.x, m.pitch + b * sp * 2.0 + m.sway.y);
    let head = m.p + Vec3::Y * (m.h - 0.12);
    let mut o = m.cam.translation;
    if !ads && !m.fpp {
        if m.free.length() < 0.02 {
            // 3인칭: 화면 가운데가 가리키는 곳으로 몸에서 쏜다
            let q = o + d * m.dist;
            let mut t = land.ray(q, d, 300.0) + m.dist;
            for n in people {
                if let Some((h, _)) = hit(n, o, d, t)
                    && h > m.dist
                {
                    t = h;
                }
            }
            d = (o + d * t - head).normalize();
        }
        o = head;
    }
    let right = Vec3::new(m.yaw.cos(), 0.0, -m.yaw.sin());
    let mz = if ads { m.cam.translation + d * 1.1 - Vec3::Y * 0.09 } else if m.fpp { o + d + right * 0.14 - Vec3::Y * 0.12 } else { o + d * (0.35 - gun.muzzle.z).min(1.1) + right * 0.12 };
    d.y += 9.8 * if m.trig == 1 { m.zero } else { 100.0 } / (2.0 * w.v * w.v);
    d = d.normalize();
    c.spawn((Bullet { p: o, v: d * w.v, from: o, trig: m.trig, t: 0.0, done: false }, Mesh3d(fx.tracer.0.clone()), MeshMaterial3d(fx.tracer.1.clone()), Transform::default(), Visibility::Hidden, NotShadowCaster));
    let r = m.r();
    puff(c, fx, mats, mz, true, Color::linear_rgba(6.0, 3.6, 1.6, 1.0), Vec3::ZERO, [0.05, 0.3 + r * 0.25, 0.5, 1.0, 0.0], r * 6.0);
    if m.sk < 0.85 {
        puff(c, fx, mats, mz + d * 0.2, false, Color::srgba(0.75, 0.73, 0.7, 1.0), d * 1.5 + Vec3::Y * 0.4, [0.5, 0.1, 0.7, 0.22, 0.0], r * 5.0);
    }
    c.spawn(Spark(mz));
    sfx.play(w.snd, 0.8);
    let rs = stab * if m.k > 0.5 { 0.9 } else { 1.1 } * if m.trig == 1 { 1.0 } else { 0.75 + (m.shots as f32 / 7.0).min(1.0) * 0.4 };
    m.kv += w.rv * rs;
    let q = m.r() - 0.5;
    m.kh += ((m.shots as f32 * 0.38 + 1.0).sin() * 0.8 + q * 1.3) * w.rh * rs;
    m.shots += 1;
    m.spread = (m.spread + 0.006).min(0.05);
    if m.trig == 1 {
        m.unscope = 0.28;
    }
}
#[derive(Component)]
pub struct Spark(Vec3);

/// 시간, 처음 크기, 끝 크기, 진하기, 낙하
fn puff(c: &mut Commands, fx: &Fx, mats: &mut Assets<StandardMaterial>, p: Vec3, flash: bool, col: Color, v: Vec3, [life, r0, r1, a, g]: [f32; 5], spin: f32) {
    let mat = mats.add(StandardMaterial { base_color: col, base_color_texture: Some(if flash { fx.flash.clone() } else { fx.puff.clone() }), alpha_mode: if flash { AlphaMode::Add } else { AlphaMode::Blend }, unlit: true, cull_mode: None, fog_enabled: !flash, ..default() });
    c.spawn((Puff { v, t: 0.0, life, r0, r1, a, g, spin, mat: mat.clone() }, Mesh3d(fx.quad.clone()), MeshMaterial3d(mat), Transform::from_translation(p).with_scale(Vec3::splat(r0)), NotShadowCaster));
}

/// 맞은 거리와 머리인지 여부
fn hit(n: &Person, o: Vec3, d: Vec3, max: f32) -> Option<(f32, bool)> {
    if n.dead >= 0.0 {
        return None;
    }
    let head = ray_sphere(o, d, n.p + Vec3::Y * 1.66, 0.16);
    let (ox, oz) = (o.x - n.p.x, o.z - n.p.z);
    let (a, b, c) = (d.x * d.x + d.z * d.z, ox * d.x + oz * d.z, ox * ox + oz * oz - 0.29 * 0.29);
    let q = b * b - a * c;
    let body = (q > 0.0).then(|| (-b - q.sqrt()) / a).filter(|t| *t > 0.0 && (n.p.y..n.p.y + 1.5).contains(&(o.y + d.y * t)));
    let (t, h) = match (head, body) {
        (Some(h), Some(b)) if b < h => (b, false),
        (Some(h), _) => (h, true),
        (_, Some(b)) => (b, false),
        _ => return None,
    };
    (t <= max).then_some((t, h))
}

/// 총알은 실제로 날아가고 중력으로 떨어진다
pub fn bullets(time: Res<Time>, mode: Res<Mode>, land: Res<Land>, fx: Res<Fx>, mut mats: ResMut<Assets<StandardMaterial>>, mut q: Query<(Entity, &mut Bullet, &mut Transform, &mut Visibility)>, mut people: Query<(Entity, &mut Person)>, mut me: ResMut<Me>, mut hud: ResMut<Hud>, mut sfx: ResMut<Sfx>, mut c: Commands) {
    if *mode == Mode::Pause {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    for (e, mut b, mut tr, mut vis) in &mut q {
        if b.done {
            c.entity(e).despawn();
            continue;
        }
        let step = b.v * dt;
        let (l, o) = (step.length(), b.p);
        let d = step / l;
        let wall = land.ray(o, d, l);
        let mut t = wall;
        let mut got = None;
        for (who, n) in &people {
            if let Some((h, head)) = hit(n, o, d, t) {
                t = h;
                got = Some((who, head));
            }
        }
        let end = o + d * t;
        let near = if b.t == 0.0 { 3.0f32.min(t) } else { 0.0 };
        let len = (t - near).min(9.0);
        *vis = if len > 0.5 { Visibility::Visible } else { Visibility::Hidden };
        let k = 1.0 + end.distance(me.cam.translation) * 0.02;
        *tr = Transform::from_translation(end - d * len / 2.0).looking_to(d, Vec3::Y).with_scale(Vec3::new(k, k, len));
        if let Some((who, head)) = got
            && let Ok((_, mut n)) = people.get_mut(who)
        {
            let far = b.from.distance(end);
            let dmg = FIRE[b.trig].dmg * if head { FIRE[b.trig].head } else { 1.0 } * (1.0 - (far - 60.0).max(0.0) * 0.0012).max(0.6);
            n.hp -= dmg;
            for i in 0..3 {
                let r = me.r();
                puff(&mut c, &fx, &mut mats, end, false, Color::srgba(0.35, 0.05, 0.04, 1.0), Vec3::new(r - 0.5, 0.6, r - 0.5), [0.4, 0.05, 0.3 + i as f32 * 0.1, 0.6, 3.0], r * 6.0);
            }
            sfx.play(if head { "head" } else { "hit" }, 0.8);
            hud.hit = (0.16, head);
            if n.hp <= 0.0 {
                n.dead = 0.0;
                me.money += 100;
                me.ammo += 10;
                hud.kill(format!("{} 처치{} {far:.0}m", n.name, if head { " (헤드샷)" } else { "" }), "+100원 · 7.62 탄약 +10".into(), format!("나: \"{}\"", SORRY[me.kills % SORRY.len()]));
                me.kills += 1;
                sfx.play("money", 0.6);
            }
            b.done = true;
        } else if wall < l - 0.001 {
            let dirt = land.height(end.x, end.z) > end.y - 0.3;
            for _ in 0..4 {
                let (r, s) = (me.r(), me.r());
                puff(&mut c, &fx, &mut mats, end - d * 0.05, false, if dirt { Color::srgb_u8(0x8d, 0x7d, 0x5f) } else { Color::srgb_u8(0xc4, 0xc0, 0xb6) }, Vec3::new(r * 2.0 - 1.0, 0.8 + s, s * 2.0 - 1.0), [0.6 + r * 0.4, 0.1, 0.7, 0.55, 2.0], r * 6.0);
            }
            b.done = true;
        }
        b.p = end;
        b.v.y -= 9.8 * dt;
        b.t += dt;
        if b.t > 1.6 {
            b.done = true;
        }
    }
}

pub fn people(time: Res<Time>, land: Res<Land>, sk: Res<Skel>, me: Res<Me>, mut q: Query<(&mut Person, &mut Body)>) {
    let dt = time.delta_secs().min(0.05);
    for (mut n, mut b) in &mut q {
        if n.dead >= 0.0 {
            n.dead += dt;
            b.fall = (n.dead / 0.6).min(1.0);
            // 조금 뒤 같은 자리에서 다시 일어난다
            if n.dead > 6.0 {
                n.dead = -1.0;
                n.hp = 100.0;
                n.p = n.home;
                b.fall = 0.0;
            }
        } else {
            // 제자리 근처를 천천히 오간다
            n.walk += dt;
            let on = n.walk % 14.0;
            let to = n.home + Vec3::new((n.walk / 14.0).floor() % 2.0 * 5.0, 0.0, 0.0);
            let d = Vec3::new(to.x - n.p.x, 0.0, to.z - n.p.z);
            let goal = if on > 7.0 && d.length() > 0.3 { 1.5 } else { 0.0 };
            n.v = lerp(n.v, goal, 1.0 - (-dt * 6.0).exp());
            let want = if goal > 0.0 { (-d.x).atan2(-d.z) } else { (n.p.x - me.p.x).atan2(n.p.z - me.p.z) };
            let y = want - n.yaw;
            n.yaw += y.sin().atan2(y.cos()) * (dt * 4.0).min(1.0);
            let f = fwd(n.yaw, 0.0) * n.v * dt;
            n.p += f;
            let mut p = n.p;
            land.push(&mut p, 0.34, 1.7);
            p.y = land.ground(p.x, p.z, p.y + 0.3).0;
            n.p = p;
        }
        let pose = Pose { pos: n.p, yaw: n.yaw, pitch: 0.0, vx: 0.0, vz: -n.v, stance: 0, hold: if n.name.starts_with('배') { Hold::Low } else { Hold::Back }, slot: 0, lean: 0.0 };
        b.update(&sk, dt, &pose);
    }
}

pub fn camera(time: Res<Time>, mode: Res<Mode>, land: Res<Land>, mut me: ResMut<Me>, gun: Res<Mutant>, mut cam: Query<(&mut Transform, &mut Projection), With<Camera3d>>, mut vms: Query<(&mut Transform, &mut Visibility), Without<Camera3d>>) {
    let dt = time.delta_secs().min(0.05);
    let Ok((mut tr, mut pr)) = cam.single_mut() else { return };
    let m = &mut *me;
    let title = *mode == Mode::Title;
    let z = smooth(0.0, 1.0, m.sk);
    let q = if m.fpp && !title { 1.0 } else { z };
    let vy = m.yaw + m.free.x + if title { 2.5 + (time.elapsed_secs() * 0.15).sin() * 0.15 } else { 0.0 };
    let pit = m.pitch + m.free.y;
    let f = fwd(vy, pit);
    let side = Vec3::new(vy.cos(), 0.0, -vy.sin());
    let piv = m.p + Vec3::Y * (m.h + 0.06);
    let lx = m.lean * 0.42;
    let lx2 = lx.min(land.ray(piv, side, 1.0) - 0.15).max(0.15 - land.ray(piv, -side, 1.0));
    let head = piv + side * lx2 + Vec3::new(f.x, 0.0, f.z) * if m.stance == 2 { 0.45 } else { 0.08 };
    let mut pos = head;
    if q < 1.0 {
        let sd = (lerp(0.62, 0.48, m.k) + lx).min(land.ray(piv, side, 1.4) - 0.15);
        let mut tp = piv + Vec3::Y * lerp(0.12, 0.02, m.k) + side * sd;
        let want = if title { 2.1 } else if m.stance == 2 { 2.3 } else { lerp(2.7, 1.3, m.k) };
        let d = (land.ray(tp, -f, want + 0.25) - 0.25).max(0.25);
        m.dist = if d < m.dist { d } else { lerp(m.dist, d, 1.0 - (-dt * 9.0).exp()) };
        tp -= f * m.dist;
        tp.y = tp.y.max(land.height(tp.x, tp.z) + 0.18);
        pos = tp.lerp(head, q);
    }
    *tr = Transform::from_translation(pos).with_rotation(Quat::from_euler(EulerRot::YXZ, vy + m.sway.x, pit + m.sway.y, -m.lean * 0.06 * (1.0 - q * 0.3)));
    m.cam = *tr;
    let base = if title { 46.0 } else if m.fpp { 78.0 } else { 72.0 };
    let ads = (2.0 * (0.49f32.tan() / m.mag_level()).atan()).to_degrees() * if m.hold { 0.9 } else { 1.0 };
    let fov = lerp(lerp(base, base * if m.fpp { 0.86 } else { 0.72 }, m.k) + if m.sprint { 4.0 } else { 0.0 }, ads, z);
    m.fov = if m.sk > 0.0 { fov } else { lerp(m.fov, fov, (dt * 12.0).min(1.0)) };
    if let Projection::Perspective(p) = &mut *pr {
        p.fov = m.fov.to_radians();
    }
    // 눈앞의 총
    let Ok((mut t, mut v)) = vms.get_mut(m.vm) else { return };
    let show = (m.sk > 0.5 || m.fpp) && !m.holster && !m.hud_scope() && !title;
    *v = if show { Visibility::Visible } else { Visibility::Hidden };
    let hip = if m.fpp { 1.0 - z } else { 0.0 };
    let dip = m.dip * hip;
    let roll = Quat::from_rotation_z(gun.grip.roll[m.trig]);
    let o = roll * gun.sight[m.trig];
    let bob = if m.v.length() > 0.7 { (m.bob * 3.0).sin() * 0.0016 } else { 0.0 };
    let mut p = Vec3::new(bob - o.x, -o.y - (1.0 - m.sk) * 0.12, -o.z - gun.eye[m.trig] - 0.06 + m.vk * 0.018);
    p += Vec3::new(0.13 * hip, -0.03 * hip - 0.1 * dip, -0.3 * hip - 0.12 * dip);
    *t = *tr * Transform { translation: p, rotation: Quat::from_euler(EulerRot::XYZ, m.vk * 0.012 - dip * 0.16, dip * 0.42, 0.0) * roll, scale: Vec3::ONE };
}

pub fn pose(time: Res<Time>, mode: Res<Mode>, sk: Res<Skel>, mut me: ResMut<Me>, mut bodies: Query<(Entity, &mut Body, Has<Mine>)>, mut tf: Query<&mut Transform>, mut vis: Query<&mut Visibility>, guns: Query<(Entity, &GunOf)>) {
    let dt = time.delta_secs().min(0.05);
    for (e, mut b, mine) in &mut bodies {
        let ready = !b.bones.is_empty();
        let mut show = ready;
        if mine {
            let m = &mut *me;
            if std::mem::take(&mut m.kick) {
                b.kick = 1.0;
            }
            let (s, c) = m.yaw.sin_cos();
            let play = *mode != Mode::Title;
            let hold = if m.holster { Hold::Back } else if m.sprint || m.rel > 0.0 || !play || (m.cd < -4.0 && m.k < 0.1) { Hold::Low } else { Hold::Aim };
            b.update(&sk, dt, &Pose { pos: m.p, yaw: m.yaw, pitch: m.pitch, vx: m.v.x * c - m.v.z * s, vz: m.v.x * s + m.v.z * c, stance: m.stance, hold, slot: m.trig, lean: m.lean });
            show &= !play || (m.sk < 0.55 && m.dist > 0.55 && !m.fpp);
        }
        let to = |v: bool| if v { Visibility::Visible } else { Visibility::Hidden };
        if let Ok(mut v) = vis.get_mut(e) {
            *v = to(show);
        }
        if let Ok(mut t) = tf.get_mut(e) {
            *t = b.root;
        }
        for (i, k) in b.bones.iter().enumerate() {
            if let Some(k) = k
                && let Ok(mut t) = tf.get_mut(*k)
            {
                *t = b.local[i];
            }
        }
        if let Some((g, _)) = guns.iter().find(|g| g.1.0 == e) {
            if let Ok(mut t) = tf.get_mut(g) {
                *t = b.gun;
            }
            if let Ok(mut v) = vis.get_mut(g) {
                *v = to(show && b.gun_shown);
            }
        }
    }
}

pub fn effects(time: Res<Time>, me: Res<Me>, mut c: Commands, mut q: Query<(Entity, &mut Puff, &mut Transform), Without<FlashLight>>, mut mats: ResMut<Assets<StandardMaterial>>, sparks: Query<(Entity, &Spark)>, mut light: Query<(&mut FlashLight, &mut PointLight, &mut Transform)>) {
    let dt = time.delta_secs().min(0.05);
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
        t.rotation = me.cam.rotation * Quat::from_rotation_z(f.spin);
        t.scale = Vec3::splat(lerp(f.r0, f.r1, k.sqrt()));
        if let Some(mut m) = mats.get_mut(&f.mat) {
            m.base_color.set_alpha(f.a * (1.0 - k));
        }
    }
    let Ok((mut l, mut p, mut t)) = light.single_mut() else { return };
    for (e, s) in &sparks {
        l.0 = 1.0;
        t.translation = s.0;
        c.entity(e).despawn();
    }
    p.intensity = l.0 * 120_000.0;
    l.0 = (l.0 - dt * 22.0).max(0.0);
}
