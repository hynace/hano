//! 이야기, 챕터, 총기, 아이템 수치. 웹 버전 js/data.js와 같은 값이다.
pub type Id = &'static str;
pub const REWARD_MONEY: i64 = 10_000;
pub const REWARD_AMMO: i32 = 10;

#[derive(Clone, Debug)]
pub struct Fire {
    pub id: Id,
    pub name: &'static str,
    pub ammo: Id,
    pub mag: i32,
    pub dmg: f32,
    pub head: f32,
    pub v: f32,
    pub rpm: f32,
    pub rv: f32,
    pub rh: f32,
    pub auto: bool,
    pub reload: f32,
    pub hip: f32,
    pub snd: &'static str,
    pub sway: f32,
    pub ads: f32,
    pub hush: f32,
    pub dark: bool,
}
#[rustfmt::skip]
pub const FIRE: [Fire; 7] = [
    Fire { id: "mutAR", name: "뮤턴트 AR", ammo: "7.62", mag: 30, dmg: 46.0, head: 2.3, v: 780.0, rpm: 620.0, rv: 0.019, rh: 0.0095, auto: true, reload: 2.3, hip: 0.022, snd: "ar", sway: 1.0, ads: 1.0, hush: 0.0, dark: false },
    Fire { id: "mutSR", name: "뮤턴트 SR", ammo: "7.62", mag: 30, dmg: 80.0, head: 2.6, v: 850.0, rpm: 50.0, rv: 0.09, rh: 0.015, auto: false, reload: 2.3, hip: 0.05, snd: "sr", sway: 1.0, ads: 1.0, hush: 0.0, dark: false },
    Fire { id: "m416", name: "M416", ammo: "5.56", mag: 30, dmg: 41.0, head: 2.3, v: 880.0, rpm: 700.0, rv: 0.0165, rh: 0.0082, auto: true, reload: 2.1, hip: 0.022, snd: "ar", sway: 1.0, ads: 1.0, hush: 0.0, dark: false },
    Fire { id: "akm", name: "AKM", ammo: "7.62", mag: 30, dmg: 47.0, head: 2.3, v: 715.0, rpm: 600.0, rv: 0.0215, rh: 0.0115, auto: true, reload: 2.9, hip: 0.026, snd: "ak", sway: 1.0, ads: 1.0, hush: 0.0, dark: false },
    Fire { id: "ump45", name: "UMP45", ammo: ".45", mag: 25, dmg: 40.0, head: 1.9, v: 360.0, rpm: 650.0, rv: 0.0125, rh: 0.007, auto: true, reload: 2.4, hip: 0.016, snd: "smg", sway: 1.0, ads: 1.0, hush: 0.0, dark: false },
    Fire { id: "mutant", name: "뮤턴트", ammo: "7.62", mag: 30, dmg: 46.0, head: 2.3, v: 780.0, rpm: 620.0, rv: 0.019, rh: 0.0095, auto: true, reload: 2.3, hip: 0.022, snd: "ar", sway: 1.0, ads: 1.0, hush: 0.0, dark: false },
    Fire { id: "kar98", name: "Kar98k", ammo: "7.62", mag: 5, dmg: 80.0, head: 2.6, v: 760.0, rpm: 32.0, rv: 0.095, rh: 0.014, auto: false, reload: 3.6, hip: 0.05, snd: "sr", sway: 1.0, ads: 1.0, hush: 0.0, dark: false },
];
pub struct Scope {
    pub id: Id,
    pub name: &'static str,
    pub mag: f32,
    pub tube: bool,
}
#[rustfmt::skip]
pub const SCOPES: [Scope; 7] = [
    Scope { id: "iron", name: "기계식 조준기", mag: 1.15, tube: false },
    Scope { id: "dot", name: "레드 도트", mag: 1.25, tube: false },
    Scope { id: "holo", name: "홀로그램", mag: 1.25, tube: false },
    Scope { id: "x2", name: "2배율", mag: 2.0, tube: false },
    Scope { id: "x4", name: "4배율", mag: 4.0, tube: true },
    Scope { id: "x6", name: "6배율", mag: 6.0, tube: true },
    Scope { id: "x8", name: "8배율", mag: 8.0, tube: true },
];
/// 총기 부품. rv/rh 반동, hip 지향 탄퍼짐, sway 조준 흔들림, rel 장전 시간에 곱한다. slot은 SLOT 순서
pub struct Part {
    pub id: Id,
    pub slot: usize,
    pub name: &'static str,
    pub info: &'static str,
    pub rv: f32,
    pub rh: f32,
    pub hip: f32,
    pub sway: f32,
    pub ads: f32,
    pub rel: f32,
    pub mag: i32,
    pub hush: f32,
    pub dark: bool,
    /// 비어 있으면 자리가 있는 모든 총
    pub guns: &'static [Id],
}
#[rustfmt::skip]
pub const PARTS: [Part; 9] = [
    Part { id: "comp", slot: 0, name: "보정기", info: "반동 크게 감소", rv: 0.78, rh: 0.78, hip: 1.0, sway: 1.0, ads: 1.0, rel: 1.0, mag: 0, hush: 0.0, dark: false, guns: &[] },
    Part { id: "flash", slot: 0, name: "소염기", info: "총구 화염 제거, 반동 감소", rv: 0.9, rh: 0.9, hip: 1.0, sway: 1.0, ads: 1.0, rel: 1.0, mag: 0, hush: 0.0, dark: true, guns: &[] },
    Part { id: "supp", slot: 0, name: "소음기", info: "총소리가 멀리 퍼지지 않음", rv: 1.0, rh: 1.0, hip: 1.0, sway: 1.0, ads: 1.0, rel: 1.0, mag: 0, hush: 0.35, dark: true, guns: &[] },
    Part { id: "vgrip", slot: 1, name: "수직 손잡이", info: "수직 반동 감소", rv: 0.82, rh: 1.0, hip: 1.0, sway: 1.0, ads: 1.0, rel: 1.0, mag: 0, hush: 0.0, dark: false, guns: &[] },
    Part { id: "agrip", slot: 1, name: "앵글 손잡이", info: "수평 반동 감소, 조준 빨라짐", rv: 1.0, rh: 0.78, hip: 1.0, sway: 1.0, ads: 0.75, rel: 1.0, mag: 0, hush: 0.0, dark: false, guns: &[] },
    Part { id: "extmag", slot: 2, name: "대용량 탄창", info: "탄창 +10발", rv: 1.0, rh: 1.0, hip: 1.0, sway: 1.0, ads: 1.0, rel: 1.0, mag: 10, hush: 0.0, dark: false, guns: &[] },
    Part { id: "qdmag", slot: 2, name: "퀵드로우 탄창", info: "장전 시간 30% 감소", rv: 1.0, rh: 1.0, hip: 1.0, sway: 1.0, ads: 1.0, rel: 0.7, mag: 0, hush: 0.0, dark: false, guns: &[] },
    Part { id: "tstock", slot: 3, name: "전술 개머리판", info: "반동과 탄퍼짐 감소", rv: 0.9, rh: 0.9, hip: 0.85, sway: 1.0, ads: 1.0, rel: 1.0, mag: 0, hush: 0.0, dark: false, guns: &["m416"] },
    Part { id: "cheek", slot: 3, name: "칙패드", info: "반동과 조준 흔들림 감소", rv: 0.85, rh: 1.0, hip: 1.0, sway: 0.6, ads: 1.0, rel: 1.0, mag: 0, hush: 0.0, dark: false, guns: &["kar98", "mutant"] },
];
pub const SLOT: [&str; 4] = ["총구", "손잡이", "탄창", "개머리판"];
/// 총마다 부품을 달 수 있는 자리
pub fn rig(id: Id) -> &'static [usize] {
    match id {
        "m416" => &[0, 1, 2, 3],
        "akm" => &[0, 2],
        "ump45" => &[0, 1, 2],
        "kar98" => &[0, 3],
        "mutant" => &[0, 2, 3],
        _ => &[],
    }
}
/// 이름, 한 번에 줍는 개수
#[rustfmt::skip]
pub const ITEMS: [(Id, &str, i32); 14] = [
    ("5.56", "5.56mm 탄약", 30),
    ("7.62", "7.62mm 탄약", 20),
    (".45", ".45 구경 탄약", 25),
    ("bandage", "붕대", 3),
    ("kit", "구급상자", 1),
    ("medkit", "의료용 키트", 1),
    ("drink", "에너지 드링크", 1),
    ("nade", "수류탄", 1),
    ("helm1", "헬멧 (1레벨)", 1),
    ("helm2", "헬멧 (2레벨)", 1),
    ("helm3", "헬멧 (3레벨)", 1),
    ("vest1", "방탄조끼 (1레벨)", 1),
    ("vest2", "방탄조끼 (2레벨)", 1),
    ("vest3", "방탄조끼 (3레벨)", 1),
];
/// 난이도: 받는 피해, 적 조준 오차, 첫 발까지 늦춤(초), 알아채는 거리, 총소리가 들리는 거리, 동시에 쏘는 적 수
pub struct Diff {
    pub id: Id,
    pub name: &'static str,
    pub dmg: f32,
    pub err: f32,
    pub wait: f32,
    pub range: f32,
    pub hear: f32,
    pub guns: usize,
}
#[rustfmt::skip]
pub const DIFF: [Diff; 3] = [
    Diff { id: "easy", name: "쉬움", dmg: 0.12, err: 1.7, wait: 1.6, range: 0.75, hear: 30.0, guns: 2 },
    Diff { id: "normal", name: "보통", dmg: 0.18, err: 1.3, wait: 0.9, range: 1.0, hear: 45.0, guns: 3 },
    Diff { id: "hard", name: "어려움", dmg: 0.29, err: 1.0, wait: 0.0, range: 1.6, hear: 90.0, guns: 99 },
];
pub const ARMOR: [f32; 4] = [0.0, 0.3, 0.4, 0.55];
#[rustfmt::skip]
pub const LOOT: [(Id, f32); 34] = [("5.56", 14.0), ("7.62", 14.0), (".45", 7.0), ("bandage", 11.0), ("kit", 6.0), ("medkit", 1.0), ("drink", 8.0), ("nade", 6.0), ("helm1", 5.0), ("helm2", 4.0), ("helm3", 1.0), ("vest1", 5.0), ("vest2", 4.0), ("vest3", 1.0), ("dot", 5.0), ("holo", 4.0), ("x2", 4.0), ("x4", 3.0), ("x6", 2.0), ("x8", 1.0), ("m416", 9.0), ("akm", 9.0), ("ump45", 9.0), ("kar98", 6.0), ("mutant", 1.0), ("comp", 4.0), ("flash", 4.0), ("supp", 2.0), ("vgrip", 4.0), ("agrip", 4.0), ("extmag", 4.0), ("qdmag", 4.0), ("tstock", 2.0), ("cheek", 2.0)];
/// 종류, (물건, 개수, 값)
#[rustfmt::skip]
pub const SHOP: [(&str, &[(Id, i32, i64)]); 6] = [
    ("탄약", &[("5.56", 30, 5000), ("7.62", 30, 6000), (".45", 30, 4000), ("nade", 1, 12000)]),
    ("회복", &[("bandage", 5, 4000), ("drink", 1, 4000), ("kit", 1, 12000), ("medkit", 1, 40000)]),
    ("방어구", &[("helm2", 1, 25000), ("vest2", 1, 30000), ("helm3", 1, 70000), ("vest3", 1, 80000)]),
    ("조준경", &[("dot", 1, 6000), ("holo", 1, 6000), ("x2", 1, 10000), ("x4", 1, 25000), ("x6", 1, 35000), ("x8", 1, 50000)]),
    ("부품", &[("comp", 1, 20000), ("flash", 1, 10000), ("supp", 1, 35000), ("vgrip", 1, 12000), ("agrip", 1, 12000), ("extmag", 1, 18000), ("qdmag", 1, 12000), ("tstock", 1, 15000), ("cheek", 1, 15000)]),
    ("총", &[("ump45", 1, 30000), ("m416", 1, 45000), ("akm", 1, 45000), ("kar98", 1, 60000)]),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Prop {
    Tower,
    Door,
    Boat,
    Bed,
}
#[derive(Clone, Debug)]
pub struct Chapter {
    pub name: &'static str,
    pub seed: f64,
    pub bed: bool,
    pub time: &'static str,
    pub sky: &'static str,
    pub sun_uv: [f64; 2],
    pub sun: u32,
    pub light: f32,
    pub fog: (u32, f32, f32),
    pub tint: u32,
    pub dry: f64,
    pub card: &'static [&'static str],
    pub goal_text: &'static str,
    pub goal: [f64; 2],
    pub prop: Prop,
    pub start: [f64; 2],
    pub notes: Vec<[f64; 2]>,
    pub note_lines: &'static [&'static str],
    /// x, z, 집 수
    pub villages: Vec<[f64; 3]>,
    pub foes: usize,
    pub pals: usize,
    /// 반지름, 기다리는 시간, 줄어드는 시간
    pub zones: Vec<[f32; 3]>,
    pub fare: i64,
    pub share: i64,
    pub survive: f32,
}
#[rustfmt::skip]
pub fn chapters() -> Vec<Chapter> {
    vec![
        Chapter {
            name: "낙하", seed: 11.0, bed: true, time: "새벽", sky: "sky1", sun_uv: [0.602, 0.43], sun: 0xffd9b8, light: 2.4, fog: (0xb4a8ab, 60.0, 520.0), tint: 0xffffff, dry: 0.15,
            card: &["눈을 떴더니 침대가 들판 한가운데 있었다.", "주머니도 손도 비어 있었다. 저 앞에 문 열린 집들이 보인다. 뭐라도 주워야 한다.", "멀리서 무전기 소리가 난다."],
            goal_text: "무전 신호가 나는 철탑으로 이동", goal: [12.0, -160.0], prop: Prop::Tower, start: [0.0, 190.0], notes: vec![],
            note_lines: &[],
            villages: vec![[-34.0, 96.0, 4.0], [62.0, 4.0, 5.0], [-58.0, -78.0, 4.0]], foes: 7, pals: 4, zones: vec![[250.0, 90.0, 60.0], [130.0, 60.0, 50.0], [55.0, 60.0, 40.0], [20.0, 0.0, 0.0]], fare: 0, share: 0, survive: 0.0,
        },
        Chapter {
            name: "아는 얼굴들", seed: 29.0, bed: false, time: "한낮", sky: "sky2", sun_uv: [0.59, 0.2], sun: 0xfff4e0, light: 3.0, fog: (0xa9bccf, 90.0, 620.0), tint: 0xf0e2b8, dry: 0.55,
            card: &["무전기에서는 내 목소리가 나왔다.", "\"섬에는 두 종류의 사람이 있다. 손을 들면, 신호탄을 던지는 쪽과 그냥 흔드는 쪽.\"", "\"값은 같다.\"", "찢어진 수첩이 마을마다 한 장씩 있다고 했다."],
            goal_text: "들판에 서 있는 문으로 이동", goal: [-20.0, -165.0], prop: Prop::Door, start: [10.0, 190.0], notes: vec![[-112.0, 52.0], [118.0, 20.0], [-62.0, -84.0]],
            note_lines: &["\"먼저 쏘면 편하다. 그 사람이 누구였는지 몰라도 되니까.\"", "\"오늘은 한 명이 구급상자를 줬다. 이름을 물어볼걸.\"", "\"가까우면 연사, 멀면 단발. 어느 쪽이든 미안하긴 마찬가지.\""],
            villages: vec![[-118.0, 60.0, 4.0], [122.0, 28.0, 5.0], [-70.0, -92.0, 4.0], [40.0, -90.0, 2.0]], foes: 9, pals: 6, zones: vec![[270.0, 150.0, 60.0], [190.0, 70.0, 60.0], [80.0, 60.0, 50.0], [25.0, 0.0, 0.0]], fare: 0, share: 0, survive: 0.0,
        },
        Chapter {
            name: "뱃삯", seed: 47.0, bed: false, time: "해 질 녘", sky: "sky3", sun_uv: [0.633, 0.44], sun: 0xffb184, light: 2.6, fog: (0x9c8791, 60.0, 520.0), tint: 0xe8d3bd, dry: 0.3,
            card: &["문을 열었더니 같은 섬이었다. 다만 해가 지고 있었다.", "선착장에 배가 한 척 있다. 뱃삯은 10만 원.", "돈을 버는 방법은 하나밖에 모른다.", "…정말 하나뿐인가?"],
            goal_text: "뱃삯 ₩100,000을 마련해 배에 탑승", goal: [0.0, -198.0], prop: Prop::Boat, start: [-10.0, 185.0], notes: vec![],
            note_lines: &[],
            villages: vec![[40.0, 92.0, 4.0], [-76.0, 10.0, 5.0], [56.0, -86.0, 5.0]], foes: 8, pals: 5, zones: vec![[270.0, 120.0, 60.0], [170.0, 70.0, 60.0], [85.0, 80.0, 50.0], [40.0, 0.0, 0.0]], fare: 100000, share: 25000, survive: 0.0,
        },
        Chapter {
            name: "마지막 자기장", seed: 83.0, bed: false, time: "깨기 직전", sky: "sky4", sun_uv: [0.602, 0.22], sun: 0xeef2f6, light: 1.1, fog: (0xb7bcc1, 14.0, 170.0), tint: 0xcfd3cf, dry: 0.25,
            card: &["배는 아무 데도 가지 않았다. 원이 줄어들고 있었을 뿐이다.", "안개 속에 내 침대가 다시 보인다.", "아침이 올 때까지 버티면 된다."],
            goal_text: "아침까지 자기장 안에서 생존", goal: [0.0, 0.0], prop: Prop::Bed, start: [2.0, 10.0], notes: vec![],
            note_lines: &[],
            villages: vec![[-34.0, 26.0, 1.0], [36.0, -24.0, 1.0], [-26.0, -44.0, 1.0]], foes: 3, pals: 2, zones: vec![[80.0, 15.0, 35.0], [45.0, 15.0, 25.0], [26.0, 0.0, 0.0]], fare: 0, share: 0, survive: 100.0,
        },
    ]
}
#[rustfmt::skip]
pub const NAMES: [&str; 28] = ["새벽세시반", "치킨은나중에", "초보라서미안", "파밍장인", "haneul0317", "존버의신", "김대리퇴근", "비오는날라면", "BlueCircle", "여기어디야", "낮잠중", "jinwoo_kr", "밀베단골", "에란겔주민", "전역D-30", "감자튀김", "NoScope77", "동네형", "옆집사람", "두부한모", "고양이집사", "last1mag", "서울역비둘기", "아침형인간", "커피두잔째", "막차놓침", "엄마가깨움", "알람끄는중"];
#[rustfmt::skip]
pub const SORRY: [&str; 9] = ["미안하다.", "…미안하다.", "미안. 정말로.", "미안하다, 진짜.", "미안하다.", "왜 자꾸 미안하지.", "미안하다.", "몇 번째 미안하다는 거지.", "…미안."];
#[rustfmt::skip]
pub mod say {
    pub const FOE_SEE: &[&str] = &["저기 있다!", "적 발견!", "여기야, 내려와!", "한 명 있다!"];
    pub const PAL_SEE: &[&str] = &["어이! 쏘지 마!", "어, 너구나!", "거기 있었네!", "야, 오랜만이다!"];
    pub const PAL_NEAR: &[&str] = &["이거 써. 피 나잖아.", "혼자 다니면 위험해.", "우리 전에 본 적 있지?", "총은 안 내려도 돼. 괜찮아.", "같이 가자. 나도 길을 몰라."];
    pub const PAL_WALK: &[&str] = &["여기 바람 좋다.", "너도 맨손으로 시작했어?", "꿈에서 본 데 같아.", "너 원래 말이 없었지.", "배고프다.", "집에 가면 뭐 할 거야?"];
    pub const PAL_HURT: &[&str] = &["…왜?", "나야, 나!", "괜찮아. 실수지?", "아… 놀랐잖아."];
    pub const PAL_CALL: &[&str] = &["저 사람, 신호탄 들고 있어!", "저쪽은 적이야. 조심해!", "빨간 신호탄 봤어. 쏘는 쪽이야!"];
    pub const PAL_FIRE: &[&str] = &["내가 엄호할게!", "맞춰 줄게, 움직여!", "저기 쏜다!"];
    pub const PAL_HEAL: &[&str] = &["이거 써. 피 나잖아.", "받아. 아직 하나 남았어."];
    pub const PAL_DOWN: &[&str] = &["쓰러졌어! 나 좀 살려 줘!", "못 일어나겠어… 여기야!"];
    pub const PAL_UP: &[&str] = &["고마워. 빚졌다.", "살았다…"];
    pub const DUD: &str = "신호탄이 불발됐다. 지원은 오지 않는다.";
}
/// 제목과 문단
pub fn ending(pal: i64, shot_last: bool) -> (&'static str, Vec<String>) {
    let v = |a: &[&str]| a.iter().map(|s| s.to_string()).collect();
    if shot_last {
        return ("다시, 처음부터", v(&["그 사람은 나와 같은 얼굴이었다. 메고 있던 총은 방아쇠가 두 개였다.", "돈이 들어왔다. ₩10,000. 탄약 10발.", "\"미안하다.\"", "눈을 떴더니 침대가 들판 한가운데 있었다."]));
    }
    if pal == 0 {
        return ("아침", v(&["그 사람은 나와 같은 얼굴이었다. 손은 비어 있었다.", "\"다들 먼저 깨어났어. 이제 너만 일어나면 돼.\"", "\"미안하다.\" 내가 말했다. \"괜찮아.\" 그가 말했다.", "창밖이 밝다. 손가락 두 개가 아직 굽어 있었다."]));
    }
    let who = format!("\"손을 흔들던 사람이 {pal}명 있었어.\" 그가 말했다.");
    ("잠결", v(&["그 사람은 나와 같은 얼굴이었다. 손은 비어 있었다.", &who, "\"알아. 미안하다.\"", "눈을 떴다. 누구에게 한 말인지 한참 생각했다."]))
}

