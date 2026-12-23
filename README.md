# 두 번째 방아쇠

꿈에서 본 배틀로얄을 옮긴 브라우저 3인칭 슈팅 게임.

실행: 텍스처를 읽어야 해서 로컬 서버가 필요하다. `python3 -m http.server` 후 http://localhost:8000

- **뮤턴트**: 총열과 탄창은 하나, 방아쇠와 스코프 자리는 둘. 앞은 연사(AR), 45도로 기울이면 뒤쪽 방아쇠로 정밀 단발(SR). `Alt+우클릭`으로 전환, `B`는 단발/연사.
- 조작은 PC 배그 기본 키를 따른다. 단 걷기는 `Ctrl` 대신 `` ` `` (브라우저에서 `Ctrl+W`가 탭을 닫기 때문).
- 적은 나를 알아채면 신호탄을 던지고 두 명이 낙하한다. 친근한 사람은 손을 흔들며 다가와 치료제를 준다. 누구를 쏘든 ₩100과 탄약 10발.
- 탄속과 낙차, 반동, 부위별 피해, 헬멧과 조끼, 자기장, 파밍, 미니맵. 4장, 결말 3개.

| 파일 | 내용 |
| --- | --- |
| `js/data.js` | 이야기, 챕터, 총기 수치, 아이템, 상점 |
| `js/world.js` | 지형, 건물, 숲, 충돌 |
| `js/guns.js` / `js/people.js` | 총 모델 / 군인 자세 |
| `js/game.js` / `js/hud.js` | 진행, 사격, AI / 화면 표시 |
| `js/assets.js` / `js/audio.js` | 불러오기, 재질, 나무 / 합성 소리 |

## 에셋 출처

- 텍스처, 하늘, 소총(Kar98k), 상자, 드럼통, 침대, 무전기, 바위: [Poly Haven](https://polyhaven.com), CC0
- 군인 모델과 동작(`assets/models/soldier.js`): three.js 예제의 Soldier.glb, 원본은 Adobe Mixamo. CC0가 아니므로 따로 떼어 재배포하지 말 것.
- [three.js](https://threejs.org) r128, MIT
