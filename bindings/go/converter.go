// Package hanja는 한자를 한국 한자음으로 변환합니다.
// Convert는 첫 호출에서 내장 WASM을 초기화하고 프로세스 수명 동안 재사용합니다.
package hanja

import (
	"bytes"
	"compress/gzip"
	"context"
	_ "embed"
	"errors"
	"fmt"
	"io"
	"sync"
	"unicode/utf8"

	"github.com/tetratelabs/wazero"
	"github.com/tetratelabs/wazero/api"
)

//go:embed converter.wasm.gz
var bundled []byte

var errInvalidUTF8 = errors.New("hanja: input is not valid UTF-8")

type converter struct {
	mu                          sync.Mutex
	runtime                     wazero.Runtime
	module                      api.Module
	prepare, convert, outputPtr api.Function
	maxInput                    uint32
	stack                       [1]uint64 // 초기화 후 mu 잠금 안에서 재사용합니다.
}

var sharedConverter = sync.OnceValues(func() (*converter, error) {
	return loadConverter(bundled)
})

// Convert는 완성된 UTF-8 문자열의 한자를 한국 한자음으로 치환합니다.
// 초기화와 버퍼 재사용은 자동이며 동시 호출은 내부에서 직렬화합니다.
// 네트워크나 파일 접근, 별도 초기화·종료 호출이 필요하지 않습니다.
func Convert(text string) (string, error) {
	if text == "" {
		return "", nil
	}
	c, err := sharedConverter()
	if err != nil {
		return "", err
	}
	return c.convertText(text)
}

func loadConverter(wasm []byte) (*converter, error) {
	ctx := context.Background()
	if len(wasm) >= 2 && wasm[0] == 0x1f && wasm[1] == 0x8b {
		reader, err := gzip.NewReader(bytes.NewReader(wasm))
		if err != nil {
			return nil, fmt.Errorf("hanja: gzip: %w", err)
		}
		defer reader.Close()
		wasm, err = io.ReadAll(io.LimitReader(reader, 32*1024*1024+1))
		if err != nil {
			return nil, fmt.Errorf("hanja: gzip: %w", err)
		}
	}
	if len(wasm) > 32*1024*1024 {
		return nil, errors.New("hanja: module exceeds 32 MiB")
	}
	r := wazero.NewRuntimeWithConfig(ctx, wazero.NewRuntimeConfig().WithMemoryLimitPages(1024))
	mod, err := r.Instantiate(ctx, wasm)
	if err != nil {
		_ = r.Close(ctx)
		return nil, fmt.Errorf("hanja: instantiate: %w", err)
	}
	c := &converter{runtime: r, module: mod}
	fail := func(err error) (*converter, error) { _ = r.Close(ctx); return nil, err }
	version := mod.ExportedFunction("nmck_abi_version")
	maximum := mod.ExportedFunction("nmck_max_input")
	c.prepare = mod.ExportedFunction("nmck_prepare")
	c.convert = mod.ExportedFunction("nmck_convert")
	c.outputPtr = mod.ExportedFunction("nmck_output_ptr")
	if version == nil || maximum == nil || c.prepare == nil || c.convert == nil || c.outputPtr == nil || mod.Memory() == nil {
		return fail(errors.New("hanja: missing ABI exports"))
	}
	// CallWithStack에 한 슬롯의 스택을 재사용합니다.
	// 첫 호출 전에 함수 서명을 확인해 잘못된 모듈은 오류로 반환합니다.
	for _, export := range []struct {
		name   string
		fn     api.Function
		params int
	}{
		{"nmck_abi_version", version, 0},
		{"nmck_max_input", maximum, 0},
		{"nmck_prepare", c.prepare, 1},
		{"nmck_convert", c.convert, 1},
		{"nmck_output_ptr", c.outputPtr, 0},
	} {
		def := export.fn.Definition()
		params, results := def.ParamTypes(), def.ResultTypes()
		if len(params) != export.params || len(results) != 1 || results[0] != api.ValueTypeI32 ||
			(export.params == 1 && params[0] != api.ValueTypeI32) {
			return fail(fmt.Errorf("hanja: invalid ABI signature for %s", export.name))
		}
	}
	v, err := c.call(ctx, version, 0)
	if err != nil || v != 2 {
		return fail(errors.New("hanja: unsupported WASM ABI"))
	}
	c.maxInput, err = c.call(ctx, maximum, 0)
	if err != nil {
		return fail(err)
	}
	return c, nil
}

func (c *converter) call(ctx context.Context, fn api.Function, arg uint64) (uint32, error) {
	c.stack[0] = arg
	if err := fn.CallWithStack(ctx, c.stack[:]); err != nil {
		return 0, fmt.Errorf("hanja: WASM call: %w", err)
	}
	return uint32(c.stack[0]), nil
}

func (c *converter) convertText(text string) (string, error) {
	c.mu.Lock()
	defer c.mu.Unlock()
	ctx := context.Background()
	if !utf8.ValidString(text) {
		return "", errInvalidUTF8
	}
	if len(text) > int(c.maxInput) {
		return "", fmt.Errorf("hanja: input exceeds %d bytes", c.maxInput)
	}
	if text == "" {
		return "", nil
	}
	ptr, err := c.call(ctx, c.prepare, uint64(len(text)))
	if err != nil {
		return "", err
	}
	if ptr == 0 || !c.module.Memory().WriteString(ptr, text) {
		return "", errors.New("hanja: cannot write WASM input")
	}
	outputLen, err := c.call(ctx, c.convert, uint64(len(text)))
	if err != nil {
		return "", err
	}
	if int32(outputLen) < 0 {
		return "", fmt.Errorf("hanja: conversion status %d", int32(outputLen))
	}
	outputPtr, err := c.call(ctx, c.outputPtr, 0)
	if err != nil {
		return "", err
	}
	out, ok := c.module.Memory().Read(outputPtr, outputLen)
	if !ok {
		return "", errors.New("hanja: cannot read WASM output")
	}
	// 다음 호출이 WASM 버퍼를 덮기 전에 독립적인 문자열로 복사합니다.
	return string(out), nil
}
