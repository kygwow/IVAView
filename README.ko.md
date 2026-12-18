<p align="center"><img src="src/icon.png" width="88" alt="IVA View"></p>
<h1 align="center">IVA View</h1>
<p align="center"><strong>과학 이미지와 다차원 배열을 탐색하는 독립형 데스크톱 뷰어</strong></p>
<p align="center">
  <a href="#array-view">Array View</a> ·
  <a href="#image-view">Image View</a> ·
  <a href="LICENSE">Apache 2.0</a> ·
  <a href="#build">Build</a> ·
  <a href="docs/FORMATS.md">Formats</a> ·
  <a href="README.md">English</a>
</p>

16비트 이미지와 현미경 스택을 열고, MATLAB 배열을 이미지·행렬·그래프로 살펴보세요. MATLAB이나 Python, 별도 분석 앱 없이 내 컴퓨터에서 실행할 수 있습니다.

**소스 빌드 안내** · [Windows x64 빌드 안내](docs/BUILD.md)에 따라 직접 실행할 수 있습니다. 아직 설치 파일은 없습니다. Apple Silicon 지원은 실험 단계이며 실제 Mac에서 검증한 뒤 배포 파일을 공개할 예정입니다.

## Array View

MATLAB이나 Python을 실행하지 않고 **MAT · NPY · NPZ · HDF5 · CSV · TSV** 파일을 엽니다. **M**으로 변수 목록을 열고, 관심 있는 배열을 선택해 네 가지 보기로 살펴보세요. 오른쪽 아래 모서리를 드래그하면 작업 공간의 크기를 조절할 수 있습니다.

| Image · 색으로 보는 단면 | Matrix · 같은 단면의 원본 수치 |
| --- | --- |
| ![나선형 신호의 첫 번째 단면과 컬러바](docs/images/array-image.png) | ![같은 intensity 배열의 첫 번째 단면을 숫자로 표시한 표](docs/images/array-matrix.png) |
| **Line · 한 행의 강도 변화** | **Scatter · 2×N 좌표의 분포** |
| ![단면의 한 행을 따라 표시한 신호](docs/images/array-line.png) | ![두 행을 X와 Y로 사용하는 좌표 121쌍](docs/images/array-scatter.png) |

**직접 열어 보기** · [spiral.mat](docs/examples/spiral.mat) · [profile.csv](docs/examples/profile.csv)

1. 합성 예제 `spiral.mat`에서 `intensity`를 선택합니다. **Image**로 192 × 192 × 5 배열의 단면을 넘기고 **Matrix**에서 행·열 또는 범위를 선택해 복사합니다.
2. `profile.csv`를 **Line**으로 열면 첫 단면의 한 행을 정규화한 신호가 보입니다. MAT 파일의 `na_design`을 **Scatter**로 열면 두 행이 X와 Y가 됩니다.

중첩된 MATLAB 구조체와 셀을 탐색하고, 축 순서를 바꾸거나 복소수의 진폭·위상·실수부·허수부를 전환할 수 있습니다. 대용량 MAT v7.3과 HDF5는 선택한 단면을 읽습니다. [지원 형식과 제한](docs/FORMATS.md)

## Image View

[Orbit 예제 열기](docs/examples/orbit-rgb.ome.tif) · 16비트 RGB · 320 × 320 · 깊이 7단면 × 시간 6시점

![Orbit 예제에서 깊이, 시간, RGB 배율과 히스토그램을 표시한 화면](docs/images/view.png)

1. **Tab**으로 **Display**를 고정하세요. **Z**를 움직이면 초점이 맞는 가닥이 바뀌고 **T**를 움직이면 패턴이 회전합니다. **RGB balance**로 원본을 유지한 채 색상 비율을 조절합니다.
2. **Permute → XZ**를 선택하고 **Pixels**에서 **Physical**로 전환하세요. 예제의 합성 복셀 간격은 0.25 × 0.25 × 5 µm이므로 Z 한 칸이 X 한 칸보다 20배 길게 보입니다. 누락된 간격은 **Spacing**에서 직접 입력합니다.
3. 오른쪽 가장자리에 마우스를 올리면 **Display**가 다시 열립니다. 일반 사진에서는 **Expand**로 상세 설정을 열 수 있습니다. 아래쪽 손잡이로 패널 높이를 바꾸고 휠 버튼을 클릭해 전체 화면으로 전환하세요.

