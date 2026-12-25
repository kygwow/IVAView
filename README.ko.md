<p align="center"><img src="src/icon.png" width="64" alt="IVA View"></p>
<h1 align="center">IVA View</h1>
<p align="center"><strong>현미경 스택과 다차원 배열까지 지원하는 빠른 범용 이미지 뷰어</strong></p>
<p align="center">
  <a href="https://github.com/kygwow/IVAView/releases">다운로드</a> ·
  <a href="#image-view">Image View</a> ·
  <a href="#scientific-images">과학 이미지</a> ·
  <a href="#array-view">Array View</a> ·
  <a href="docs/GUIDE.ko.md">사용 안내서 · 지원 명세</a> ·
  <a href="docs/FORMATS.md">지원 형식</a> ·
  <a href="#build">빌드</a> ·
  <a href="README.md">English</a>
</p>

## Image View

**Windows 확장자 연결**은 우클릭 → **Settings… → File types**에서 등록한 뒤 **Windows defaults…**에서 기본 앱을 지정합니다.

JPEG, PNG, BMP, GIF, WebP 사진과 그림을 빠르게 열어 볼 수 있습니다. 사진 한 장을 열고 **← / →**로 같은 폴더의 사진을 바로 넘겨 보세요. 마우스 휠로 원하는 부분을 확대하고, 휠 버튼을 클릭하면 전체 화면으로 전환합니다. 도구는 마우스를 가장자리로 옮길 때 사진 위에 나타나므로 보고 있던 위치가 그대로 유지됩니다.

<p align="center"><img src="docs/images/photo.png" width="360" alt="풍경 사진과 간편한 Display 패널"></p>

- **왼쪽**에서 폴더를 선택하고 **Ctrl+G**로 썸네일을 펼치면 여러 사진 중 원하는 한 장을 찾기 쉽습니다.
- **아래쪽**에서는 같은 폴더의 사진을 썸네일로 훑어보고 바로 이동할 수 있습니다.
- **오른쪽**에서는 **Display**로 원본 배율과 창 맞춤을 전환합니다. **Tab**으로 패널을 고정하고 **Expand**로 밝기와 색상 설정을 펼칠 수 있습니다.

ZIP 파일도 미리 풀어 둘 필요 없이 안에 있는 이미지를 바로 넘겨 볼 수 있습니다. Windows에서는 카메라 RAW, PSD, EXR 등에 필요한 확장 코덱을 해당 파일을 열 때만 불러옵니다.

## Scientific Images

16비트 TIFF나 부동소수점 TIFF가 너무 어둡게 보이면 **A**를 눌러 표시 범위를 자동으로 맞추세요. **Display**에서 히스토그램을 보며 **Low**와 **High**를 좁히면 미세한 밝기 차이가 드러납니다. 화면의 명암을 바꾼 뒤에도 픽셀을 클릭하면 원본 값을 읽을 수 있습니다.

<p align="center"><img src="docs/images/view.png" width="360" alt="RGB 스택의 깊이와 시간, 색상 배율, 히스토그램"></p>

**OME-TIFF와 ImageJ 스택**에서는 휠로 단면을 넘기고 **Space**로 재생합니다. 축 정보가 있으면 깊이 **Z**, 채널 **C**, 시간 **T**를 따로 선택할 수 있습니다. RGB 이미지는 색상별 배율을 조절하고, 형광 채널을 따로 기록한 OME-TIFF는 채널별 색과 밝기 범위를 지정해 합성할 수 있습니다.

**Permute**에서 XY, XZ, YZ 단면을 선택합니다. **Pixels**는 픽셀을 정사각형으로 표시하고, **Physical**은 픽셀과 단면 사이의 실제 간격을 반영합니다. 간격 정보가 없으면 **Spacing**에 X·Y·Z 값을 µm 단위로 입력하세요.

## Array View

