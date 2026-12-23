//! 맵 그리기: 땅, 바다, 하늘, 집, 숲, 풀, 총 모델
use crate::world::*;
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    light::{CascadeShadowConfigBuilder, NotShadowCaster},
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::*,
    shader::ShaderRef,
};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

pub fn root_dir() -> std::path::PathBuf {
    if let Ok(d) = std::env::var("CARGO_MANIFEST_DIR") {
        return d.into();
    }
    std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())).unwrap_or_default()
}
pub fn read(name: &str) -> Vec<u8> {
    let p = root_dir().join("assets").join(name);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

pub type GroundMat = ExtendedMaterial<StandardMaterial, GroundExt>;
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct GroundExt {
    #[texture(100)]
    #[sampler(101)]
    green: Handle<Image>,
    #[texture(102)]
    dry: Handle<Image>,
    #[texture(103)]
    sand: Handle<Image>,
    #[texture(104)]
    dirt: Handle<Image>,
    #[texture(105)]
    norm: Handle<Image>,
}
impl MaterialExtension for GroundExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/ground.wesl".into()
    }
}

/// 밉맵을 직접 만들 텍스처(값: 노멀맵인지)와 손대지 않을 텍스처
#[derive(Resource, Default)]
pub struct Tex {
    pub h: HashMap<String, Handle<Image>>,
    linear: HashSet<AssetId<Image>>,
    raw: HashSet<AssetId<Image>>,
}
impl Tex {
    /// 텍스처를 다 읽었는지. 못 읽은 파일은 기다리지 않는다
    pub fn ready(&self, a: &AssetServer) -> bool {
        self.h.values().all(|h| a.is_loaded(h.id()) || a.load_state(h.id()).is_failed())
    }
    pub fn get(&mut self, a: &AssetServer, n: &str) -> Handle<Image> {
        if let Some(h) = self.h.get(n) {
            return h.clone();
        }
        let ext = if matches!(n, "fir" | "leaf" | "grass" | "sky1" | "wave_n" | "scope4" | "map1" | "puff" | "flash") { "png" } else { "jpg" };
        let h: Handle<Image> = a.load(format!("tex/{n}.{ext}"));
        if n.ends_with("_n") {
            self.linear.insert(h.id());
        }
        if matches!(n, "sky1" | "scope4" | "map1") {
            self.raw.insert(h.id());
        }
        self.h.insert(n.into(), h.clone());
        h
    }
}

/// Bevy는 JPG, PNG의 밉맵을 만들어 주지 않아서 멀리 있는 땅이 지글거린다. 읽자마자 직접 만든다.
pub fn mipmaps(mut ev: MessageReader<AssetEvent<Image>>, mut images: ResMut<Assets<Image>>, tex: Res<Tex>) {
    for e in ev.read() {
        let AssetEvent::Added { id } = e else { continue };
        if tex.raw.contains(id) {
            continue;
        }
        let Some(mut im) = images.get_mut(*id) else { continue };
        let d = &im.texture_descriptor;
        let (w, h) = (d.size.width as usize, d.size.height as usize);
        let fmt = d.format;
        if d.mip_level_count != 1 || d.size.depth_or_array_layers != 1 || w < 8 || h < 8 || !matches!(fmt, TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb) {
            continue;
        }
        let Some(src) = im.data.clone() else { continue };
        if src.len() != w * h * 4 {
            continue;
        }
        let cut = tex.h.iter().any(|(n, q)| q.id() == *id && matches!(n.as_str(), "fir" | "leaf" | "grass"));
        let (mut out, mut prev, mut pw, mut ph, mut n) = (src.clone(), src, w, h, 1);
        while pw > 1 || ph > 1 {
            let (nw, nh) = ((pw / 2).max(1), (ph / 2).max(1));
            let mut cur = vec![0u8; nw * nh * 4];
            for y in 0..nh {
                for x in 0..nw {
                    let (x0, y0) = (x * 2, y * 2);
                    let (x1, y1) = ((x0 + 1).min(pw - 1), (y0 + 1).min(ph - 1));
                    let q = [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|(a, b)| (b * pw + a) * 4);
                    let o = (y * nw + x) * 4;
                    let al: u32 = q.iter().map(|&i| prev[i + 3] as u32).sum();
                    for c in 0..3 {
                        // 투명한 칸의 색은 섞지 않는다
                        cur[o + c] = if al == 0 { ((q.iter().map(|&i| prev[i + c] as u32).sum::<u32>()) / 4) as u8 } else { (q.iter().map(|&i| prev[i + c] as u32 * prev[i + 3] as u32).sum::<u32>() / al) as u8 };
                    }
                    // 잎이 멀어질수록 얇아지지 않게 알파를 조금 키운다
                    cur[o + 3] = if cut { (al as f32 / 4.0 * 1.14).min(255.0) as u8 } else { (al / 4) as u8 };
                }
            }
            out.extend_from_slice(&cur);
            prev = cur;
            (pw, ph) = (nw, nh);
            n += 1;
        }
        im.data = Some(out);
        im.texture_descriptor.mip_level_count = n;
        if tex.linear.contains(id) {
            im.texture_descriptor.format = TextureFormat::Rgba8Unorm;
        }
        im.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            mag_filter: ImageFilterMode::Linear,
            min_filter: ImageFilterMode::Linear,
            mipmap_filter: ImageFilterMode::Linear,
            anisotropy_clamp: if crate::selftest::cheap() { 1 } else { 8 },
            ..default()
        });
    }
}