// 이름으로 찾기
pub fn fire(id: &str) -> Option<&'static Fire> {
    static F: [Fire; 7] = FIRE;
    F.iter().find(|w| w.id == id)
}
pub fn scope(id: &str) -> Option<&'static Scope> {
    static F: [Scope; 7] = SCOPES;
    F.iter().find(|w| w.id == id)
}
pub fn part(id: &str) -> Option<&'static Part> {
    static F: [Part; 9] = PARTS;
    F.iter().find(|w| w.id == id)
}
pub fn item(id: &str) -> Option<&'static (Id, &'static str, i32)> {
    static F: [(Id, &str, i32); 14] = ITEMS;
    F.iter().find(|w| w.0 == id)
}
pub fn is_ammo(id: &str) -> bool {
    matches!(id, "5.56" | "7.62" | ".45")
}
/// 헬멧이면 (0, 레벨), 조끼면 (1, 레벨)
pub fn armor(id: &str) -> Option<(usize, usize)> {
    let l = |s: &str| s.parse().ok();
    id.strip_prefix("helm").and_then(l).map(|l| (0, l)).or_else(|| id.strip_prefix("vest").and_then(l).map(|l| (1, l)))
}
pub fn nm(id: &str) -> &'static str {
    fire(id).map(|w| w.name).or_else(|| item(id).map(|w| w.1)).or_else(|| scope(id).map(|w| w.name)).or_else(|| part(id).map(|w| w.name)).unwrap_or("?")
}
/// 저장 파일의 글자를 표의 이름으로 바꾼다
pub fn intern(id: &str) -> Option<Id> {
    fire(id).map(|w| w.id).or_else(|| item(id).map(|w| w.0)).or_else(|| scope(id).map(|w| w.id)).or_else(|| part(id).map(|w| w.id))
}
pub fn won(n: i64) -> String {
    let s = n.abs().to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            o.push(',');
        }
        o.push(c);
    }
    format!("{}₩{o}", if n < 0 { "-" } else { "" })
}
/// 받침에 맞는 조사를 붙인다
pub fn josa(w: &str, a: &str, b: &str) -> String {
    match w.chars().last().map(|c| c as u32) {
        Some(c @ 0xac00..=0xd7a3) => format!("{w}{}", if (c - 0xac00) % 28 > 0 { a } else { b }),
        _ => format!("{w}{a}({b})"),
    }
}
