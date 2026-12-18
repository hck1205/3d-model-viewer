# Drape

의상(가먼트) 뷰잉에 특화된 Rust 3D 렌더링 엔진. **웹(WebGPU) 서비스가 주 타겟**이며, 같은 렌더러가
네이티브(Vulkan / DX12 / Metal)에서도 동작해 개발·디버깅용 데스크톱 뷰어로 쓴다.

## 크레이트 구성

| 크레이트 | 책임 | 의존 |
|---|---|---|
| `drape-core` | 씬·지오메트리·머티리얼·컬러웨이·카메라 도메인 모델. GPU/파일 포맷 무관 | glam |
| `drape-assets` | glTF 2.0 임포터 → `Scene` | core, gltf |
| `drape-render` | wgpu 렌더러 (패브릭 PBR, 컬러웨이 전환, 정점 실시간 갱신) | core, wgpu |
| `drape-sim` | 천 시뮬레이션 (small-step XPBD, 바디 충돌·마찰, 원단 프리셋) + 2D 패턴 삼각분할·봉제. 렌더링 무관 | glam |
| `drape-sim-gpu` | 같은 솔버의 WebGPU 컴퓨트 백엔드. 결과를 렌더러 정점 버퍼에 직접 기록 (CPU 왕복 없음) | sim, wgpu |
| `drape-viewer` | 플랫폼 무관 뷰어 파사드 `GarmentViewer` — 로딩·카메라·컬러웨이·드레이핑(GPU/CPU 솔버)·온디맨드 렌더링 | core, assets, render, sim, sim-gpu |
| `drape-web` | WASM 바인딩 — JS 타입 ↔ `GarmentViewer` 변환만 (DOM 미관여) | core, viewer |
| `drape-desktop` | 네이티브 데스크톱 앱 (winit, 개발·디버깅용) | core, assets, viewer |

웹과 데스크톱은 같은 `GarmentViewer`를 쓰며, 플랫폼 이벤트를 그 호출로 번역하는 일만 한다.

```
crates/
├── drape-core/src/
│   ├── camera/      orbit · projection · smoothing · turntable · view
│   ├── geometry/    vertex · bounds · normals · mesh
│   ├── material/    pbr · channel · fabric(sheen) · alpha · texture · uv_transform
│   ├── scene/       description · colorway · ids · instance
│   └── time/        frame_timer
├── drape-assets/src/
│   ├── gltf_import/ meshes · materials · textures · texture_references · texture_transform · instances · colorways · sheen
│   └── pixels/      RGBA8 변환
├── drape-assets/tests/  glTF 픽스처 기반 임포터 통합 테스트 (geometry · material · texture · scene)
├── drape-render/src/
│   ├── gpu/         context · surface · render_targets
│   ├── pipeline/    layouts · layout_entries · key · pbr_pipelines
│   ├── resources/   shared · geometry · materials · objects · sampler · texture/(uploader · mipmap_generator · mip_chain · fallback)
│   ├── scene/       gpu_scene · draw_list · draw_recorder
│   ├── uniforms/    frame · material · object
│   ├── lighting/    studio
│   └── shaders/     bindings · brdf · normal_mapping · lighting · tonemap · pbr · mipmap (.wgsl)
├── drape-sim/src/
│   ├── cloth/       cloth_mesh · sheet · topology
│   ├── body/        collider · mannequin · tessellation
│   ├── pattern/     outline · delaunay · pattern_mesh   (2D 패턴 → 삼각분할)
│   ├── garment/     sewing · seam · placement · sleeveless_top   (패턴 조각 배치·봉제)
│   └── solver/      simulation · progress(봉합·드레이프·안착 진행) · phase · particles · coloring · distance · stitches · contacts · rest_detector · fixed_step
├── drape-sim/tests/ 낙하·충돌·안착(draping) · 봉제·드레이핑(sewing) 통합 테스트
├── drape-sim-gpu/src/
│   ├── buffers/     particles · constraints · surface   (GPU 버퍼 업로드·배치 오프셋)
│   ├── kernels/     layouts · pipelines · bind_groups · dispatches(스텝 기록)
│   ├── shaders/     common · batch · predict · links · stitches · contacts · surface · measure (.wgsl)
│   └── simulation · measurements(비동기 리드백) · seam_watch · steps_in_flight(백프레셔) · gpu_types · vertex_target
├── drape-sim-gpu/tests/ CPU 솔버 대비 일치·봉제·정점 직접 기록·리셋 (GPU 어댑터 없으면 건너뜀)
├── drape-viewer/src/ garment_viewer · error · simulation/(drape_demo · drape_scene · cloth_playback · cloth_solver · backends/(cpu_cloth · gpu_cloth) · cloth_vertices · fabric_look)
├── drape-web/src/   bootstrap · viewer
└── drape-desktop/src/
    ├── app/         handler · session
    └── input/       mouse · keyboard
web/
├── sdk/             garment-viewer · render-loop · canvas-sizer · webgpu-support · input/pointer-controls
├── demo/            index.html · main.js · styles.css · ui/(status · colorway-picker · drape-controls · file-sources · view-controls)
├── tests/           node:test 단위 테스트
└── scripts/         build.mjs · serve.mjs
```