pub fn mesh(g: &Geo, b: &Blob, tangents: bool) -> Mesh {
    let v3 = |s| b.f(s).chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect::<Vec<[f32; 3]>>();
    let p = v3(g.p);
    let n = p.len();
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, p);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, v3(g.n));
    // three.js는 v가 위로, Bevy는 아래로 간다
    let uv: Vec<[f32; 2]> = g.u.map(|u| b.f(u).chunks_exact(2).map(|c| [c[0], 1.0 - c[1]]).collect()).unwrap_or(vec![[0.0; 2]; n]);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(g.i.map(|i| b.u(i)).unwrap_or((0..n as u32).collect())));
    if tangents && let Err(e) = m.generate_tangents() {
        warn!("tangents: {e}");
    }
    m
}

fn raw(hex: u32) -> Color {
    let c = |s: u32| ((hex >> s) & 255) as f32 / 255.0;
    Color::linear_rgb(c(16), c(8), c(0))
}

#[derive(Component)]
pub struct Rock;
#[derive(Component)]
pub struct Sun;
#[derive(Resource)]
pub struct Sea(pub Handle<StandardMaterial>);
#[derive(Resource)]
pub struct SkyMap(pub Handle<Image>, pub bool);
#[derive(Resource)]
pub struct Grass {
    mat: Handle<StandardMaterial>,
    cells: HashMap<(i32, i32), Option<Entity>>,
}

#[derive(Deserialize)]
struct Part {
    m: String,
    p: Span,
    n: Span,
}
#[derive(Deserialize)]
struct GunFile {
    mats: HashMap<String, [f32; 5]>,
    mutant: MutantFile,
    scopes: HashMap<String, ScopeFile>,
}
#[derive(Deserialize)]
struct MutantFile {
    parts: Vec<Part>,
    r: Vec<[f32; 3]>,
    l: Vec<[f32; 3]>,
    mz: [f32; 3],
    mount: Vec<[f32; 3]>,
}
#[derive(Deserialize)]
struct ScopeFile {
    parts: Vec<Part>,
    y: f32,
    eye: f32,
}
pub type Parts = Vec<(Handle<Mesh>, Handle<StandardMaterial>)>;
/// 두 방아쇠 뮤턴트. sight는 총 기준 조준경 중심, eye는 눈까지 거리
#[derive(Resource)]
pub struct Mutant {
    pub parts: Parts,
    pub scopes: [(Parts, Transform); 2],
    pub sight: [Vec3; 2],
    pub eye: [f32; 2],
    pub muzzle: Vec3,
    pub grip: crate::body::Grip,
}
impl Mutant {
    pub fn spawn(&self, c: &mut Commands, cast: bool) -> Entity {
        let add = |p: &mut ChildSpawnerCommands, parts: &Parts| {
            for (m, t) in parts {
                let mut e = p.spawn((Mesh3d(m.clone()), MeshMaterial3d(t.clone())));
                if !cast {
                    e.insert((NotShadowCaster, NoFrustumCulling));
                }
            }
        };
        c.spawn((Transform::default(), Visibility::Hidden))
            .with_children(|p| {
                add(p, &self.parts);
                for (parts, t) in &self.scopes {
                    p.spawn((*t, Visibility::default())).with_children(|p| add(p, parts));
                }
            })
            .id()
    }
}

