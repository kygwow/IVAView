<p align="center"><img src="src/icon.png" width="88" alt="IVA View"></p>
<h1 align="center">IVA View</h1>
<p align="center"><strong>과학 이미지와 다차원 배열을 탐색하는 독립형 데스크톱 뷰어</strong></p>
<p align="center">
  <a href="#array-view">Array View</a> ·
  <a href="#image-view">Image View</a> ·
  <a href="#build">Build</a> ·
  <a href="docs/FORMATS.md">Formats</a> ·
  <a href="README.md">English</a>
</p>

**배열에서 패턴을 찾고, 같은 위치의 숫자를 확인하세요.** 파일을 창에 놓으면 이미지와 수치 표, 그래프를 오갈 수 있습니다. Python, MATLAB, 별도 분석 앱 없이 실행합니다.

Windows x64용 소스 빌드를 지원합니다. Apple Silicon용 macOS 빌드는 실험 단계입니다. [라이선스](LICENSE)를 먼저 확인하세요.

## Array View

MATLAB이나 Python을 실행하지 않고 **MAT · NPY · NPZ · HDF5 · CSV · TSV** 파일을 엽니다. **M**으로 변수 목록을 열고, 관심 있는 배열을 선택해 네 가지 보기로 살펴보세요.

| Image · 색으로 보는 단면 | Matrix · 같은 단면의 원본 수치 |
| --- | --- |
| ![나선형 신호의 첫 번째 단면과 컬러바](docs/images/array-image.png) | ![같은 intensity 배열의 첫 번째 단면을 숫자로 표시한 표](docs/images/array-matrix.png) |
| **Line · 한 행의 강도 변화** | **Scatter · 2×N 좌표의 분포** |
| ![단면의 한 행을 따라 표시한 신호](docs/images/array-line.png) | ![두 행을 X와 Y로 사용하는 좌표 121쌍](docs/images/array-scatter.png) |

**직접 열어 보기** · [spiral.mat](https://github.com/kygwow/IVAView/raw/refs/heads/main/docs/examples/spiral.mat) · [profile.csv](https://github.com/kygwow/IVAView/raw/refs/heads/main/docs/examples/profile.csv)

1. 합성 예제 `spiral.mat`에서 `intensity`를 선택합니다. **Image**로 192 × 192 × 5 배열의 단면을 넘기고 **Matrix**에서 행·열 또는 범위를 선택해 복사합니다.
2. `profile.csv`를 **Line**으로 열면 첫 단면의 한 행을 정규화한 신호가 보입니다. MAT 파일의 `na_design`을 **Scatter**로 열면 두 행이 X와 Y가 됩니다.

중첩된 MATLAB 구조체와 셀을 탐색하고, 축 순서를 바꾸거나 복소수의 진폭·위상·실수부·허수부를 전환할 수 있습니다. 대용량 MAT v7.3과 HDF5는 선택한 단면을 읽습니다. [지원 형식과 제한](docs/FORMATS.md)

## Image View

![IVA View에서 3채널 합성 OME-TIFF를 열고 색상과 히스토그램을 확인하는 화면](docs/images/view.png)

*합성 데이터의 경계, 중심, 점 신호를 각각 다른 색으로 표시한 모습입니다. 채널을 끄거나 밝기 범위를 바꿔도 원본 픽셀은 그대로 유지됩니다.*

탐색기에서 이미지를 열고 **Tab**을 누르면 히스토그램과 표시 범위, 메타데이터가 나타납니다. 마우스를 왼쪽 가장자리로 옮기면 폴더가, 아래로 옮기면 같은 폴더의 썸네일이 보입니다. 패널을 열어도 보고 있던 지점이 밀리지 않습니다.

**Ctrl+O**로 ZIP을 열거나 창에 끌어 놓으면 상단 목록과 이전·다음 파일 단축키로 내부 이미지를 탐색할 수 있습니다. 우클릭 메뉴에서 **Edit & save PNG…**를 선택하면 현재 프레임을 드래그로 자르고 회전, 밝기, 대비, 크기를 조절해 새 8비트 PNG로 저장합니다.

| 자료 | 이렇게 살펴보세요 |
| --- | --- |
| 16비트 또는 부동소수점 TIFF | 밝기 범위를 조절해 어두운 구조를 찾고 픽셀값을 확인합니다. |
| OME-TIFF와 ImageJ 스택 | 단면을 넘겨 봅니다. 지원되는 OME 스택에서는 Z·C·T 축을 탐색하고 채널별 색과 밝기를 조절합니다. |

우클릭으로 표시 설정과 리샘플링 커널을 선택합니다. **A**로 표시 범위를 자동 조절하고 **1**로 원본 배율, **F**로 화면 맞춤을 선택합니다. 이미지 디코더와 배열 모듈은 필요한 형식을 열 때 불러옵니다. [조작과 데이터 형식](docs/FORMATS.md)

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

[빌드·검증 안내](docs/BUILD.md) · [외부 구성 요소](THIRD_PARTY.md) · [버그 신고](https://github.com/kygwow/IVAView/issues) · [연구실](https://iilab.io/)

업데이트는 **Settings → About → Check for updates** 또는 [Releases](https://github.com/kygwow/IVAView/releases)에서 확인하세요. 공개된 패키지가 없으면 위 방법으로 직접 빌드합니다. 앱은 업데이트를 자동으로 내려받지 않습니다.
