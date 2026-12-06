<div align="center">

# no-more-cn-in-ko

**한국어 앱에 섞인 한자, 익숙한 한글로.**

한국어권 애플리케이션을 위한 경량 한자음 변환 라이브러리<br>
Rust로 만들고, Go · Node.js · 웹 · Python에서 사용합니다.

<p>
  <a href="https://github.com/keonho-kim/no-more-cn-in-ko/actions/workflows/ci.yml"><img src="https://github.com/keonho-kim/no-more-cn-in-ko/actions/workflows/ci.yml/badge.svg" alt="자동 검증 상태"></a>
  <a href="https://www.npmjs.com/package/no-more-cn-in-ko"><img src="https://img.shields.io/npm/v/no-more-cn-in-ko?logo=npm&label=npm" alt="npm 버전"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/라이선스-MIT-16886b" alt="MIT 라이선스"></a>
  <a href="https://pkg.go.dev/github.com/keonho-kim/no-more-cn-in-ko/bindings/go"><img src="https://img.shields.io/badge/Go-참조_문서-007d9c?logo=go&logoColor=white" alt="Go 참조 문서"></a>
  <img src="https://img.shields.io/badge/WASM-gzip_547_KB-39424e?logo=webassembly&logoColor=white" alt="사전 포함 WASM gzip 약 547 KB">
</p>

<a href="#설치">설치</a> · <a href="#사용법">사용법</a> · <a href="#앱에-붙이기">앱에 붙이기</a> · <a href="#개발과-기여">개발과 기여</a>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="./assets/hero-dark.svg">
  <img src="./assets/hero-light.svg" alt="學校와 学校를 모두 학교로 변환합니다" width="800">
</picture>

</div>

LLM 응답이나 국한문 혼용 텍스트에 섞인 한자를 **한국 한자음으로 치환**합니다.
중국어 문장을 번역하거나 중국어 발음을 한글로 옮기지 않습니다.

- **함수 하나** — Go의 `hanja.Convert(text)`, JS의 `await hanja.convert(text)`, Python의 `hanja.convert(text)`.
- **간체·번체 지원** — 단어 사전을 먼저 찾고, 없으면 글자별 대표음을 사용합니다.
- **작은 배포물** — 사전을 포함한 gzip WASM 약 547 KB. 별도 변환 서버나 모델이 필요 없습니다.
- **자동 초기화** — 처음 사용할 때 한 번 초기화하고 사전을 재사용합니다.
- **원문 보존** — 한글·영문·숫자·이모지와 미등록 글자는 그대로 둡니다.

## 설치

### Go

Go 1.26 이상에서 설치합니다. CGO와 Rust 도구는 필요하지 않습니다.

```sh
go get github.com/keonho-kim/no-more-cn-in-ko/bindings/go@latest
```

### Node.js · 웹

Node.js 22 이상을 사용하며, WASM과 타입 선언은 패키지에 포함됩니다.

```sh
npm install no-more-cn-in-ko
```

### Python

CPython 3.9 이상을 지원합니다. **PyPI 배포 준비 중**이며, 현재는 Rust가 설치된 환경에서
저장소를 통해 설치할 수 있습니다.

```sh
python -m pip install 'git+https://github.com/keonho-kim/no-more-cn-in-ko.git#subdirectory=bindings/python'
```