pub fn load_guns(meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) -> Mutant {
    let f: GunFile = serde_json::from_slice(&read("world/guns.json")).unwrap();
    let b = Blob(read("world/guns.bin"));
    let ms: HashMap<String, Handle<StandardMaterial>> = f
        .mats
        .iter()
        .map(|(k, c)| (k.clone(), mats.add(StandardMaterial { base_color: Color::linear_rgb(c[0], c[1], c[2]), perceptual_roughness: c[3], metallic: c[4] * 0.7, cull_mode: None, double_sided: true, ..default() })))
        .collect();
    let mut parts = |v: &Vec<Part>| -> Parts { v.iter().map(|p| (meshes.add(mesh(&Geo { m: String::new(), p: p.p, n: p.n, u: None, i: None }, &b, false)), ms[&p.m].clone())).collect() };
    let mu = &f.mutant;
    let (dot, x4) = (&f.scopes["dot"], &f.scopes["x4"]);
    let cant = Quat::from_rotation_z(-std::f32::consts::FRAC_PI_4);
    let (m0, m1) = (Vec3::from(mu.mount[0]), Vec3::from(mu.mount[1]));
    Mutant {
        scopes: [(parts(&dot.parts), Transform::from_translation(m0)), (parts(&x4.parts), Transform { translation: cant * m1, rotation: cant, scale: Vec3::ONE })],
        parts: parts(&mu.parts),
        sight: [m0 + Vec3::Y * dot.y, cant * (m1 + Vec3::Y * x4.y)],
        eye: [dot.eye, x4.eye],
        muzzle: mu.mz.into(),
        grip: crate::body::Grip { r: mu.r.iter().map(|&v| v.into()).collect(), l: mu.l.iter().map(|&v| v.into()).collect(), roll: [0.0, std::f32::consts::FRAC_PI_4] },
    }
}

