package hanja

import (
	"strings"
	"testing"
)

func BenchmarkConvert(b *testing.B) {
	if _, err := Convert("大"); err != nil {
		b.Fatal(err)
	}
	for _, sample := range []struct{ name, text string }{
		{"short", "學校 音乐 娱乐"},
		{"mixed", strings.Repeat("한국어로 學校와 音乐, 娱乐을 說明합니다. 😀\n", 128)},
		{"han", strings.Repeat("中國漢字大學教育文化科學技術發展", 128)},
		{"korean", strings.Repeat("한글과 English, 숫자 123, 이모지 😀는 그대로 둡니다.\n", 128)},
		{"sparse", strings.Repeat("일반적인 한국어 응답입니다. English 123.\n", 128) + "音樂"},
	} {
		b.Run(sample.name, func(b *testing.B) {
			b.SetBytes(int64(len(sample.text)))
			b.ReportAllocs()
			for b.Loop() {
				if _, err := Convert(sample.text); err != nil {
					b.Fatal(err)
				}
			}
		})
	}
}
