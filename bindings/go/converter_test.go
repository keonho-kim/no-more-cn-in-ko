package hanja

import (
	"context"
	"encoding/json"
	"errors"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"strings"
	"sync"
	"testing"
)

// 단독 실행하면 최초 동시 호출의 초기화 경합을 race 검사로 확인할 수 있습니다.
func TestConcurrentFirstUse(t *testing.T) {
	var wg sync.WaitGroup
	for range 32 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 32 {
				got, err := Convert("學校 音乐 娱乐 😀\x00")
				if err != nil || got != "학교 음악 오락 😀\x00" {
					t.Errorf("got %q, %v", got, err)
				}
			}
		}()
	}
	wg.Wait()
}

func TestFixtures(t *testing.T) {
	data, err := os.ReadFile("testdata/fixtures.json")
	if err != nil {
		t.Fatal(err)
	}
	var fixtures []struct{ Input, Output string }
	if err := json.Unmarshal(data, &fixtures); err != nil {
		t.Fatal(err)
	}
	for _, f := range fixtures {
		got, err := Convert(f.Input)
		if err != nil || got != f.Output {
			t.Fatalf("%q: got %q, %v; want %q", f.Input, got, err, f.Output)
		}
	}
}

func TestGrowthAndErrors(t *testing.T) {
	first, err := Convert("大")
	if err != nil {
		t.Fatal(err)
	}
	text := strings.Repeat("學校 😀 ", 25000)
	got, err := Convert(text)
	if err != nil || got != strings.Repeat("학교 😀 ", 25000) {
		t.Fatal("memory growth conversion failed", err)
	}
	if _, err := Convert(string([]byte{0xff})); !errors.Is(err, errInvalidUTF8) {
		t.Fatal(err)
	}
	if _, err := Convert(strings.Repeat("a", 16*1024*1024+1)); err == nil {
		t.Fatal("oversized input accepted")
	}
	if first != "대" {
		t.Fatal("previous result changed after buffer reuse")
	}
	if got, err := Convert("音樂"); err != nil || got != "음악" {
		t.Fatal("instance not reusable after invalid input", err)
	}
}

func TestOnlyConvertIsExported(t *testing.T) {
	f, err := parser.ParseFile(token.NewFileSet(), "converter.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	var exported []string
	ast.Inspect(f, func(n ast.Node) bool {
		switch d := n.(type) {
		case *ast.FuncDecl:
			if d.Name.IsExported() {
				exported = append(exported, d.Name.Name)
			}
		case *ast.TypeSpec:
			if d.Name.IsExported() {
				exported = append(exported, d.Name.Name)
			}
		case *ast.ValueSpec:
			for _, name := range d.Names {
				if name.IsExported() {
					exported = append(exported, name.Name)
				}
			}
		}
		return true
	})
	if strings.Join(exported, ",") != "Convert" {
		t.Fatalf("public API must contain only Convert: %v", exported)
	}
}

func TestInvalidModuleIsRejected(t *testing.T) {
	if c, err := loadConverter([]byte("not wasm")); err == nil {
		c.runtime.Close(context.Background())
		t.Fatal("invalid module accepted")
	}
	wasm, err := os.ReadFile("testdata/invalid-signature.wasm")
	if err != nil {
		t.Fatal(err)
	}
	if c, err := loadConverter(wasm); err == nil || !strings.Contains(err.Error(), "invalid ABI signature") {
		if c != nil {
			c.runtime.Close(context.Background())
		}
		t.Fatalf("want invalid signature error, got %v", err)
	}
}