pub fn build(
    mut c: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut gmats: ResMut<Assets<GroundMat>>,
    mut tex: ResMut<Tex>,
) {
    let w: WorldFile = serde_json::from_slice(&read("world/ch1.json")).unwrap();
    let b = Blob(read("world/ch1.bin"));
    let land = Land::new(&w, &b);
    // 땅
    let (n, s) = (land.n, land.size / land.n as f32);
    let (mut p, mut nn, mut col, mut idx) = (vec![], vec![], vec![], vec![]);
    for j in 0..=n {
        for i in 0..=n {
            let h = |a: i32, b: i32| land.h[(j as i32 + b).clamp(0, n as i32) as usize * (n + 1) + (i as i32 + a).clamp(0, n as i32) as usize];
            p.push([i as f32 * s - land.size / 2.0, h(0, 0), j as f32 * s - land.size / 2.0]);
            nn.push(Vec3::new(h(-1, 0) - h(1, 0), 2.0 * s, h(0, -1) - h(0, 1)).normalize().to_array());
            let k = (j * (n + 1) + i) * 4;
            col.push([land.splat[k], land.splat[k + 1], land.splat[k + 2], land.splat[k + 3]]);
            if i < n && j < n {
                let a = (j * (n + 1) + i) as u32;
                let d = a + n as u32 + 1;
                idx.extend([a, d, a + 1, a + 1, d, d + 1]);
            }
        }
    }
    let uv = vec![[0.0f32; 2]; p.len()];
    let g = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nn)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx));
    let mut t = |n: &str| tex.get(&assets, n);
    c.spawn((
        Mesh3d(meshes.add(g)),
        MeshMaterial3d(gmats.add(GroundMat {
            base: StandardMaterial { perceptual_roughness: 1.0, reflectance: 0.15, ..default() },
            extension: GroundExt { green: t("green"), dry: t("dry"), sand: t("sand"), dirt: t("dirt"), norm: t("green_n") },
        })),
        NotShadowCaster,
    ));
    // 재질
    let mut ms: HashMap<&str, Handle<StandardMaterial>> = HashMap::new();
    for (name, map, hex, rough, metal) in [
        ("plaster", "plaster", 0xe9e2d2, 0.9, 0.0),
        ("plasterB", "plaster", 0xa9b3a6, 0.9, 0.0),
        ("brick", "brick", 0xd9cfc8, 0.9, 0.0),
        ("wood", "wood", 0xd6c3a8, 0.9, 0.0),
        ("tile", "tile", 0xb98f7d, 0.9, 0.0),
        ("iron", "iron", 0xc8c8c4, 0.6, 0.35),
        ("conc", "conc", 0xc9c7c0, 0.9, 0.0),
        ("bark", "bark", 0xffffff, 0.95, 0.0),
    ] {
        let two = matches!(name, "tile" | "iron");
        ms.insert(name, mats.add(StandardMaterial { base_color: raw(hex), base_color_texture: Some(t(map)), normal_map_texture: Some(t(&format!("{map}_n"))), flip_normal_map_y: true, perceptual_roughness: rough, metallic: metal, reflectance: 0.3, double_sided: two, cull_mode: if two { None } else { Some(Face::Back) }, ..default() }));
    }
    ms.insert("steel", mats.add(StandardMaterial { base_color: Color::srgb_u8(0x8d, 0x3a, 0x2c), perceptual_roughness: 0.6, metallic: 0.3, double_sided: true, cull_mode: None, ..default() }));
    for (name, col, cut) in [("fir", Color::linear_rgb(0.87, 0.91, 0.81), 0.3), ("leaf", Color::linear_rgb(1.25, 1.3, 1.05), 0.35), ("grass", Color::linear_rgb(0.95, 0.95, 0.82), 0.35)] {
        ms.insert(name, mats.add(StandardMaterial { base_color: col, base_color_texture: Some(t(name)), alpha_mode: AlphaMode::Mask(cut), cull_mode: None, perceptual_roughness: 1.0, reflectance: 0.08, ..default() }));
    }
    for g in &w.meshes {
        c.spawn((Mesh3d(meshes.add(mesh(g, &b, g.m != "steel"))), MeshMaterial3d(ms[g.m.as_str()].clone())));
    }
    let geos: HashMap<&str, Handle<Mesh>> = w.geos.iter().map(|(k, g)| (k.as_str(), meshes.add(mesh(g, &b, k.ends_with("Trunk"))))).collect();
    for i in &w.inst {
        for m in b.f(i.x).chunks_exact(16) {
            c.spawn((Mesh3d(geos[i.g.as_str()].clone()), MeshMaterial3d(ms[i.m.as_str()].clone()), Transform::from_matrix(Mat4::from_cols_slice(m))));
        }
    }
    for q in &w.props {
        let mut e = c.spawn((WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{}.glb", q.m)))), Transform { translation: q.p.into(), rotation: Quat::from_array(q.q), scale: q.s.into() }));
        if q.m == "rock" {
            e.insert(Rock);
        }
    }
    // 바다와 하늘
    let sea = mats.add(StandardMaterial { base_color: Color::srgb_u8(0x1d, 0x3a, 0x42), perceptual_roughness: 0.18, normal_map_texture: Some(t("wave_n")), ..default() });
    let disc = Circle::new(1390.0).mesh().resolution(48).build().with_generated_tangents();
    if let Ok(mut m) = disc {
        if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = m.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
            uv.iter_mut().for_each(|u| *u = [u[0] * 260.0, u[1] * 260.0]);
        }
        c.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(sea.clone()), Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), NotShadowCaster));
    }
    c.insert_resource(Sea(sea));
    c.insert_resource(SkyMap(t("sky1"), false));
    let dir = Vec3::from(w.sun);
    c.spawn((
        Sun,
        DirectionalLight { color: Color::srgb_u8(0xff, 0xd9, 0xb8), illuminance: 9000.0, shadow_maps_enabled: true, ..default() },
        Transform::from_translation(dir * 100.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 14.0, maximum_distance: 130.0, ..default() }.build(),
    ));
    c.insert_resource(Grass { mat: ms["grass"].clone(), cells: HashMap::new() });
    c.insert_resource(land);
}

/// 세로로 이어 붙인 6면 그림을 큐브맵으로 바꾸고 하늘과 간접광에 쓴다
pub fn sky(mut c: Commands, sky: Option<ResMut<SkyMap>>, mut images: ResMut<Assets<Image>>, cam: Query<Entity, With<Camera3d>>) {
    let Some(mut sky) = sky else { return };
    if sky.1 {
        return;
    }
    let (Ok(cam), Some(mut im)) = (cam.single(), images.get_mut(&sky.0)) else { return };
    im.reinterpret_stacked_2d_as_array(6).expect("sky");
    im.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
    im.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    sky.1 = true;
    c.entity(cam).insert((
        bevy::light::Skybox { image: Some(sky.0.clone()), brightness: 1500.0, ..default() },
        bevy::light::GeneratedEnvironmentMapLight { environment_map: sky.0.clone(), intensity: 1500.0, ..default() },
    ));
}

/// 간접광은 하늘이 바뀌지 않으니 처음 몇 프레임만 계산하고 멈춘다
pub fn freeze_light(mut c: Commands, q: Query<Entity, (With<bevy::light::GeneratedEnvironmentMapLight>, With<EnvironmentMapLight>)>, mut n: Local<u32>) {
    let Ok(e) = q.single() else { return };
    *n += 1;
    if *n == 60 {
        c.entity(e).remove::<bevy::light::GeneratedEnvironmentMapLight>();
    }
}

