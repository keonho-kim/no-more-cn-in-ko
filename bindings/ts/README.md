# no-more-cn-in-ko · Node.js와 웹

한국어 앱에 섞인 한자를 한국 한자음으로 치환합니다. Node.js 22 이상과 현대 브라우저를 지원합니다.

```ts
import * as hanja from 'no-more-cn-in-ko';

const text = await hanja.convert('學校 学校 音乐 娱乐'); // 학교 학교 음악 오락
```

공개 함수는 `convert(text): Promise<string>` 하나입니다. 첫 호출에서 WASM을 자동으로
로드하고 이후 재사용합니다. 동시 첫 호출은 한 번의 초기화를 공유하며, 로딩이 실패하면
다음 호출에서 다시 시도합니다. 생성자·모드 선택·종료 함수는 없습니다.

**npm 레지스트리 배포 준비 중입니다.** 현재는 저장소의 `bindings/ts`에서
`npm ci && npm pack`을 실행하고, 앱에서 생성된 `.tgz`를 `npm install /경로/파일.tgz`로 설치합니다.

Node.js는 내장 파일을 읽고 브라우저는 정적 WASM 파일을 가져옵니다. Vite는 파일 배포까지
처리합니다. 직접 호스팅할 때는 `dist/`와 옆의 `converter.wasm.gz`를 함께 제공하세요.
브라우저에 gzip `DecompressionStream` 지원이 필요하며, 런타임 npm 의존성은 없습니다.

입력 한도는 UTF-8 16 MiB이며 고립된 UTF-16 서로게이트는 거부합니다. 미등록 글자와 한글·
영문·이모지는 원문을 유지합니다. 번역이나 중국어 감지가 아니며, 다독음어는 대표값을 사용합니다.
언어 설정 확인·한자 검사·스트리밍 조립·코드 영역 제외는 앱에서 처리하세요.

전체 안내는 [프로젝트 README](https://github.com/keonho-kim/no-more-cn-in-ko#readme)를 참고하세요.
코드는 MIT이며, 재배포 시 `THIRD_PARTY_NOTICES.txt`를 함께 포함합니다.
