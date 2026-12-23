//! 맵 그리기: 텍스처 읽기, 땅, 바다, 하늘, 집, 숲, 풀
use crate::{Ev, body::Body, data::Chapter, game::Game, world::*};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    image::{CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor, ImageType},
    light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap, GeneratedEnvironmentMapLight, NotShadowCaster, Skybox},
    mesh::{Indices, PrimitiveTopology},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::*,
    shader::ShaderRef,
};
use serde::Deserialize;
use std::{
    collections::HashMap,
    sync::{Mutex, mpsc},
};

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
    #[uniform(106)]
    tint: Vec4,
}
impl MaterialExtension for GroundExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/ground.wesl".into()
    }
}
/// 몸 가장자리를 밝혀서 풀숲이나 숲을 등져도 사람이 보이게 한다
pub type RimMat = ExtendedMaterial<StandardMaterial, RimExt>;
#[derive(Asset, AsBindGroup, Reflect, Debug, Clone, Default)]
pub struct RimExt {
    #[uniform(100)]
    pub rim: Vec4,
}
impl MaterialExtension for RimExt {
    fn fragment_shader() -> ShaderRef {
        "shaders/rim.wesl".into()
    }
}

/// 직접 읽는 텍스처. 밉맵과 반복 설정까지 끝낸 뒤에 넘기므로, 재질이 덜 된 그림을 붙잡는 일이 없다
#[derive(Resource)]
pub struct Tex {
    h: HashMap<String, Handle<Image>>,
    rx: Mutex<mpsc::Receiver<(String, Image)>>,
    left: usize,
}
const TEX: [&str; 29] = [
    "bark.jpg", "bark_n.jpg", "brick.jpg", "brick_n.jpg", "conc.jpg", "conc_n.jpg", "dirt.jpg", "dry.jpg", "green.jpg", "green_n.jpg", "iron.jpg", "iron_n.jpg", "plaster.jpg", "plaster_n.jpg", "sand.jpg", "tile.jpg", "tile_n.jpg", "wood.jpg", "wood_n.jpg", "fir.png", "leaf.png",
    "grass.png", "wave_n.png", "puff.png", "flash.png", "sky1.png", "sky2.png", "sky3.png", "sky4.png",
];
fn load_one(file: &str) -> Image {
    let (n, ext) = file.split_once('.').unwrap();
    let ui = matches!(n, "x4" | "x6");
    let sky = n.starts_with("sky");
    let usage = RenderAssetUsages::default();
    let mut im = Image::from_buffer(&read(&format!("tex/{file}")), ImageType::Extension(ext), CompressedImageFormats::NONE, !n.ends_with("_n"), ImageSampler::linear(), usage).unwrap_or_else(|e| panic!("{file}: {e}"));
    if sky {
        // 세로로 이어 붙인 6면 그림을 큐브맵으로 바꾼다
        im.reinterpret_stacked_2d_as_array(6).expect("sky");
        im.texture_view_descriptor = Some(TextureViewDescriptor { dimension: Some(TextureViewDimension::Cube), ..default() });
        im.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    } else if !ui {
        mips(&mut im, matches!(n, "fir" | "leaf" | "grass"));
        im.sampler = repeat();
    }
    im
}
fn repeat() -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: if crate::selftest::cheap() { 1 } else { 8 },
        ..default()
    })
}
impl Tex {
    pub fn load(images: &Assets<Image>) -> Self {
        let (tx, rx) = mpsc::channel();
        let all: Vec<&'static str> = TEX.into_iter().chain(["x4.png", "x6.png"]).collect();
        let h = all.iter().map(|f| (f.split('.').next().unwrap().to_string(), images.reserve_handle())).collect();
        for k in 0..4 {
            let (tx, mine) = (tx.clone(), all.iter().copied().skip(k).step_by(4).collect::<Vec<_>>());
            std::thread::spawn(move || {
                for f in mine {
                    let _ = tx.send((f.split('.').next().unwrap().to_string(), load_one(f)));
                }
            });
        }
        Tex { h, rx: Mutex::new(rx), left: all.len() }
    }
    pub fn ready(&self) -> bool {
        self.left == 0
    }
    pub fn get(&self, n: &str) -> Handle<Image> {
        self.h[n].clone()
    }
}
pub fn textures(mut tex: ResMut<Tex>, mut images: ResMut<Assets<Image>>) {
    let got: Vec<_> = tex.rx.lock().unwrap().try_iter().collect();
    for (n, im) in got {
        let _ = images.insert(&tex.h[&n], im);
        tex.left -= 1;
    }
}

