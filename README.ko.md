<p align="center"><img src="src/icon.png" width="88" alt="IVA View"></p>
<h1 align="center">IVA View</h1>
<p align="center"><strong>과학 이미지와 다차원 배열을 탐색하는 독립형 데스크톱 뷰어</strong></p>
<p align="center">
  <a href="#array-view">Array View</a> ·
  <a href="#image-view">Image View</a> ·
  <a href="LICENSE">Apache 2.0</a> ·
  <a href="#build">빌드 방법</a> ·
  <a href="docs/FORMATS.md">지원 형식</a> ·
  <a href="README.md">English</a>
</p>

**IVA View**는 16비트 이미지와 현미경 스택, 다차원 배열을 한 창에서 살펴볼 수 있는 데스크톱 뷰어입니다. 파일을 창에 끌어 놓으면 바로 열립니다. MATLAB이나 Python을 따로 설치할 필요가 없습니다.

이미지에서 관심 있는 지점을 클릭하면 픽셀값을 읽을 수 있습니다. 배열을 열면 같은 단면을 이미지와 숫자 표로 번갈아 보거나, 행과 열을 골라 그래프로 그릴 수 있습니다.

현재는 [Windows x64에서 소스를 빌드](#build)해 사용할 수 있습니다. Apple Silicon Mac에서 실행을 검증한 뒤 설치 파일을 배포할 예정입니다.

## Array View

**MAT · NPY · NPZ · HDF5 · CSV · TSV**

배열을 열면 **Array Workspace**에 변수 이름, 값, 크기와 자료형이 표시됩니다. MATLAB 구조체와 셀은 목록에서 펼쳐 내부 배열을 찾을 수 있습니다. **M**을 누르면 이 목록을 숨기거나 다시 엽니다.

| **Image** · 색으로 값의 분포를 봅니다 | **Matrix** · 같은 단면의 수치를 비교합니다 |
| --- | --- |
| ![배열의 단면과 색상 눈금](docs/images/array-image.png) | ![행과 열 번호가 표시된 수치 표](docs/images/array-matrix.png) |
| **Line** · 행이나 열을 따라 값의 변화를 봅니다 | **Scatter** · 두 변수의 관계를 살펴봅니다 |
| ![인덱스에 따른 값의 변화](docs/images/array-line.png) | ![두 행을 X와 Y로 지정한 산점도](docs/images/array-scatter.png) |

**Matrix**에서는 셀을 드래그하거나 행·열 번호를 클릭해 범위를 선택합니다. **Ctrl+C**를 누르면 선택한 수치를 스프레드시트에 붙여 넣을 수 있습니다. 기본 설정에서는 행이나 열이 8개 이하인 단면을 표로 엽니다. **Settings → Arrays**에서 이 기준을 바꾸거나 자동 전환을 끌 수 있습니다.

**Permute**로 가로축과 세로축에 놓을 차원을 선택하고 나머지 차원을 따라 단면을 넘길 수 있습니다. 복소수 배열은 진폭, 위상, 실수부, 허수부로 나누어 봅니다. 대용량 MAT v7.3과 HDF5 파일에서는 선택한 단면을 필요할 때 읽습니다.

## Image View

일반 사진부터 16비트·부동소수점 TIFF, OME-TIFF, ImageJ 스택까지 열 수 있습니다. 도구가 이미지 위에 겹쳐 열리므로 패널을 열고 닫아도 보고 있던 위치가 그대로 유지됩니다.

![깊이와 시간, RGB 배율, 히스토그램을 한곳에서 조절하는 Display 패널](docs/images/view.png)

### 밝기와 색상 조절

오른쪽 가장자리에 마우스를 올리면 **Display**가 열립니다. **Tab**으로 패널을 고정하거나 해제합니다. 과학 이미지에서는 상세 설정이 바로 보이고, 일반 사진에서는 **Expand**를 누르면 나타납니다.

16비트 이미지가 너무 어둡거나 밝으면 **A**로 표시 범위를 자동 조절하세요. 히스토그램을 보면서 **Low**와 **High**를 조절하면 관심 있는 밝기 구간의 차이가 더 잘 보입니다. 표시 범위를 바꿔도 원본 픽셀값은 유지됩니다.

**RGB balance**는 빨강·초록·파랑의 표시 비율을 조절합니다. 형광 채널을 따로 기록한 OME-TIFF에서는 **Composite channels**로 채널마다 색과 밝기 범위를 정해 겹쳐 볼 수 있습니다.

### 깊이와 시간에 따른 변화

축 정보가 있는 스택에서는 깊이 **Z**, 채널 **C**, 시간 **T**를 독립적으로 선택할 수 있습니다. 같은 깊이에서 시간에 따른 변화를 보려면 Z를 고정하고 T만 움직이세요.

**Permute**에서 XY, XZ, YZ 단면과 각 단면의 전치 방향을 선택할 수 있습니다. **Pixels**는 각 픽셀을 정사각형으로 표시합니다. **Physical**은 픽셀 간격과 단면 간격을 반영해 두 축의 길이를 같은 물리적 척도로 보여 줍니다. 파일에 간격 정보가 없으면 **Spacing**에 X·Y·Z 간격을 µm 단위로 입력하세요. 직접 입력한 값은 현재 파일을 보는 동안만 적용됩니다.

## 파일 탐색과 기본 조작

| 할 일 | 기본 조작 |
| --- | --- |
| 폴더와 썸네일 보기 | 왼쪽 가장자리에서 폴더 트리를 엽니다. **Grid ›** 또는 **Ctrl+G**로 폴더 옆에 썸네일을 펼칩니다. |
| 같은 폴더의 파일 넘기기 | **← / →**로 파일을 바꿉니다. 마우스를 아래쪽으로 옮기거나 **T**를 누르면 썸네일이 나타납니다. 스택은 여러 장이 겹쳐 보입니다. |
| 스택 탐색과 재생 | 휠로 단면을 넘기고 **Space**로 재생하거나 멈춥니다. |
| 배율과 화면 크기 조절 | **Ctrl+휠**로 확대·축소합니다. **1**은 원본 배율, **F**는 창에 맞춤입니다. 휠 버튼을 클릭하면 전체 화면으로 전환합니다. |
| 즐겨찾기 관리 | **Favorites → + Current**로 폴더를 추가하고 **Edit**에서 이름과 순서를 바꾸거나 삭제합니다. |
| ZIP 안의 이미지 보기 | **Ctrl+O**로 ZIP을 열고 상단 목록이나 **← / →**로 이미지를 고릅니다. 선택한 파일만 임시로 압축 해제합니다. |

우클릭 메뉴에서 확대·축소 방식과 투명 이미지의 배경을 선택합니다. **Ctrl+,**로 설정을 열면 테마와 키보드·마우스 동작을 바꿀 수 있습니다. Windows에서 카메라 RAW, PSD, EXR 등 확장 형식에 필요한 코덱은 해당 파일을 열 때 불러옵니다. [지원 형식과 제한](docs/FORMATS.md)

### Windows 탐색기에서 TIFF 미리보기

**Settings → General → Auto contrast for TIFF thumbnails**를 켜면 탐색기에서 16비트 TIFF의 명암을 조절한 썸네일을 볼 수 있습니다. Windows가 여러 페이지로 인식하는 TIFF에는 스택 표시가 붙습니다.

썸네일과 기본 앱은 따로 설정합니다. 파일을 더블클릭해 IVA View로 열려면 **Settings → File types**에서 파일 형식을 등록한 뒤 Windows 기본 앱 설정에서 IVA View를 선택하세요.

## 현재 단면을 PNG로 저장하기

우클릭 메뉴에서 **Edit & save PNG…**를 선택합니다. 미리보기에서 필요한 영역을 드래그해 자르고, 방향과 크기, 밝기와 대비를 조절한 뒤 **Save PNG copy…**를 누릅니다.

![자르기, 회전, 출력 크기, 밝기와 대비를 조절하는 편집 화면](docs/images/edit.png)

PNG에는 현재 단면의 표시 범위, 컬러맵과 투명도가 반영됩니다. 채널당 8비트로 저장하며 다른 단면과 측정 메타데이터는 포함하지 않습니다. 수치 분석이나 단면 비교에 사용할 원본 파일은 따로 보관하세요.

## Build

Windows x64에서는 Rust stable(MSVC), Visual Studio의 C++ 데스크톱 개발 도구, Windows SDK, CMake, Ninja 및 PowerShell 7이 필요합니다.

```powershell
git clone https://github.com/kygwow/IVAView.git
Set-Location IVAView
./build.ps1
./IVAView.exe
```

처음 빌드할 때 외부 코덱 파일을 내려받아 해시를 검사합니다. 실행 파일을 옮길 때는 `Codecs` 폴더와 `IVAThumb.dll`을 함께 옮기세요. 선택 사항인 IVA Analysis 연동은 별도 설치 시에만 작동합니다.

Apple Silicon Mac에서는 `bash build.sh`를 사용합니다. 실제 Mac의 Finder, Metal 및 DMG 동작은 검증이 남아 있습니다.

[빌드·검증 안내](docs/BUILD.md) · [외부 구성 요소](THIRD_PARTY.md) · [연구실](https://iilab.io/)

**Settings → About → Check for updates**를 누르면 최신 공개 [릴리스](https://github.com/kygwow/IVAView/releases)를 확인합니다. 자동 확인, 다운로드 및 설치는 하지 않습니다.

## 피드백과 개인정보

[문제 신고](https://github.com/kygwow/IVAView/issues/new/choose) 시 운영체제, 빌드 버전, 재현 순서를 알려주세요. 화면 캡처와 [로컬 로그](docs/FORMATS.md#diagnostics-and-updates)에 이름, 경로, 미공개 연구 데이터가 남아 있는지 확인한 뒤 공유하세요. 앱은 오류 보고서를 자동 전송하지 않습니다.

## 라이선스

IVA View 자체 코드는 [Apache License 2.0](LICENSE)을 따릅니다. [외부 라이브러리와 코덱](THIRD_PARTY.md)에는 각각의 라이선스가 적용됩니다. 별도 앱인 IVA Analysis는 이 저장소에 포함되지 않습니다.