### 역할 분리 (웹)

- **Rust (`drape-web`)**: 엔진만. 씬 로딩, 카메라, 렌더링.
- **JS SDK (`web/sdk`)**: 브라우저 통합만. 포인터 입력, 캔버스 리사이즈(DPR), 렌더 루프.

```js
import { GarmentViewer } from './sdk/index.js';

const viewer = await GarmentViewer.create(canvas);
await viewer.loadUrl('/models/jacket.glb');
viewer.colorways;        // ['Navy', 'Olive', ...]
viewer.setColorway(1);
viewer.setTurntable(true);
```

## 렌더링 특징

- **패브릭 셰이딩**: GGX 스페큘러 + `KHR_materials_sheen` (Charlie 분포) — 벨벳·기모·플리스 표현
- **양면 천**: 뒷면은 법선을 뒤집어 셰이딩 (안감이 검게 나오지 않음)
- **컬러웨이**: `KHR_materials_variants` → 지오메트리 재업로드 없이 머티리얼 바인딩만 교체
- **색 재현**: Khronos PBR Neutral 톤매핑 — 원단 스와치의 sRGB 값이 화면에 그대로 재현
- **스튜디오 조명**: 카메라를 따라가는 키/필/림 3점 조명 + 하늘/지면 반구광
- **탄젠트 불필요 노멀맵**: 화면 공간 미분으로 TBN 재구성 (정점당 16바이트 절약)

## 성능 설계

- 씬 전체를 **하나의 버텍스/인덱스 버퍼**로 병합 → 프레임당 버퍼 바인딩 1회
- 바인드 그룹을 **갱신 빈도별 분리** (frame → material → object, object는 dynamic offset)
- 파이프라인 4종을 **초기화 시 전부 생성** → 컬러웨이 전환 중 셰이더 컴파일 스톨 없음
- **드로우 리스트 재사용** (프레임당 힙 할당 0), 파이프라인·머티리얼 순 정렬로 상태 변경 최소화
- **GPU 밉맵 생성** (sRGB 뷰로 감마 보정 평균), 16x 이방성 필터링
- **Reverse-Z** + Depth32Float → 겉감/안감 z-fighting 제거, 4x MSAA
- **온디맨드 렌더링** (웹·데스크톱 공통): 카메라가 멈추면 렌더 루프도 멈춤 → 유휴 시 GPU·배터리 소모 0
- 디바이스 픽셀 비율 2x 상한 (그 이상은 비용 대비 체감 이득 미미)
- **천 시뮬레이션 (CPU)**: SoA + SIMD 정렬(`Vec3A`) 파티클, 제곱거리 조기 탈락 충돌 검사, 노멀·정점 버퍼 재사용(프레임당 할당 0), 고정 스텝(60 Hz) + 안착 감지 시 정지, 구속을 그래프 컬러링 순서로 저장(단일 Gauss–Seidel 패스 수렴 유지, 메모리 접근 지역성으로 약 30% 단축) — 판초 2.4k 파티클 약 3.2 ms/스텝, 민소매 상의 1.7k 파티클 약 2.2 ms/스텝
- **천 시뮬레이션 (GPU, 기본)**: 독립 구속 그룹마다 컴퓨트 디스패치 1회(CPU와 같은 순서·같은 결과), 위치는 GPU에 상주하고 정점·노멀을 렌더러 정점 버퍼에 직접 기록(프레임당 CPU↔GPU 전송 0), 스텝당 submit 1회, 안착·봉합 판정은 GPU 리덕션 + 비동기 리드백(대기 없음), 네이티브는 3스텝 백프레셔 — GTX 1070 Ti 기준 1만 파티클까지 약 1.5–1.8 ms/스텝(디스패치 수가 지배), 2.6만 파티클 4.5 ms(CPU 대비 최대 7.8x)

