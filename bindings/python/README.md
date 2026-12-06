# no-more-cn-in-ko · Python

```python
import no_more_cn_in_ko as hanja

text = hanja.convert("學校 学校 音乐 娱乐")
assert text == "학교 학교 음악 오락"
```

공개 함수는 `convert(text: str) -> str` 하나입니다. Go·JS와 같은 Rust 코어와 사전을
직접 호출하므로, 별도의 WASM 실행기나 런타임 Python 의존성이 필요하지 않습니다.
내부 사전은 처음 사용할 때 한 번 초기화합니다. 변환 중에는 GIL을 해제합니다.

CPython 3.9 이상을 지원합니다. 미등록 글자와 한글·영문·이모지는 원문을 유지합니다.
입력은 UTF-8 16 MiB까지이며, 고립된 서로게이트는 거부합니다.
언어 설정 확인·한자 검사·스트리밍 조립은 앱에서 처리합니다.

PyPI에서 설치합니다.

```sh
python -m pip install no-more-cn-in-ko
```

Windows x64, macOS Intel·Apple Silicon, Linux(glibc 2.17 이상) x64·ARM64용 wheel을
제공합니다. 해당 환경에서는 Rust 없이 설치할 수 있으며, 다른 환경에서 소스 빌드할 때는
Rust가 필요합니다.

개발 환경에서는 이 디렉터리에서 가상 환경을 만든 뒤 실행합니다.

```sh
python -m pip install 'maturin>=1.16,<2'
maturin develop --release
python -m unittest discover -s tests -v
```

미리 빌드한 wheel은 Rust 없이 설치할 수 있습니다. 전체 사용법은
[프로젝트 README](https://github.com/keonho-kim/no-more-cn-in-ko#readme)를 참고하세요.
저장소 시크릿 `PYPI_API_TOKEN`을 등록하면 `PyPI 배포` 워크플로로 게시할 수 있습니다.
코드는 MIT이며 재배포할 때 `THIRD_PARTY_NOTICES.txt`를 함께 포함합니다.