/// Bevy는 JPG, PNG의 밉맵을 만들어 주지 않아서 멀리 있는 땅이 지글거린다. 직접 만든다. cut은 잎처럼 뚫린 그림
fn mips(im: &mut Image, cut: bool) -> bool {
    let d = &im.texture_descriptor;
    let (w, h) = (d.size.width as usize, d.size.height as usize);
    let fmt = d.format;
    if d.mip_level_count != 1 || d.size.depth_or_array_layers != 1 || w < 8 || h < 8 || !matches!(fmt, TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb) {
        return false;
    }
    let Some(src) = im.data.clone() else { return false };
    if src.len() != w * h * 4 {
        return false;
    }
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
    true
}
/// 모델 파일에 든 텍스처는 읽힌 다음에 밉맵을 붙인다. 이미 준비된 재질은 옛 그림을 쥐고 있으니 다시 준비시킨다
pub fn mipmaps(mut ev: MessageReader<AssetEvent<Image>>, mut images: ResMut<Assets<Image>>, tex: Res<Tex>, own: Res<Own>, mut mats: ResMut<Assets<StandardMaterial>>, mut again: Local<u8>) {
    for e in ev.read() {
        let AssetEvent::Added { id } = e else { continue };
        if own.0.contains(id) || tex.h.values().any(|h| h.id() == *id) {
            continue;
        }
        if let Some(mut im) = images.get_mut(*id)
            && mips(&mut im, false)
        {
            im.sampler = repeat();
            *again = 2;
        }
    }
    if *again > 0 {
        *again -= 1;
        for id in mats.ids().collect::<Vec<_>>() {
            if let Some(mut m) = mats.get_mut(id) {
                std::ops::DerefMut::deref_mut(&mut m);
            }
        }
    }
}
/// 게임이 직접 만든 그림(지도, 표시). 밉맵을 붙이지 않는다
#[derive(Resource, Default)]
pub struct Own(pub Vec<AssetId<Image>>);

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

pub fn hex(h: u32) -> Color {
    Color::srgb_u8((h >> 16) as u8, (h >> 8) as u8, h as u8)
}
fn raw(hex: u32) -> Color {
    let c = |s: u32| ((hex >> s) & 255) as f32 / 255.0;
    Color::linear_rgb(c(16), c(8), c(0))
}

#[derive(Component)]
pub struct Rock;
#[derive(Component)]
pub struct Sun;
/// 장이 바뀌면 치우는 것
#[derive(Component)]
pub struct Stage;
#[derive(Component)]
pub struct Boat;
#[derive(Component)]
pub struct Wall;
/// 장마다 다시 쓰는 재질과 모양
#[derive(Resource)]
pub struct Kit {
    mats: HashMap<&'static str, Handle<StandardMaterial>>,
    geos: HashMap<String, Handle<Mesh>>,
    boat: Vec<(Handle<Mesh>, Handle<StandardMaterial>)>,
    pub plane: Vec<(Handle<Mesh>, Handle<StandardMaterial>)>,
    pub chute: Vec<(Handle<Mesh>, Handle<StandardMaterial>)>,
    sea: Handle<StandardMaterial>,
    door: (Handle<Mesh>, Handle<Mesh>, Handle<StandardMaterial>),
    /// 모델을 다시 읽지 않게 붙잡아 둔다
    pub keep: Vec<Handle<WorldAsset>>,
    pub map: Handle<Image>,
    cells: HashMap<(i32, i32), Option<Entity>>,
    sky: &'static str,
    frames: u32,
}
#[derive(Deserialize)]
struct Thing {
    c: [f32; 5],
    col: Option<Span>,
    #[serde(flatten)]
    g: Geo,
}
#[derive(Deserialize)]
struct Things {
    geos: HashMap<String, Geo>,
    things: HashMap<String, Vec<Thing>>,
    lines: Span,
}
pub fn model(a: &AssetServer, n: &str) -> Handle<WorldAsset> {
    a.load(GltfAssetLabel::Scene(0).from_asset(format!("models/{n}.glb")))
}