/// 바위는 원본 재질이 번들거려서 거친 재질로 바꾼다
pub fn rocks(new: Query<(Entity, &MeshMaterial3d<StandardMaterial>), Added<MeshMaterial3d<StandardMaterial>>>, up: Query<&ChildOf>, rock: Query<(), With<Rock>>, mut mats: ResMut<Assets<StandardMaterial>>, mut done: Local<Option<Handle<StandardMaterial>>>, mut c: Commands) {
    for (e, m) in &new {
        if up.iter_ancestors(e).any(|a| rock.contains(a)) {
            if done.is_none() {
                let Some(mut k) = mats.get(&m.0).cloned() else { continue };
                k.metallic = 0.0;
                k.perceptual_roughness = 1.0;
                k.metallic_roughness_texture = None;
                k.reflectance = 0.2;
                k.base_color = Color::linear_rgb(1.5, 1.5, 1.5);
                *done = Some(mats.add(k));
            }
            c.entity(e).insert(MeshMaterial3d(done.clone().unwrap()));
        }
    }
}

pub fn waves(time: Res<Time>, sea: Option<Res<Sea>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    if let Some(mut m) = sea.and_then(|s| mats.get_mut(&s.0)) {
        let t = time.elapsed_secs();
        m.uv_transform.translation = Vec2::new(t * 0.012, t * 0.008).fract();
    }
}

/// 카메라 주변 칸에만 풀을 심고, 멀어진 칸은 치운다
pub fn grass(mut c: Commands, g: Option<ResMut<Grass>>, land: Option<Res<Land>>, cam: Query<&Transform, With<Camera3d>>, mut meshes: ResMut<Assets<Mesh>>) {
    const S: f32 = 10.0;
    const R: i32 = 7;
    let (Some(mut g), Some(land), Ok(cam)) = (g, land, cam.single()) else { return };
    let (ci, cj) = ((cam.translation.x / S).floor() as i32, (cam.translation.z / S).floor() as i32);
    g.cells.retain(|k, e| {
        let keep = (k.0 - ci).abs() <= R + 1 && (k.1 - cj).abs() <= R + 1;
        if !keep && let Some(e) = e {
            c.entity(*e).despawn();
        }
        keep
    });
    let mut todo: Vec<(i32, i32)> = (-R..=R).flat_map(|i| (-R..=R).map(move |j| (i, j))).filter(|(i, j)| i * i + j * j <= R * R && !g.cells.contains_key(&(ci + i, cj + j))).collect();
    todo.sort_by_key(|(i, j)| i * i + j * j);
    for (i, j) in todo.into_iter().take(8) {
        let k = (ci + i, cj + j);
        let mut seed = (k.0.wrapping_mul(7919) ^ k.1.wrapping_mul(104729)) as u32 | 1;
        let mut r = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 8) as f32 / 16777216.0
        };
        r();
        let (mut p, mut n, mut u, mut col, mut idx) = (vec![], vec![], vec![], vec![], vec![]);
        for _ in 0..120 {
            let (x, z, s, q, a) = ((k.0 as f32 + r()) * S, (k.1 as f32 + r()) * S, 0.5 + r() * 0.7, r(), r() * 6.28);
            let y = land.height(x, z);
            if y < 2.5 || land.dirt(x, z) > 0.3 || land.houses.iter().any(|h| (x - h[0]).abs() < h[2] / 2.0 + 0.6 && (z - h[1]).abs() < h[3] / 2.0 + 0.6) {
                continue;
            }
            let hgt = 0.52 * s * (0.7 + q * 0.6);
            for t in 0..2 {
                let (sn, cs) = (a + t as f32 * 1.57).sin_cos();
                let (dx, dz) = (cs * 0.62 * s, sn * 0.62 * s);
                let o = p.len() as u32;
                for (e, v) in [(-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)] {
                    p.push([x + dx * e, y - 0.04 + hgt * v, z + dz * e]);
                    n.push([0.0f32, 1.0, 0.0]);
                    u.push([(e + 1.0) / 2.0, 1.0 - v]);
                    let k = (0.75 + q * 0.4) * (0.55 + 0.45 * v);
                    col.push([k, k, k, 1.0f32]);
                }
                idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]);
            }
        }
        let e = (!p.is_empty()).then(|| {
            let m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, n)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, u)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
                .with_inserted_indices(Indices::U32(idx));
            c.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(g.mat.clone()), NotShadowCaster)).id()
        });
        g.cells.insert(k, e);
    }
}
