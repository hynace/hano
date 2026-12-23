// 이야기, 챕터, 총기, 아이템 수치. 밸런스는 여기만 고치면 된다.
const REWARD = { money: 10000, ammo: 10 };   // 누구를 쏘든 똑같다

// dmg 몸통 기준, v 탄속(m/s), rpm 연사, rv/rh 수직·수평 반동(rad)
const FIRE = {
  // 뮤턴트: 총열도 탄창도 하나. 앞 방아쇠는 가스 작동 연사, 뒤 방아쇠는 가스를 잠그고 한 발씩
  mutAR: { name: '뮤턴트 AR', ammo: '7.62', mag: 30, dmg: 46, head: 2.3, v: 780, rpm: 620, rv: .019, rh: .0095, auto: true, reload: 2.3, hip: .022, snd: 'ar' },
  mutSR: { name: '뮤턴트 SR', ammo: '7.62', mag: 30, dmg: 80, head: 2.6, v: 850, rpm: 50, rv: .09, rh: .015, auto: false, reload: 2.3, hip: .05, snd: 'sr' },
  m416: { name: 'M416', ammo: '5.56', mag: 30, dmg: 41, head: 2.3, v: 880, rpm: 700, rv: .0165, rh: .0082, auto: true, reload: 2.1, hip: .022, snd: 'ar' },
  akm: { name: 'AKM', ammo: '7.62', mag: 30, dmg: 47, head: 2.3, v: 715, rpm: 600, rv: .0215, rh: .0115, auto: true, reload: 2.9, hip: .026, snd: 'ak' },
  ump45: { name: 'UMP45', ammo: '.45', mag: 25, dmg: 40, head: 1.9, v: 360, rpm: 650, rv: .0125, rh: .007, auto: true, reload: 2.4, hip: .016, snd: 'smg' },
  mutant: { name: '뮤턴트', ammo: '7.62', mag: 30, dmg: 46, head: 2.3, v: 780, rpm: 620, rv: .019, rh: .0095, auto: true, reload: 2.3, hip: .022, snd: 'ar' },
  kar98: { name: 'Kar98k', ammo: '7.62', mag: 5, dmg: 80, head: 2.6, v: 760, rpm: 32, rv: .095, rh: .014, auto: false, reload: 3.6, hip: .05, snd: 'sr' }
};
const SCOPES = {
  iron: { name: '기계식 조준기', mag: 1.15 }, dot: { name: '레드 도트', mag: 1.25 }, holo: { name: '홀로그램', mag: 1.25 },
  x2: { name: '2배율', mag: 2 }, x4: { name: '4배율', mag: 4, tube: true }, x6: { name: '6배율', mag: 6, tube: true }, x8: { name: '8배율', mag: 8, tube: true }
};
// 총기 부품. rv/rh 반동, hip 지향 탄퍼짐, sway 조준 흔들림, rel 장전 시간에 곱한다
const PARTS = {
  comp: { slot: 'mz', name: '보정기', info: '반동 크게 감소', rv: .78, rh: .78 }, flash: { slot: 'mz', name: '소염기', info: '총구 화염 제거, 반동 감소', rv: .9, rh: .9, dark: 1 }, supp: { slot: 'mz', name: '소음기', info: '총소리가 멀리 퍼지지 않음', hush: .35, dark: 1 },
  vgrip: { slot: 'gr', name: '수직 손잡이', info: '수직 반동 감소', rv: .82 }, agrip: { slot: 'gr', name: '앵글 손잡이', info: '수평 반동 감소, 조준 빨라짐', rh: .78, ads: .75 },
  extmag: { slot: 'mg', name: '대용량 탄창', info: '탄창 +10발', mag: 10 }, qdmag: { slot: 'mg', name: '퀵드로우 탄창', info: '장전 시간 30% 감소', rel: .7 },
  tstock: { slot: 'st', name: '전술 개머리판', info: '반동과 탄퍼짐 감소', rv: .9, rh: .9, hip: .85, guns: ['m416'] }, cheek: { slot: 'st', name: '칙패드', info: '반동과 조준 흔들림 감소', rv: .85, sway: .6, guns: ['kar98', 'mutant'] }
};
const SLOT = { mz: '총구', gr: '손잡이', mg: '탄창', st: '개머리판' }, RIG = { m416: ['mz', 'gr', 'mg', 'st'], akm: ['mz', 'mg'], ump45: ['mz', 'gr', 'mg'], kar98: ['mz', 'st'], mutant: ['mz', 'mg', 'st'] };
const ITEMS = {
  '5.56': { name: '5.56mm 탄약', n: 30 }, '7.62': { name: '7.62mm 탄약', n: 20 }, '.45': { name: '.45 구경 탄약', n: 25 },
  bandage: { name: '붕대', n: 3 }, kit: { name: '구급상자', n: 1 }, medkit: { name: '의료용 키트', n: 1 }, drink: { name: '에너지 드링크', n: 1 }, nade: { name: '수류탄', n: 1 },
  helm1: { name: '헬멧 (1레벨)' }, helm2: { name: '헬멧 (2레벨)' }, helm3: { name: '헬멧 (3레벨)' }, vest1: { name: '방탄조끼 (1레벨)' }, vest2: { name: '방탄조끼 (2레벨)' }, vest3: { name: '방탄조끼 (3레벨)' }
};
// 난이도: 받는 피해, 적 조준 오차, 첫 발까지 늦춤(초), 알아채는 거리, 총소리가 들리는 거리, 동시에 쏘는 적 수
const DIFF = {
  easy: { name: '쉬움', dmg: .12, err: 1.7, wait: 1.6, range: .75, hear: 30, guns: 2 },
  normal: { name: '보통', dmg: .18, err: 1.3, wait: .9, range: 1, hear: 45, guns: 3 },
  hard: { name: '어려움', dmg: .29, err: 1, wait: 0, range: 1.6, hear: 90, guns: 99 }
};
const ARMOR = [0, .3, .4, .55];
const LOOT = [['5.56', 14], ['7.62', 14], ['.45', 7], ['bandage', 11], ['kit', 6], ['medkit', 1], ['drink', 8], ['nade', 6], ['helm1', 5], ['helm2', 4], ['helm3', 1], ['vest1', 5], ['vest2', 4], ['vest3', 1], ['dot', 5], ['holo', 4], ['x2', 4], ['x4', 3], ['x6', 2], ['x8', 1], ['m416', 9], ['akm', 9], ['ump45', 9], ['kar98', 6], ['mutant', 1], ['comp', 4], ['flash', 4], ['supp', 2], ['vgrip', 4], ['agrip', 4], ['extmag', 4], ['qdmag', 4], ['tstock', 2], ['cheek', 2]];