pub fn setup(mut c: Commands, assets: Res<AssetServer>, images: ResMut<Assets<Image>>, mut meshes: ResMut<Assets<Mesh>>, mut mats: ResMut<Assets<StandardMaterial>>) {
    let tex = Tex::load(&images);
    let t = |n: &str| tex.get(n);
    let mut ms: HashMap<&'static str, Handle<StandardMaterial>> = HashMap::new();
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
    let f: Things = serde_json::from_slice(&read("world/things.json")).unwrap();
    let b = Blob(read("world/things.bin"));
    let geos = f.geos.iter().map(|(k, g)| (k.clone(), meshes.add(mesh(g, &b, k.ends_with("Trunk"))))).collect();
    let mut thing = |k: &str| -> Vec<(Handle<Mesh>, Handle<StandardMaterial>)> {
        f.things[k]
            .iter()
            .map(|q| {
                let mut m = mesh(&q.g, &b, false);
                if let Some(s) = q.col {
                    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, b.f(s).chunks_exact(3).map(|c| [c[0], c[1], c[2], 1.0]).collect::<Vec<[f32; 4]>>());
                }
                let two = q.col.is_some();
                (meshes.add(m), mats.add(StandardMaterial { base_color: Color::linear_rgb(q.c[0], q.c[1], q.c[2]), perceptual_roughness: q.c[3], metallic: q.c[4], reflectance: 0.3, double_sided: two, cull_mode: if two { None } else { Some(Face::Back) }, ..default() }))
            })
            .collect()
    };
    let (boat, plane, mut chute) = (thing("boat"), thing("plane"), thing("chute"));
    let l: Vec<[f32; 3]> = b.f(f.lines).chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let line = Mesh::new(PrimitiveTopology::LineList, RenderAssetUsages::default()).with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; l.len()]).with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, l);
    chute.push((meshes.add(line), mats.add(StandardMaterial { base_color: hex(0xc9c4b0), unlit: true, ..default() })));
    // 바다. 장이 바뀌어도 그대로 둔다
    let sea = mats.add(StandardMaterial { base_color: Color::srgb_u8(0x1d, 0x3a, 0x42), perceptual_roughness: 0.18, normal_map_texture: Some(t("wave_n")), ..default() });
    if let Ok(mut m) = Circle::new(1390.0).mesh().resolution(48).build().with_generated_tangents() {
        if let Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) = m.attribute_mut(Mesh::ATTRIBUTE_UV_0) {
            uv.iter_mut().for_each(|u| *u = [u[0] * 260.0, u[1] * 260.0]);
        }
        c.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(sea.clone()), Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)), NotShadowCaster));
    }
    c.spawn((
        Sun,
        DirectionalLight { shadow_maps_enabled: true, ..default() },
        CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 14.0, maximum_distance: 130.0, ..default() }.build(),
    ));
    // 자기장
    let mut wall = Cylinder::new(1.0, 160.0).mesh().resolution(96).segments(4).without_caps().build();
    // 위쪽 끝은 하늘에 스며들게 한다
    let fade: Vec<[f32; 4]> = wall.attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().iter().map(|p| [1.0, 1.0, 1.0, if p[1] > 79.0 { 0.0 } else { 1.0 }]).collect();
    wall.insert_attribute(Mesh::ATTRIBUTE_COLOR, fade);
    c.spawn((Wall, Mesh3d(meshes.add(wall)), MeshMaterial3d(mats.add(StandardMaterial { base_color: hex(0x2f6fe0).with_alpha(0.2), alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, fog_enabled: false, ..default() })), Transform::default(), Visibility::Hidden, NotShadowCaster, NoFrustumCulling));
    let keep = ["ammo", "barrel", "barrier", "bed", "crate", "jerry", "kar98", "milbox", "nade", "p0", "p1", "p2", "p3", "p4", "p5", "p6", "p7", "radio", "rock", "woodbox"].iter().map(|n| model(&assets, n)).collect();
    c.insert_resource(Kit {
        mats: ms, geos, boat, plane, chute, sea, keep, map: default(), cells: default(), sky: "", frames: 0,
        door: (meshes.add(Cuboid::new(1.08, 2.25, 0.06)), meshes.add(Rectangle::new(1.1, 2.25)), mats.add(StandardMaterial { base_color: Color::linear_rgb(2.4, 2.3, 2.0), unlit: true, cull_mode: None, fog_enabled: false, ..default() })),
    });
    c.insert_resource(tex);
}