| 작업 | 기본 조작 |
| --- | --- |
| 폴더와 즐겨찾기 | 왼쪽 가장자리에서 폴더 트리를 엽니다. **Grid ›**를 누르면 오른쪽에 해당 폴더의 이미지가 격자로 펼쳐집니다. **Ctrl+G**로도 열 수 있습니다. 방향키로 이동하고 **Enter** 또는 더블클릭으로 이미지를 엽니다. **Favorites → + Current**로 현재 폴더를 추가하고 **Edit**으로 이름과 순서를 바꾸거나 목록에서 삭제합니다. |
| 파일과 스택 탐색 | **← / →**로 파일을 바꿉니다. 아래쪽 가장자리 또는 **T**로 썸네일을 열면 스택은 여러 장이 겹쳐 보입니다. 휠로 단면을 넘기고 **Space**로 재생합니다. |
| 16비트·부동소수점 TIFF | **A**로 표시 범위를 자동 조절하고 픽셀을 클릭해 값을 확인합니다. **1**은 원본 배율, **F**는 창에 맞춤입니다. |
| OME-TIFF·ImageJ | 스택 단면을 탐색합니다. 호환되는 OME-TIFF에서는 Z·C·T 축을 이동하며 채널별 색과 밝기 범위를 정해 합성합니다. |
| ZIP 내부 이미지 | **Ctrl+O**로 ZIP을 열거나 창에 끌어 놓습니다. 상단 목록 또는 **← / →**로 이미지를 고릅니다. 선택한 항목만 임시로 압축 해제합니다. |
| 카메라 RAW | Windows에서는 내장 미리보기가 있으면 썸네일에 사용하고, 본 화면에서는 LibRaw로 현상한 이미지를 표시합니다. |

**Windows 탐색기 미리보기**는 기본 앱 지정과 별도로 작동합니다. **Settings → General → Auto contrast for TIFF thumbnails**를 켜면 16비트 TIFF의 명암을 조절하고 Windows가 여러 페이지로 인식하는 TIFF에 겹친 표시를 붙입니다. **Settings → File types**에서 파일 연결 후보를 등록한 뒤 Windows에서 기본 앱을 선택하세요.

### 현재 화면을 PNG로 저장하기

우클릭 메뉴에서 **Edit & save PNG…**를 선택하세요. 미리보기에서 드래그로 영역을 자르고 90° 회전, 크기, 밝기와 대비를 조절한 뒤 **Save PNG copy…**로 저장합니다. 현재 단면의 표시 범위, 컬러맵과 투명도를 반영한 채널당 8비트 PNG를 새 파일로 만듭니다. 원본 수치 정밀도, 다른 단면과 과학 메타데이터는 포함되지 않습니다.

![16비트 합성 시험 이미지의 자르기, 크기, 밝기와 대비 조절 화면](docs/images/edit.png)

우클릭으로 리샘플링 커널과 투명 배경을 선택합니다. **Ctrl+,**로 설정을 열면 테마와 키·마우스 동작을 바꿀 수 있습니다. 확장 코덱과 배열 모듈은 필요할 때 불러옵니다. [지원 형식과 제한](docs/FORMATS.md)

## Build

Windows x64에서는 Rust stable(MSVC), Visual Studio의 C++ 데스크톱 개발 도구, Windows SDK, CMake, Ninja 및 PowerShell 7이 필요합니다.

```powershell
git clone https://github.com/kygwow/IVAView.git
Set-Location IVAView
./build.ps1
./IVAView.exe
```

첫 빌드는 외부 코덱 소스를 내려받아 해시를 검사합니다. 실행 파일을 옮길 때는 `Codecs` 폴더와 `IVAThumb.dll`을 함께 옮기세요. 선택 사항인 IVA Analysis 연동은 별도 설치 시에만 작동합니다.

Apple Silicon Mac에서는 `bash build.sh`를 사용합니다. 실제 Mac의 Finder, Metal 및 DMG 동작은 검증이 남아 있습니다.

[빌드·검증 안내](docs/BUILD.md) · [외부 구성 요소](THIRD_PARTY.md) · [연구실](https://iilab.io/)

**Settings → About → Check for updates**를 누르면 최신 공개 [릴리스](https://github.com/kygwow/IVAView/releases)를 확인합니다. 자동 확인, 다운로드 및 설치는 하지 않습니다.

## 피드백과 개인정보

[문제 신고](https://github.com/kygwow/IVAView/issues/new/choose) 시 운영체제, 빌드 버전, 재현 순서를 알려주세요. 가능하면 합성 예제를 사용하세요. 화면 캡처와 [로컬 로그](docs/FORMATS.md#diagnostics-and-updates)에 이름, 경로, 미공개 연구 데이터가 남아 있는지 확인한 뒤 공유하세요. 앱은 오류 보고서를 자동 전송하지 않습니다.

## 라이선스

IVA View 자체 코드는 [Apache License 2.0](LICENSE)을 따릅니다. [외부 라이브러리와 코덱](THIRD_PARTY.md)에는 각각의 라이선스가 적용됩니다. 별도 앱인 IVA Analysis는 이 저장소에 포함되지 않습니다.
