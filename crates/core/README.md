# no-more-cn-in-ko · Rust 코어

한자를 한국 한자음으로 치환하는 경량 변환 코어입니다. 사전은 바이너리로 내장되어
네트워크나 사전 재구축 없이 바로 사용합니다. 실행 의존성은 `yada` 하나입니다.

```rust
use no_more_cn_in_ko::convert;

assert_eq!(convert("學校 学校 音乐 娱乐"), "학교 학교 음악 오락");
```

단어 사전의 독음을 먼저 적용하고, 없으면 글자별 대표음을 사용합니다. 미등록 글자와
한글·영문·이모지는 원문을 유지합니다. 번역·언어 감지·문맥 분석은 수행하지 않습니다.
호출 여부와 스트리밍 조립은 앱에서 결정합니다.

프로젝트 전체 구조와 기여 안내는 [README](https://github.com/keonho-kim/no-more-cn-in-ko#readme)를 참고하세요.
코드는 MIT이며, 내장 사전에는 원본의 BSD-3-Clause·Unicode License v3·Apache-2.0이 적용됩니다.
재배포할 때 `THIRD_PARTY_NOTICES.txt`를 함께 포함합니다.