/// 새 섬을 그린다
pub fn stage(
    mut c: Commands,
    ev: Res<Ev>,
    g: Res<Game>,
    assets: Res<AssetServer>,
    mut kit: ResMut<Kit>,
    tex: Res<Tex>,
    old: Query<Entity, With<Stage>>,
    (mut meshes, mut mats, mut gmats, mut images, mut own): (ResMut<Assets<Mesh>>, ResMut<Assets<StandardMaterial>>, ResMut<Assets<GroundMat>>, ResMut<Assets<Image>>, ResMut<Own>),
    mut sun: Query<(&mut DirectionalLight, &mut Transform), With<Sun>>,
    mut cam: Query<(Entity, &mut DistanceFog), With<Camera3d>>,
) {
    if !ev.0.stage {
        return;
    }
    for e in &old {
        c.entity(e).despawn();
    }
    for e in std::mem::take(&mut kit.cells).into_values().flatten() {
        c.entity(e).despawn();
    }
    let (isle, land, ch): (_, &Land, &Chapter) = (&g.isle, g.land(), &g.ch);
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
    let ground = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, p)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nn)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx));
    let t = |n: &str| tex.get(n);
    let tint = hex(ch.tint).to_linear();
    c.spawn((
        Stage,
        Mesh3d(meshes.add(ground)),
        MeshMaterial3d(gmats.add(GroundMat {
            base: StandardMaterial { perceptual_roughness: 1.0, reflectance: 0.15, ..default() },
            extension: GroundExt { green: t("green"), dry: t("dry"), sand: t("sand"), dirt: t("dirt"), norm: t("green_n"), tint: tint.to_vec4() },
        })),
        NotShadowCaster,
    ));
    if let Some(mut m) = mats.get_mut(&kit.mats["grass"]) {
        m.base_color = Color::linear_rgb(0.95 * tint.red, 0.95 * tint.green, 0.82 * tint.blue);
    }
    // 집과 구조물
    for (k, b) in &isle.buck {
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, b.p.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, b.n.clone())
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, b.u.iter().map(|u| [u[0], 1.0 - u[1]]).collect::<Vec<[f32; 2]>>())
            .with_inserted_indices(Indices::U32(b.i.clone()));
        if *k != "steel" && let Err(e) = m.generate_tangents() {
            warn!("tangents: {e}");
        }
        c.spawn((Stage, Mesh3d(meshes.add(m)), MeshMaterial3d(kit.mats[k].clone())));
    }
    for (geo, mat, k) in [("firTrunk", "bark", 0), ("firLeaf", "fir", 0), ("oakTrunk", "bark", 1), ("oakLeaf", "leaf", 1), ("bush", "leaf", 2)] {
        for q in &isle.trees[k] {
            c.spawn((Stage, Mesh3d(kit.geos[geo].clone()), MeshMaterial3d(kit.mats[mat].clone()), *q));
        }
    }
    for (n, q) in &isle.props {
        let mut e = c.spawn((Stage, WorldAssetRoot(model(&assets, n)), *q));
        if *n == "rock" {
            e.insert(Rock);
        }
    }
    if let Some(p) = isle.door {
        // 들판에 서 있는 문. 문틈으로 빛만 보인다
        let r = Quat::from_rotation_y(-1.9);
        c.spawn((Stage, Mesh3d(kit.door.0.clone()), MeshMaterial3d(kit.mats["wood"].clone()), Transform { translation: p + Vec3::new(-0.54, 0.0, 0.05) + r * Vec3::new(0.54, 1.12, 0.0), rotation: r, scale: Vec3::ONE }));
        c.spawn((Stage, Mesh3d(kit.door.1.clone()), MeshMaterial3d(kit.door.2.clone()), Transform::from_translation(p + Vec3::Y * 1.12), NotShadowCaster));
    }
    if let Some(p) = isle.boat {
        c.spawn((Stage, Boat, Transform::from_translation(p), Visibility::default())).with_children(|q| {
            for (m, t) in &kit.boat {
                q.spawn((Mesh3d(m.clone()), MeshMaterial3d(t.clone())));
            }
        });
    }
    // 지도
    let px = crate::mapgen::MAP_PX as u32;
    let map = Image::new(Extent3d { width: px, height: px, depth_or_array_layers: 1 }, TextureDimension::D2, isle.map.clone(), TextureFormat::Rgba8UnormSrgb, RenderAssetUsages::RENDER_WORLD);
    kit.map = images.add(map);
    own.0.push(kit.map.id());
    // 해와 안개와 하늘
    if let Ok((mut l, mut q)) = sun.single_mut() {
        l.color = hex(ch.sun);
        l.illuminance = 3750.0 * ch.light;
        *q = Transform::from_translation(isle.sun * 100.0).looking_at(Vec3::ZERO, Vec3::Y);
    }
    let Ok((e, mut fog)) = cam.single_mut() else { return };
    let (col, near, far) = ch.fog;
    fog.color = hex(col);
    let sc = hex(ch.sun).to_srgba();
    fog.directional_light_color = Color::srgba(sc.red, sc.green, sc.blue, if near < 30.0 { 0.0 } else { 0.35 });
    fog.directional_light_exponent = 14.0;
    fog.falloff = if near < 30.0 { FogFalloff::Linear { start: near, end: far } } else { FogFalloff::ExponentialSquared { density: 1.1 / far } };
    if kit.sky != ch.sky {
        kit.sky = ch.sky;
        kit.frames = 0;
        let h = tex.get(ch.sky);
        c.entity(e).remove::<(EnvironmentMapLight, GeneratedEnvironmentMapLight)>().insert((Skybox { image: Some(h.clone()), brightness: 1050.0, ..default() }, GeneratedEnvironmentMapLight { environment_map: h, intensity: 1500.0, ..default() }));
    }
}