const CHAPTERS = [
  {
    name: '낙하', seed: 11, bed: true, time: '새벽', sky: 'sky1', sunUV: [.602, .43], sun: '#ffd9b8', light: 2.4, amb: .42, fog: ['#b4a8ab', 60, 520], tint: '#ffffff', exp: .95,
    card: ['눈을 떴더니 침대가 들판 한가운데 있었다.', '주머니도 손도 비어 있었다. 저 앞에 문 열린 집들이 보인다. 뭐라도 주워야 한다.', '멀리서 무전기 소리가 난다.'],
    goalText: '무전 신호가 나는 철탑으로 이동', goal: [12, -160], prop: 'tower', start: [0, 190],
    villages: [[-34, 96, 4], [62, 4, 5], [-58, -78, 4]], foes: 7, pals: 4, zones: [[250, 90, 60], [130, 60, 50], [55, 60, 40], [20, 0, 0]]
  },
  {
    name: '아는 얼굴들', seed: 29, time: '한낮', sky: 'sky2', sunUV: [.59, .2], sun: '#fff4e0', light: 3, amb: .5, fog: ['#a9bccf', 90, 620], tint: '#f0e2b8', exp: .9, dry: .55,
    card: ['무전기에서는 내 목소리가 나왔다.', '"섬에는 두 종류의 사람이 있다. 손을 들면, 신호탄을 던지는 쪽과 그냥 흔드는 쪽."', '"값은 같다."', '찢어진 수첩이 마을마다 한 장씩 있다고 했다.'],
    goalText: '들판에 서 있는 문으로 이동', goal: [-20, -165], prop: 'door', start: [10, 190], notes: [[-112, 52], [118, 20], [-62, -84]],
    noteLines: ['"먼저 쏘면 편하다. 그 사람이 누구였는지 몰라도 되니까."', '"오늘은 한 명이 구급상자를 줬다. 이름을 물어볼걸."', '"가까우면 연사, 멀면 단발. 어느 쪽이든 미안하긴 마찬가지."'],
    villages: [[-118, 60, 4], [122, 28, 5], [-70, -92, 4], [40, -90, 2]], foes: 9, pals: 6, zones: [[270, 150, 60], [190, 70, 60], [80, 60, 50], [25, 0, 0]]
  },
  {
    name: '뱃삯', seed: 47, time: '해 질 녘', sky: 'sky3', sunUV: [.633, .44], sun: '#ffb184', light: 2.6, amb: .42, fog: ['#9c8791', 60, 520], tint: '#e8d3bd', exp: 1, dry: .3,
    card: ['문을 열었더니 같은 섬이었다. 다만 해가 지고 있었다.', '선착장에 배가 한 척 있다. 뱃삯은 10만 원.', '돈을 버는 방법은 하나밖에 모른다.', '…정말 하나뿐인가?'],
    goalText: '뱃삯 ₩100,000을 마련해 배에 탑승', goal: [0, -198], prop: 'boat', start: [-10, 185], fare: 100000, share: 25000,
    villages: [[40, 92, 4], [-76, 10, 5], [56, -86, 5]], foes: 8, pals: 5, zones: [[270, 120, 60], [170, 70, 60], [85, 80, 50], [40, 0, 0]]
  },
  {
    name: '마지막 자기장', seed: 83, time: '깨기 직전', sky: 'sky4', sunUV: [.602, .22], sun: '#eef2f6', light: 1.1, amb: .85, fog: ['#b7bcc1', 14, 170], tint: '#cfd3cf', exp: 1.05, dry: .25, pale: true,
    card: ['배는 아무 데도 가지 않았다. 원이 줄어들고 있었을 뿐이다.', '안개 속에 내 침대가 다시 보인다.', '아침이 올 때까지 버티면 된다.'],
    goalText: '아침까지 자기장 안에서 생존', goal: [0, 0], prop: 'bed', start: [2, 10], survive: 100,
    villages: [[-34, 26, 1], [36, -24, 1], [-26, -44, 1]], foes: 3, pals: 2, zones: [[80, 15, 35], [45, 15, 25], [26, 0, 0]]
  }
];