MATLAB이나 Python을 실행하지 않고 **MAT · NPY · NPZ · HDF5 · CSV · TSV** 파일을 열 수 있습니다. **M**으로 변수 목록을 열고 배열을 선택하세요. 이미지에서 찾은 부분을 같은 단면의 숫자 표에서 확인하거나, 행과 열을 골라 그래프로 그릴 수 있습니다.

| Image | Matrix | Line | Scatter |
| --- | --- | --- | --- |
| <img src="docs/images/array-image.png" width="164" alt="컬러맵과 단면"> | <img src="docs/images/array-matrix.png" width="164" alt="행과 열의 수치"> | <img src="docs/images/array-line.png" width="164" alt="선 그래프"> | <img src="docs/images/array-scatter.png" width="164" alt="산점도"> |

**Matrix**에서는 셀을 드래그하거나 행·열 번호를 클릭한 뒤 **Ctrl+C**로 수치를 복사합니다. 중첩된 MATLAB 구조체와 셀을 펼쳐 내부 배열을 찾고, 복소수의 진폭·위상·실수부·허수부를 전환할 수 있습니다. 대용량 MAT v7.3과 HDF5 파일에서는 선택한 단면을 필요할 때 읽습니다.

**IVA Analysis**는 이미지 분석을 위한 별도 앱으로, 추후 공개할 예정입니다. IVA View는 독립적으로 사용할 수 있습니다.

<details>
<summary>간단한 편집과 설정</summary>

우클릭 메뉴의 **Edit & save PNG…**에서 자르기, 회전, 크기, 밝기와 대비를 조절하고 현재 단면을 채널당 8비트 PNG로 저장합니다. **Ctrl+,**에서 테마, 키보드·마우스 동작, Windows 파일 연결과 TIFF 썸네일을 설정합니다.

</details>

## Build

<details>
<summary>Windows 및 macOS 빌드 방법</summary>

Windows x64에서는 Rust stable(MSVC), Visual Studio의 C++ 데스크톱 개발 도구, Windows SDK, CMake, Ninja 및 PowerShell 7이 필요합니다.

```powershell
git clone https://github.com/kygwow/IVAView.git
Set-Location IVAView
./build.ps1
./IVAView.exe
```

처음 빌드할 때 외부 코덱 파일을 내려받아 해시를 검사합니다. 실행 파일을 옮길 때는 `Codecs` 폴더와 `IVAThumb.dll`을 함께 옮기세요. 선택 사항인 IVA Analysis 연동은 별도 설치 시에만 작동합니다.

Apple Silicon Mac에서는 `bash build.sh`, Linux x86-64에서는 `bash packaging/linux.sh`로 빌드합니다. 두 플랫폼의 지원은 실험 단계입니다. [Linux 실행 환경과 사용법](docs/GUIDE.ko.md#linux에서-시작하기)을 확인하세요.

[빌드·검증 안내](docs/BUILD.md) · [외부 구성 요소](THIRD_PARTY.md) · [연구실](https://iilab.io/)

</details>

## 피드백과 개인정보

[Code signing policy](CODE_SIGNING.md) · [개인정보 처리방침](PRIVACY.md) · [다운로드](https://github.com/kygwow/IVAView/releases) · [제거 방법](docs/FORMATS.md#uninstall)

[문제 신고](https://github.com/kygwow/IVAView/issues/new/choose) 시 운영체제, 빌드 버전, 재현 순서를 알려주세요. 화면 캡처와 [로컬 로그](docs/FORMATS.md#diagnostics-and-updates)에 이름, 경로, 미공개 연구 데이터가 남아 있는지 확인한 뒤 공유하세요. 앱은 오류 보고서를 자동 전송하지 않습니다.

## 라이선스

IVA View 자체 코드는 [Apache License 2.0](LICENSE)을 따릅니다. [외부 라이브러리와 코덱](THIRD_PARTY.md)에는 각각의 라이선스가 적용됩니다.

[IVA Design 0.2 · A+ Satin](DESIGN.md)