/// 간접광은 하늘이 바뀌지 않으니 처음 몇 프레임만 계산하고 멈춘다
pub fn freeze_light(mut c: Commands, mut kit: ResMut<Kit>, tex: Res<Tex>, q: Query<Entity, (With<GeneratedEnvironmentMapLight>, With<EnvironmentMapLight>)>) {
    let Ok(e) = q.single() else { return };
    kit.frames += tex.ready() as u32;
    if kit.frames == 60 {
        c.entity(e).remove::<GeneratedEnvironmentMapLight>();
    }
}
/// 그래픽 낮음: 그림자를 줄이고 계단 현상 제거를 끈다
pub fn quality(g: Res<Game>, mut c: Commands, mut was: Local<Option<bool>>, cam: Query<Entity, With<Camera3d>>, mut size: ResMut<DirectionalLightShadowMap>, sun: Query<Entity, With<Sun>>) {
    let low = g.opt.low || crate::selftest::cheap();
    let (Ok(cam), Ok(sun)) = (cam.single(), sun.single()) else { return };
    if *was == Some(low) {
        return;
    }
    *was = Some(low);
    c.entity(cam).insert(if low { Msaa::Off } else { Msaa::Sample4 });
    size.size = if low { 1024 } else { 2048 };
    let b = if low { CascadeShadowConfigBuilder { num_cascades: 2, first_cascade_far_bound: 14.0, maximum_distance: 60.0, ..default() } } else { CascadeShadowConfigBuilder { num_cascades: 3, first_cascade_far_bound: 14.0, maximum_distance: 130.0, ..default() } };
    c.entity(sun).insert(b.build());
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

pub fn waves(g: Res<Game>, time: Res<Time>, kit: Res<Kit>, mut mats: ResMut<Assets<StandardMaterial>>, mut wall: Query<(&mut Transform, &mut Visibility), With<Wall>>, mut boat: Query<&mut Transform, (With<Boat>, Without<Wall>)>) {
    let t = time.elapsed_secs();
    if let Some(mut m) = mats.get_mut(&kit.sea) {
        m.uv_transform.translation = Vec2::new(t * 0.012, t * 0.008).fract();
    }
    for mut b in &mut boat {
        b.translation.y = -0.15 + t.sin() * 0.06;
    }
    if let Ok((mut w, mut v)) = wall.single_mut() {
        *w = Transform { translation: Vec3::new(g.z.x, 50.0, g.z.z), rotation: Quat::IDENTITY, scale: Vec3::new(g.z.r, 1.0, g.z.r) };
        *v = if g.mode == crate::game::Mode::Title || g.last || g.z.r <= 0.0 { Visibility::Hidden } else { Visibility::Visible };
    }
}

/// 카메라 주변 칸에만 풀을 심고, 멀어진 칸은 치운다
pub fn grass(mut c: Commands, mut g: ResMut<Kit>, game: Res<Game>, mut meshes: ResMut<Assets<Mesh>>) {
    const S: f32 = 10.0;
    let far: i32 = if game.opt.low { 4 } else { 7 };
    let (land, cam) = (game.land(), game.me.cam);
    let (ci, cj) = ((cam.translation.x / S).floor() as i32, (cam.translation.z / S).floor() as i32);
    g.cells.retain(|k, e| {
        let keep = (k.0 - ci).abs() <= far + 1 && (k.1 - cj).abs() <= far + 1;
        if !keep && let Some(e) = e {
            c.entity(*e).despawn();
        }
        keep
    });
    let mut todo: Vec<(i32, i32)> = (-far..=far).flat_map(|i| (-far..=far).map(move |j| (i, j))).filter(|(i, j)| i * i + j * j <= far * far && !g.cells.contains_key(&(ci + i, cj + j))).collect();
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
            c.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(g.mats["grass"].clone()), NotShadowCaster)).id()
        });
        g.cells.insert(k, e);
    }
}

