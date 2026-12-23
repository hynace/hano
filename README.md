# 피아식별

꿈에서 본 배틀로얄을 옮긴 브라우저 3인칭 슈팅 게임.

실행: 텍스처를 읽어야 해서 로컬 서버가 필요하다. `python3 -m http.server` 후 http://localhost:8000

- **파밍**: 맨손으로 시작해 집을 뒤진다. 총 두 자루, 조준경, 총구·손잡이·탄창·개머리판 부품을 맞춘다. `Tab`으로 가방.
- **매번 다른 섬**: 새 게임마다 시드를 뽑아 마을, 출발점, 목적지를 새로 놓는다. 이어하기는 같은 섬.
- **뮤턴트**: 드물게 나오는 특수총. 총열은 하나, 방아쇠와 스코프 자리는 둘. `Alt+우클릭`으로 AR과 SR을 바꾼다.
- **동행**: 손을 흔들며 다가온 사람은 적 위치를 알려 주고, 같이 쏘고, 치료제를 나눈다. 쓰러지면 `F`로 일으킨다.
- 난이도는 쉬움, 보통, 어려움.
- 조작은 PC 배그 기본 키를 따른다. 단 걷기는 `Ctrl` 대신 `` ` `` (브라우저에서 `Ctrl+W`가 탭을 닫기 때문).
- 적은 나를 알아채면 신호탄을 던지고 두 명이 낙하한다. 누구를 쏘든 ₩10,000과 탄약 10발.
- 탄속과 낙차, 반동, 부위별 피해, 헬멧과 조끼, 자기장, 파밍, 미니맵. 4장, 결말 3개.

| 파일 | 내용 |
| --- | --- |
| `js/data.js` | 이야기, 챕터, 총기 수치, 아이템, 상점 |
| `js/world.js` | 지형, 건물, 숲, 충돌 |
| `js/guns.js` / `js/people.js` | 총 모델 / 사람 자세 |
| `js/game.js` / `js/hud.js` | 진행, 사격, AI / 화면 표시 |
| `js/assets.js` / `js/audio.js` | 불러오기, 재질, 나무 / 합성 소리 |
| `tools/` | Rocketbox FBX를 게임용 모델로 바꾸는 스크립트 |

## 윈도우 버전 (`native/`)

Bevy(Rust)로 만든 네이티브 버전. 웹 버전과 같은 내용(랜덤 섬, 파밍과 부품, 신호탄과 낙하, 동행, 자기장, 상점, 4개 장)을 담았다. 규칙은 `game`, `me`, `folk`, `mapgen`에, 화면은 `scene`, `view`, `hud`, `menu`에 있다.

```
cd native
node tools/bake.js     # 웹 버전에서 모델, 하늘, 소리를 뽑아 assets/ 생성 (playwright 필요)
cargo test --release    # 규칙 점검과 자동 플레이
cargo build --release --target x86_64-pc-windows-gnu
```

## 에셋 출처

- 텍스처, 하늘, 소총(Kar98k), 상자, 드럼통, 침대, 무전기, 바위: [Poly Haven](https://polyhaven.com), CC0
- 사람 모델(`assets/models/p0~p7.js`): [Microsoft Rocketbox](https://github.com/microsoft/Microsoft-Rocketbox), Copyright (c) 2020 Microsoft, MIT. 전문은 `native/ROCKETBOX-LICENSE.txt`.
- 걷기와 뛰기 동작(`assets/models/moves.js`): three.js 예제의 Soldier.glb, 원본은 Adobe Mixamo. CC0가 아니므로 따로 떼어 재배포하지 말 것.
- [three.js](https://threejs.org) r128, MIT
