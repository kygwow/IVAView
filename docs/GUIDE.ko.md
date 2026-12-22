# IVA View 사용 안내서

**0.6.0 Beta 3** · [공개된 버전 다운로드](https://github.com/kygwow/IVAView/releases) · [지원 형식](#지원-형식) · [단축키](#단축키) · [English reference](FORMATS.md)

IVA View는 사진을 빠르게 넘겨 보고, 현미경 스택의 단면과 다차원 배열의 원본 값을 확인할 수 있는 데스크톱 뷰어입니다.

## Windows 설치와 업데이트

Beta 3부터 **Setup**과 **Portable** 중 하나를 사용합니다. 두 패키지 모두 코덱을 포함합니다. 설치형은 사용자 계정의 `%LOCALAPPDATA%\Programs\IVA\View`에 설치되고 시작 메뉴에 표시됩니다. 기존 IVA 폴더의 파일 연결과 TIFF 미리보기는 등록된 경우에만 새 경로로 옮깁니다.

**Settings → About → Check for updates**에서 새 버전을 확인합니다. 베타도 받으려면 **Include beta releases**를 켭니다. 설치형에서 **Download**로 내려받아 검증한 후 다른 IVA View 창을 닫고 **Install and restart**를 누르세요. 포터블은 새 폴더에 압축을 풀어 확인한 후 기존 위치의 파일을 교체합니다.

설치형은 **Settings → About → Uninstall IVA View** 또는 Windows의 **설치된 앱**에서 제거합니다. 기존 설정과 즐겨찾기를 남길 수 있습니다. IVA Analysis와 공유하는 상위 폴더는 삭제하지 마세요.

## Windows 파일 연결

**이미지 위에서 우클릭 → Settings… → File types**로 들어갑니다. 설정은 `Ctrl+,`로도 열 수 있습니다.

1. **실행할 폴더를 먼저 정합니다.** 설치형은 시작 메뉴에서 실행합니다. 포터블은 ZIP을 모두 풀고 `IVAView.exe`를 실행합니다. 코덱은 이미 들어 있습니다. 실행 파일과 `Codecs` 폴더, `IVAThumb.dll`을 함께 두세요.
2. **확장자를 등록합니다.** 아래 표에서 원하는 방법을 하나 선택합니다. 이 단계에서 현재 사용자 계정의 ‘연결 프로그램’ 목록에 IVA View가 추가됩니다.
3. **기본 앱을 지정합니다.** **Windows defaults…**를 눌러 Windows 설정에서 원하는 확장자의 기본 앱을 **IVA View**로 선택합니다. 등록만 하면 기존 기본 앱이 유지됩니다.
4. 탐색기에서 해당 확장자의 파일을 더블클릭해 확인합니다. 한 번만 열 때는 파일을 우클릭하고 **연결 프로그램 → IVA View**를 선택합니다.

| 원하는 동작 | File types에서 선택할 항목 |
| --- | --- |
| 지원 확장자 전체 등록 | **Register all**을 누르면 즉시 등록됩니다. |
| TIFF만 등록 | **TIFF → Apply selection**을 누릅니다. OME-TIFF와 ImageJ TIFF도 `.tif`, `.tiff`를 사용합니다. |
| MAT와 NPY만 등록 | **None**으로 선택을 비우고 **Arrays**를 펼쳐 `.mat`, `.npy`를 체크한 뒤 **Apply selection**을 누릅니다. |
| 기존 등록에 일부만 추가 | 기존 체크를 유지하고 필요한 항목을 더 체크한 뒤 **Apply selection**을 누릅니다. |
| 등록 해제 | Windows에서 대체 기본 앱을 먼저 지정한 뒤 **None → Remove registration**을 누릅니다. |

**탐색기 TIFF 미리보기**는 별도 기능입니다. **Settings → General → Auto contrast for TIFF thumbnails**를 켜면 현재 사용자 계정에 TIFF 썸네일 공급자가 등록됩니다. 앱을 옮기거나 삭제하기 전에 이 옵션을 끄세요.

## Mac에서 시작하기

Apple Silicon과 macOS 14 이상을 대상으로 한 실험 버전입니다. DMG를 열어 **IVA View**를 **Applications**로 복사한 뒤 실행합니다. Windows의 **File types** 탭은 Mac에 표시되지 않습니다.

> 현재 Windows 실행 파일은 미서명이며 Mac 앱에는 임시 서명만 적용되어 있습니다. 다운로드 검증 방법과 Mac 실행 시 유의 사항은 [릴리스 안내](https://github.com/kygwow/IVAView/releases)를 확인하세요.

## Linux에서 시작하기

Linux x86-64 실험판은 Ubuntu 22.04의 가상 X11 화면과 Mesa Vulkan 환경에서 검증했습니다. 실행에 Vulkan 드라이버가 필요합니다. 파일 선택 창에는 데스크톱 포털, 수동 업데이트 확인에는 `curl`을 사용합니다. [직접 빌드하는 방법](BUILD.md#linux-x86-64)도 제공합니다.

압축 파일이 있는 폴더에서 다음 명령을 실행합니다.

```bash
tar -xzf IVA-View-Linux-x86_64.tar.gz
./IVAView/iva-view
```

경로를 인자로 주면 파일을 바로 엽니다. 예를 들어 `./IVAView/iva-view "./data/sample.mat"`처럼 실행합니다. 배열 파일을 읽을 때 필요한 `Codecs` 폴더를 실행 파일과 함께 두세요. 설치 프로그램이나 시스템 기본 앱 변경은 없습니다. 삭제하려면 앱을 종료한 뒤 압축을 푼 폴더를 제거합니다.

Linux에서는 JPEG, PNG, BMP, ICO, TIFF와 GIF, WebP, APNG, SVG, EXR 및 배열 형식을 지원합니다. 아래 Windows 표의 HEIC·HEIF, AVIF, JPEG XL, PSD, 카메라 RAW 디코더와 탐색기 통합은 Linux 빌드에 포함되지 않습니다.

## 화면 배율과 해상도

창을 처음 열 때 모니터의 배율과 해상도에 맞춰 크기를 정합니다. **Settings → General → Remember window size and position**을 켜면 저장한 창 크기를 모니터 배율에 맞춰 복원합니다.

- `1`은 기본 픽셀 모드에서 이미지 한 픽셀을 화면 한 픽셀에 맞춥니다. 창 크기를 바꿔도 이 배율을 유지합니다.
- `F`는 창에 맞춰 이미지 전체를 표시합니다. 화면이 좁으면 **Display**나 배열 작업창을 닫아 공간을 확보하세요.

## 사진 탐색

| 위치 | 기능 |
| --- | --- |
| 왼쪽 가장자리 | 폴더와 즐겨찾기를 탐색합니다. **Grid ›** 또는 `Ctrl+G`로 트리 오른쪽에 썸네일 격자를 펼칩니다. 방향키로 선택한 뒤 `Enter`로 열고 `Esc`로 닫습니다. |
| 아래쪽 가장자리 | 같은 폴더의 썸네일을 훑고 원하는 사진으로 이동합니다. |
| 오른쪽 가장자리 | **Display**에서 배율과 표시 범위를 조절합니다. `Tab`으로 패널을 고정하거나 해제합니다. 일반 사진은 **Expand**를 눌러 세부 조절을 펼칩니다. |
| 우클릭 | **Resize / Resampling**에서 Nearest, Bilinear, Bicubic, Magic M3, Lanczos 3 중 화면 확대·축소 방식을 선택합니다. |

ZIP을 창에 끌어다 놓으면 압축을 미리 풀지 않고 내부 이미지를 넘겨 볼 수 있습니다. ZIP은 일괄 확장자 등록에서 제외됩니다.

## 현미경 이미지와 스택

**16비트 TIFF가 너무 어둡게 보일 때** `A`를 눌러 현재 단면의 표시 범위를 자동으로 맞춥니다. **Display**에서 히스토그램을 보며 **Low**와 **High**를 조절하고, 이미지의 한 점을 클릭해 원본 값을 읽습니다.

- **스택 탐색** — 휠로 단면을 넘기고 `Space`로 재생합니다. OME 축 정보가 있으면 깊이 Z, 채널 C, 시간 T를 각각 탐색합니다. RGB 한 장에 색상이 함께 기록된 경우에는 독립 채널 대신 RGB 배율을 조절합니다.
- **단면 전환** — 크기가 일정한 Z 스택에서 **Display → Permute**로 XY, XZ, YZ 단면을 선택합니다. 첫 글자가 가로축입니다. XZ와 YZ는 여러 단면을 읽으므로 처음 열 때 시간이 더 걸릴 수 있습니다.
- **실제 비율** — **Pixels**는 정사각형 픽셀로 표시합니다. **Physical**은 복셀 간격을 반영합니다. 메타데이터가 없으면 **Spacing**에 X·Y·Z 간격을 µm로 입력하세요. 직접 입력한 값은 현재 파일에만 적용됩니다.

## 배열과 행렬

MATLAB이나 Python을 실행하지 않고 파일을 엽니다. `M`을 눌러 **Array Workspace**를 표시하고 변수나 중첩 필드를 선택합니다.

| 보기 | 용도 |
| --- | --- |
| **Image** | **Permute**에서 Y(행), X(열), Z와 나머지 차원의 인덱스를 선택합니다. 컬러바와 표시 범위를 조절합니다. |
| **Matrix** | 셀을 드래그하거나 행·열 번호를 클릭해 선택합니다. `Ctrl+C`로 복사하면 스프레드시트에 붙여 넣을 수 있습니다. |
| **Line** | 행 또는 열을 계열로 선택해 신호의 변화를 확인합니다. |
| **Scatter** | X와 Y 좌표 쌍의 분포를 확인합니다. |

기본 설정에서는 표시할 두 축 중 하나라도 길이가 8 이하면 **Matrix**가 열립니다. **Settings → Arrays**에서 기준을 바꾸거나 자동 전환을 끌 수 있습니다. 보기를 직접 선택하면 같은 파일 안에서 변수를 바꿔도 선택이 유지됩니다.

복소수 배열은 진폭, 위상(라디안), 실수부, 허수부로 전환할 수 있습니다. MATLAB 차원 번호는 1부터, 이미지 픽셀 좌표는 0부터 시작합니다. 긴 그래프는 일부 점만 표시할 수 있으므로 좁은 피크는 **Matrix**에서 확인하세요.

## 지원 형식

아래 확장자는 Windows **File types**의 분류를 따릅니다. Mac의 일부 이미지 형식은 시스템 ImageIO 지원에 따라 달라집니다.

| 분류 | 확장자 | 지원 범위 |
| --- | --- | --- |
| Common | `.jpg` `.jpeg` `.png` `.bmp` `.ico` | 일반 사진과 그림 |
| Common | `.tif` `.tiff` | 16비트, 부동소수점 TIFF, 호환되는 OME-TIFF와 ImageJ 스택 |
| Extended | `.webp` `.gif` `.svg` `.apng` `.heic` `.heif` `.avif` `.jxl` `.psd` `.exr` | Windows는 필요할 때 확장 코덱을 불러옵니다. PSD는 합성 화면을 표시합니다. |
| Camera RAW | `.dng` `.cr2` `.cr3` `.crw` `.nef` `.nrw` `.arw` `.sr2` `.srf` `.raf` `.orf` `.rw2` `.pef` `.srw` `.3fr` `.iiq` `.mos` `.erf` `.kdc` `.dcr` `.mef` `.mrw` `.rwl` `.x3f` `.raw` | 카메라 RAW를 현상한 이미지로 표시합니다. 기종별 지원 여부는 다를 수 있습니다. |
| Arrays | `.mat` | Level 5 계열의 수치 배열·구조체·셀과 v7.3의 HDF5 기반 배열. v4와 희소행렬은 지원하지 않습니다. |
| Arrays | `.npy` `.npz` | NumPy 수치 배열. 객체와 pickle은 읽지 않습니다. 압축 해제 후 배열당 최대 512 MiB입니다. |
| Arrays | `.h5` `.hdf5` `.hdf` | HDF5 그룹의 수치 데이터셋. MAT v7.3과 HDF5는 필요한 단면을 요청해 읽습니다. |
| Arrays | `.csv` `.tsv` | UTF-8 직사각형 숫자 표. 헤더는 선택 사항이며 빈 칸과 NA는 결측값입니다. |
| 직접 열기 | `.zip` | 무압축·Deflate 방식. 이미지당 압축 해제 후 최대 512 MiB이며 암호화·중첩 압축은 지원하지 않습니다. |

## 단축키

macOS에서는 아래 표의 `Ctrl` 대신 `⌘`를 사용합니다. `Control`을 누른 채 클릭하면 우클릭 메뉴가 열립니다. 전체 화면 전환은 macOS에서 `Control+⌘+F`, Windows에서 `F11`입니다.

`F1`은 현재 키와 마우스 설정을 보여 줍니다. `Esc`는 열린 메뉴나 설정창을 먼저 닫습니다. 전체 화면에서 창으로 돌아올 때도 `Esc`를 사용하세요.

| 기본 조작 | 기능 |
| --- | --- |
| `←` / `→` | 이전 / 다음 파일 |
| 휠 / `Ctrl` + 휠 | 사진 확대·축소 또는 스택 이동 / 포인터 중심 확대·축소 |
| `F` / `1` / 휠 클릭 | 창 맞춤 / 원본 배율 / 전체 화면 |
| `Tab` / `T` / `Ctrl+G` | Display 고정 / 썸네일 / 폴더 격자 |
| `A` / `R` / `C` | 자동 범위 / 전체 범위 / 컬러맵 전환 |
| `M` / `Space` | 배열 작업창 / 스택 재생 |
| `Ctrl+,` | 설정 열기. **Key mapping**에서 탐색 키와 마우스 동작을 변경합니다. |

**편집과 저장**은 우클릭 → **Edit & save PNG…**에서 합니다. 영역을 드래그해 자르고 회전, 크기, 밝기와 대비를 조절할 수 있습니다. 저장 파일은 현재 화면의 한 단면을 담은 **8비트 PNG**입니다. 원본 정밀도, 다른 단면과 과학 메타데이터는 보존되지 않으니 분석용 원본은 따로 유지하세요.

[세부 사양](FORMATS.md) · [삭제 방법](FORMATS.md#uninstall) · [개인정보 처리방침](../PRIVACY.md) · [문제 신고](https://github.com/kygwow/IVAView/issues/new/choose)