## 빌드 & 실행

### 웹 (주 타겟)

필요: Rust `wasm32-unknown-unknown` 타겟, Node 18+, [`wasm-bindgen` CLI](https://github.com/wasm-bindgen/wasm-bindgen/releases) **0.2.130** (crate 버전과 정확히 일치해야 함; PATH에 없으면 `WASM_BINDGEN` 환경변수로 경로 지정)

```sh
cd web
npm test           # JS SDK 단위 테스트
npm run build      # 릴리스 WASM + JS 바인딩 → web/pkg
npm run serve      # http://localhost:8080  (?model=/samples/x.glb 로 자동 로드, ?garment=top|poncho&drape=silk|cotton|denim 로 드레이핑, &solver=cpu 로 CPU 솔버)
```

브라우저: WebGPU 지원 필요 (Chrome·Edge 최신, Safari·Firefox 최신).

### 네이티브 (개발용)

```sh
cargo run --release -p drape-desktop -- path/to/garment.glb
cargo run --release -p drape-desktop -- --drape top silk # 패턴을 마네킹에 봉제·드레이핑 (top | poncho, silk | cotton | denim, gpu | cpu)
cargo run --release -p drape-sim --example step_cost    # CPU 시뮬레이션 스텝 비용 측정
cargo run --release -p drape-sim-gpu --example gpu_step_cost  # GPU vs CPU 스텝 비용 비교
cargo test --workspace
```

조작: 좌클릭 드래그 회전 · 우/휠클릭 드래그 이동 · 휠 줌 · `F` 화면 맞춤 · `C` 다음 컬러웨이 · `T` 턴테이블 · `R` 시뮬레이션 처음부터 · `G` 다음 의상 · `N` 다음 원단 · `S` GPU/CPU 솔버 전환 · `Esc` 종료

### Windows 툴체인 주의

`x86_64-pc-windows-gnu` 툴체인은 `windows` 크레이트의 raw-dylib 링크에 `dlltool` + `as`(어셈블러)가 필요하다.
다음 중 하나가 필요하다.

- **가벼운 방법 (검증됨)**: MinGW-w64 설치 — 관리자 권한 불필요, 사용자 PATH에 자동 등록된다.
  ```powershell
  winget install --id BrechtSanders.WinLibs.POSIX.UCRT -e
  ```
  설치 후 **새 터미널**에서 `cargo test --workspace`
- MSVC 툴체인 — Visual Studio Build Tools(“C++ 빌드 도구”) 설치 후 `rustup default stable-x86_64-pc-windows-msvc`

## 로드맵

- [x] M1: glTF 로딩, 패브릭 PBR, 오빗 카메라, 컬러웨이, 네이티브 뷰어
- [x] M2: `drape-web` — wasm-bindgen + JS SDK + 데모 페이지, 온디맨드 렌더링
- [x] S1: 천 시뮬레이션 프로토타입 — CPU XPBD, 캡슐 마네킹 충돌·마찰, 원단 프리셋, 안착 시 시뮬레이션·렌더링 정지
- [x] S2a: 2D 패턴 → 삼각분할(Delaunay) → 원통 배치 → 봉제선 구속으로 봉합 → 드레이핑 (민소매 상의)
- [x] S2b: 시뮬레이션 WebGPU 컴퓨트 이전 — 그래프 컬러링으로 구속을 독립 그룹별 병렬 디스패치(CPU와 같은 순서), 정점·노멀을 렌더러 버퍼에 직접 기록, 안착·봉합 판정은 비동기 리드백
- [ ] S3: 패턴 편집기, 원단 물성 편집, 결과 glb 저장 · S4: 자기 충돌, 레이어링, 아바타 사이즈·포즈
- [ ] M2.5: 터치 핀치 줌, WebGL2 폴백 검토, 로딩 진행률, npm 패키지화
- [ ] M3: HDR 환경맵 IBL, 그림자, SSAO, 비등방성(실크/새틴), 투과(시폰)
- [ ] M4: KTX2/Basis 텍스처 압축·스트리밍, 핫스팟 주석, 스크린샷 내보내기
