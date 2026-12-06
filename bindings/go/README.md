# no-more-cn-in-ko · Go

한국어 앱에 섞인 한자를 한국 한자음으로 치환합니다. Go 1.26 이상이 필요합니다.

```sh
go get github.com/keonho-kim/no-more-cn-in-ko/bindings/go@latest
```

```go
import hanja "github.com/keonho-kim/no-more-cn-in-ko/bindings/go"

text, err := hanja.Convert("學校 音乐 娱乐") // 학교 음악 오락
```

공개 함수는 `Convert(text) (string, error)` 하나입니다. 첫 번째 비어 있지 않은 호출에서
내장 WASM을 초기화하고 프로세스 수명 동안 재사용합니다. CGO·네트워크·별도 서버가 필요하지
않으며, 모드 선택이나 생성·종료 호출도 없습니다. 동시 호출은 내부에서 직렬화합니다.

입력 한도는 UTF-8 16 MiB이고 잘못된 UTF-8은 오류로 반환합니다. 미등록 글자와 한글·영문·
이모지는 원문을 유지합니다. 문장 번역이 아니며, 다독음어는 고정된 대표값을 사용합니다.
언어 설정 확인·한자 검사·스트리밍 조립은 앱에서 처리하세요.

전체 사용법과 기여 안내는 [프로젝트 README](https://github.com/keonho-kim/no-more-cn-in-ko#readme)를 참고하세요.
이 디렉터리에서 `go test -race ./...`, `go run ./examples/basic`으로 확인할 수 있습니다.

코드는 MIT입니다. 재배포 시 `THIRD_PARTY_NOTICES.txt`를 함께 포함하세요.