Rust 없이 설치하려면 [검증 워크플로](https://github.com/keonho-kim/no-more-cn-in-ko/actions/workflows/ci.yml)의
OS에 맞는 `python-*` 아티팩트에서 `.whl` 파일을 받아 `python -m pip install /경로/파일.whl`로 설치합니다.
Windows x64, macOS Intel·Apple Silicon, Linux x64·ARM64용 wheel을 빌드합니다.
Python은 같은 Rust 코어를 직접 호출하며, 런타임 Python 의존성은 없습니다.

## 사용법

### Go

```go
import hanja "github.com/keonho-kim/no-more-cn-in-ko/bindings/go"

text, err := hanja.Convert("學校에서 音乐과 娱乐을 설명합니다.")
if err != nil {
    return err
}
// 학교에서 음악과 오락을 설명합니다.
```

### TypeScript · JavaScript

```ts
import * as hanja from 'no-more-cn-in-ko';

const text = await hanja.convert('學校에서 音乐과 娱乐을 설명합니다.');
// 학교에서 음악과 오락을 설명합니다.
```

Node.js와 브라우저에서 같은 코드를 씁니다. Vite는 WASM 파일도 함께 배포합니다.
브라우저는 gzip `DecompressionStream`을 지원해야 합니다.

### Python

```python
import no_more_cn_in_ko as hanja

text = hanja.convert("學校에서 音乐과 娱乐을 설명합니다.")
# 학교에서 음악과 오락을 설명합니다.
```

| 입력 | 출력 |
|---|---|
| `大 行` | `대 행` |
| `學校 学校` | `학교 학교` |
| `音樂 音乐` | `음악 음악` |
| `娛樂 娱乐` | `오락 오락` |
| `한국어 English 😀` | `한국어 English 😀` |

## 앱에 붙이기

**언어 설정과 호출 여부는 앱에서 결정합니다.** 한국어 UI에서 한자가 발견될 때
단어 또는 문장 전체를 한 번에 넘기면 됩니다.

```ts
import * as hanja from 'no-more-cn-in-ko';

const hasHan = /\p{Script=Han}/u;

async function displayText(text: string, language: string): Promise<string> {
  if (new Intl.Locale(language).language !== 'ko' || !hasHan.test(text)) {
    return text;
  }
  return hanja.convert(text);
}
```

Go 엔진이 TUI와 웹 UI에 응답을 제공한다면 Go에서 한 번 변환해 전달하세요.
스트리밍 응답을 모으고 변환할 경계를 정하는 일도 앱에서 처리합니다.

<details>
<summary><b>알아둘 동작과 한계</b></summary>

- 한자는 한·중·일이 공유합니다. 한자 범위 검사는 중국어 감지가 아닙니다.
- `行列`처럼 독음이 여러 개인 단어는 고정된 대표값 하나를 사용합니다.
- `音`과 `乐`를 각각 호출하면 `音乐`을 한 번에 넘긴 결과와 다를 수 있습니다.
- 코드·URL·Markdown도 일반 텍스트로 처리합니다. 보존할 영역은 앱에서 제외하세요.
- 입력 한도는 호출당 UTF-8 16 MiB입니다. 잘못된 UTF-8과 고립된 UTF-16 서로게이트는 거부합니다.
- Go 호출은 동기적으로 완료하며 동시 호출은 내부에서 직렬화합니다.
- JS는 첫 로딩을 공유하며, 초기화가 실패하면 다음 호출에서 다시 시도합니다.
- Python은 변환 중 GIL을 해제하며 여러 스레드가 같은 사전을 읽을 수 있습니다.
- WASM은 첫 사용 후 프로세스/페이지 수명 동안 재사용합니다. 선형 메모리는 처음 약 2 MiB이며 호스트 런타임의 메모리는 별도입니다.

</details>

## 개발과 기여

Rust/rustup, Node.js 22 이상, Go 1.26 이상이 필요합니다.

```sh
rustup target add wasm32-unknown-unknown
sh scripts/test.sh
```

브라우저 검증은 `bindings/ts`에서 실행합니다.

```sh
npx playwright install chromium
npm run test:browser
```

Python 개발에는 CPython 3.9 이상과 maturin이 추가로 필요합니다.
가상 환경을 활성화한 뒤 실행합니다.

```sh
python -m pip install 'maturin>=1.16,<2'
maturin develop --release --manifest-path bindings/python/Cargo.toml
python -m unittest discover -s bindings/python/tests -v
```

`npm 배포` 워크플로를 수동 실행하면 검증을 거쳐 npm에 게시합니다.
저장소 시크릿 `NPM_TOKEN`에 게시 권한이 있는 토큰을 등록해야 합니다.
이미 게시한 버전은 다시 쓸 수 없으므로 다음 배포 전 `bindings/ts/package.json`과 잠금 파일의 버전을 올립니다.

PyPI 게시에는 별도의 `PYPI_API_TOKEN` 시크릿이 필요합니다. 등록 후 `PyPI 배포` 워크플로를
수동 실행하면 전체 검증과 OS별 빌드를 마친 배포물을 PyPI에 게시합니다.

| 경로 | 역할 |
|---|---|
| `crates/core` | Rust 변환 코어와 바이너리 사전 |
| `crates/wasm` | Go와 JS가 공유하는 WASM |
| `bindings/go` · `bindings/ts` · `bindings/python` | 언어별 공개 변환 함수 |
| `tools/dictgen` · `data` | 사전 생성기, 출처, 독음 수정표 |
| `tests` | 언어 간 공통 변환 사례 |

독음을 수정하려면 `data/characters.tsv` 또는 `data/words.tsv`를 고친 뒤 재생성합니다.

```sh
cargo run --release -p dictgen -- generate
sh scripts/build.sh
```

원본 URL과 SHA-256은 `data/sources.lock.json`에 고정되어 있습니다.
생성 보고서는 `dist/dictionary-report.json`, 배포 크기는 `dist/sizes.json`에 기록합니다.
성능은 `node scripts/bench.mjs` 또는 Go 디렉터리의 `go test -run '^$' -bench . -benchmem`으로 측정합니다.

버그나 독음 수정 제안은 [이슈](https://github.com/keonho-kim/no-more-cn-in-ko/issues)로 남겨주세요.
기여 설명과 사용자 문서는 한국어로 작성합니다.

## 데이터와 라이선스

| 자료 | 용도 | 라이선스 |
|---|---|---|
| [libhangul](https://github.com/libhangul/libhangul) | 단어별 독음 | 사전 파일의 BSD-3-Clause |
| [Unicode Unihan](https://www.unicode.org/reports/tr38/) | 글자별 한자음 | Unicode License v3 |
| [OpenCC](https://github.com/BYVoid/OpenCC) | 간체·번체 대응 | Apache-2.0 |

프로젝트 코드는 [MIT](./LICENSE)입니다. 사전 데이터의 원본 라이선스는 유지됩니다.
재배포할 때 [외부 자료 고지문](./THIRD_PARTY_NOTICES.txt)을 함께 포함하세요.