/// 모델이 다 읽히면 용도에 맞게 손본다: 사람은 테두리 빛, 바위는 거친 재질
#[derive(Resource, Default)]
pub struct Rims(HashMap<(AssetId<StandardMaterial>, bool), Handle<RimMat>>);
#[derive(Component)]
pub struct Skin(Handle<StandardMaterial>);
/// 적으로 드러난 사람
#[derive(Component, PartialEq)]
pub struct Alert(pub bool);
pub fn skins(mut c: Commands, new: Query<(Entity, &MeshMaterial3d<StandardMaterial>), Added<MeshMaterial3d<StandardMaterial>>>, up: Query<&ChildOf>, who: Query<&Alert, With<Body>>, turned: Query<(Entity, &Alert), Changed<Alert>>, kids: Query<&Children>, skin: Query<&Skin>, mats: Res<Assets<StandardMaterial>>, mut rims: ResMut<Assets<RimMat>>, mut done: ResMut<Rims>) {
    let mut get = |h: &Handle<StandardMaterial>, hot: bool| -> Option<Handle<RimMat>> {
        if let Some(r) = done.0.get(&(h.id(), hot)) {
            return Some(r.clone());
        }
        let m = mats.get(h)?;
        if m.alpha_mode != AlphaMode::Opaque {
            return None;
        }
        let r = rims.add(RimMat { base: m.clone(), extension: RimExt { rim: hex(if hot { 0xd8351f } else { 0x8f8a80 }).to_linear().to_vec4() } });
        done.0.insert((h.id(), hot), r.clone());
        Some(r)
    };
    for (e, m) in &new {
        if let Some(a) = up.iter_ancestors(e).find_map(|a| who.get(a).ok())
            && let Some(r) = get(&m.0, a.0)
        {
            c.entity(e).remove::<MeshMaterial3d<StandardMaterial>>().insert((Skin(m.0.clone()), MeshMaterial3d(r)));
        }
    }
    for (e, a) in &turned {
        for k in kids.iter_descendants(e) {
            if let Ok(s) = skin.get(k)
                && let Some(r) = get(&s.0, a.0)
            {
                c.entity(k).insert(MeshMaterial3d(r));
            }
        }
    }
}