const NAMES = ['새벽세시반', '치킨은나중에', '초보라서미안', '파밍장인', 'haneul0317', '존버의신', '김대리퇴근', '비오는날라면', 'BlueCircle', '여기어디야', '낮잠중', 'jinwoo_kr', '밀베단골', '에란겔주민', '전역D-30', '감자튀김', 'NoScope77', '동네형', '옆집사람', '두부한모', '고양이집사', 'last1mag', '서울역비둘기', '아침형인간', '커피두잔째', '막차놓침', '엄마가깨움', '알람끄는중'];
const SORRY = ['미안하다.', '…미안하다.', '미안. 정말로.', '미안하다, 진짜.', '미안하다.', '왜 자꾸 미안하지.', '미안하다.', '몇 번째 미안하다는 거지.', '…미안.'];
const SAY = {
  foeSee: ['저기 있다!', '적 발견!', '여기야, 내려와!', '한 명 있다!'], palSee: ['어이! 쏘지 마!', '어, 너구나!', '거기 있었네!', '야, 오랜만이다!'],
  palNear: ['이거 써. 피 나잖아.', '혼자 다니면 위험해.', '우리 전에 본 적 있지?', '총은 안 내려도 돼. 괜찮아.', '같이 가자. 나도 길을 몰라.'],
  palWalk: ['여기 바람 좋다.', '너도 맨손으로 시작했어?', '꿈에서 본 데 같아.', '너 원래 말이 없었지.', '배고프다.', '집에 가면 뭐 할 거야?'], palHurt: ['…왜?', '나야, 나!', '괜찮아. 실수지?', '아… 놀랐잖아.'],
  palCall: ['저 사람, 신호탄 들고 있어!', '저쪽은 적이야. 조심해!', '빨간 신호탄 봤어. 쏘는 쪽이야!'], palFire: ['내가 엄호할게!', '맞춰 줄게, 움직여!', '저기 쏜다!'], palHeal: ['이거 써. 피 나잖아.', '받아. 아직 하나 남았어.'], palDown: ['쓰러졌어! 나 좀 살려 줘!', '못 일어나겠어… 여기야!'], palUp: ['고마워. 빚졌다.', '살았다…'],
  dud: '신호탄이 불발됐다. 지원은 오지 않는다.'
};
// 한 명이 1만 원. 총알은 싸고, 3레벨 방어구는 여덟 명 값이다
const SHOP = [
  ['탄약', [['5.56', 30, 5000], ['7.62', 30, 6000], ['.45', 30, 4000], ['nade', 1, 12000]]],
  ['회복', [['bandage', 5, 4000], ['drink', 1, 4000], ['kit', 1, 12000], ['medkit', 1, 40000]]],
  ['방어구', [['helm2', 1, 25000], ['vest2', 1, 30000], ['helm3', 1, 70000], ['vest3', 1, 80000]]],
  ['조준경', [['dot', 1, 6000], ['holo', 1, 6000], ['x2', 1, 10000], ['x4', 1, 25000], ['x6', 1, 35000], ['x8', 1, 50000]]],
  ['부품', [['comp', 1, 20000], ['flash', 1, 10000], ['supp', 1, 35000], ['vgrip', 1, 12000], ['agrip', 1, 12000], ['extmag', 1, 18000], ['qdmag', 1, 12000], ['tstock', 1, 15000], ['cheek', 1, 15000]]],
  ['총', [['ump45', 1, 30000], ['m416', 1, 45000], ['akm', 1, 45000], ['kar98', 1, 60000]]]
];
function endingFor(s, shotLast) {
  if (shotLast) return { t: '다시, 처음부터', p: ['그 사람은 나와 같은 얼굴이었다. 메고 있던 총은 방아쇠가 두 개였다.', '돈이 들어왔다. ₩10,000. 탄약 10발.', '"미안하다."', '눈을 떴더니 침대가 들판 한가운데 있었다.'] };
  if (!s.pal) return { t: '아침', p: ['그 사람은 나와 같은 얼굴이었다. 손은 비어 있었다.', '"다들 먼저 깨어났어. 이제 너만 일어나면 돼."', '"미안하다." 내가 말했다. "괜찮아." 그가 말했다.', '창밖이 밝다. 손가락 두 개가 아직 굽어 있었다.'] };
  return { t: '잠결', p: ['그 사람은 나와 같은 얼굴이었다. 손은 비어 있었다.', '"손을 흔들던 사람이 ' + s.pal + '명 있었어." 그가 말했다.', '"알아. 미안하다."', '눈을 떴다. 누구에게 한 말인지 한참 생각했다.'] };
}
// 새 게임마다 다른 섬. 출발점에서 목적지까지 마을이 징검다리처럼 놓여 파밍 길이 된다
function shuffleMap(c, seed) {
  const r = rnd(seed ^ c.seed * 7919), o = { ...c, seed: 1 + r() * 900 }; if (c.prop === 'boat') for (let k = 0; k < 400 && !(World.base(o.seed, ...c.goal) > 1 && World.base(o.seed, ...c.goal) < 2.2 && World.base(o.seed, 0, -178) < 6); k++) o.seed = 1 + r() * 900; if (c.survive) { const a = r() * 6.28, q = (x, z) => [x * Math.cos(a) - z * Math.sin(a), x * Math.sin(a) + z * Math.cos(a)]; o.villages = c.villages.map(([x, z, n]) => [...q(x, z), n]); return o; }
  o.zones = c.zones.map(([q, t, sh]) => [q, Math.round(t * 1.7), sh]);   // 파밍할 시간
  const a = c.prop === 'boat' ? -Math.PI / 2 : r() * 6.28, b = a + Math.PI + (r() - .5) * 1.1, gd = Math.hypot(...c.goal); o.goal = c.prop === 'boat' ? c.goal : [Math.cos(a) * gd, Math.sin(a) * gd]; o.start = [Math.cos(b) * 188, Math.sin(b) * 188];
  const dx = o.goal[0] - o.start[0], dz = o.goal[1] - o.start[1], l = Math.hypot(dx, dz), v = []; let side = r() < .5 ? 1 : -1;
  [.17, .38, .6, .82].forEach((t, i) => { for (let k = 0; k < 40; k++) { const w = side * (i ? 25 + r() * 65 : r() * 14), u = t + (r() - .5) * .07, x = o.start[0] + dx * u - dz / l * w, z = o.start[1] + dz * u + dx / l * w; if (Math.hypot(x, z) > (i ? 145 : 150) || Math.hypot(x - o.goal[0], z - o.goal[1]) < 48 || v.some(q => Math.hypot(q[0] - x, q[1] - z) < 62)) { side = -side; continue; } v.push([x, z, i ? 3 + (r() * 3 | 0) : 4]); side = -side; break; } });
  o.villages = v; if (c.notes) o.notes = c.notes.map((_, i) => { const q = v[(i + 1) % v.length]; return [q[0] + (i >= v.length - 1 ? 7 : 0), q[1]]; }); return o;
}
