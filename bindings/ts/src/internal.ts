interface Exports extends WebAssembly.Exports {
  memory: WebAssembly.Memory;
  nmck_abi_version(): number;
  nmck_max_input(): number;
  nmck_prepare(length: number): number;
  nmck_convert(length: number): number;
  nmck_output_ptr(): number;
}

// 짧은 입력은 WASM 메모리에 직접 인코딩합니다. 긴 입력은 내장 인코더가 더 빠릅니다.
// Node와 Chromium에서 측정했으며, 구형 엔진은 기존 경로를 유지합니다.
const NATIVE_ENCODING_THRESHOLD = 1024; // UTF-8 바이트가 아닌 UTF-16 코드 단위입니다.
const nativeIsWellFormed = (String.prototype as { isWellFormed?: (this: string) => boolean }).isWellFormed;

// UTF-16 유효성과 바이트 수를 한 번 확인하고 WASM 메모리에 직접 인코딩합니다.
function utf8Length(text: string): number {
  let length = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text.charCodeAt(i);
    if (c >= 0xd800 && c <= 0xdbff) {
      const next = text.charCodeAt(++i);
      if (!(next >= 0xdc00 && next <= 0xdfff)) throw new TypeError("Unpaired UTF-16 surrogate");
      length += 4;
    } else if (c >= 0xdc00 && c <= 0xdfff) throw new TypeError("Unpaired UTF-16 surrogate");
    else length += c <= 0x7f ? 1 : c <= 0x7ff ? 2 : 3;
  }
  return length;
}

/** 공개 convert 함수가 사용하는 내부 동기 변환 엔진입니다. */
export async function createEngine(source: Uint8Array | WebAssembly.Module): Promise<(text: string) => string> {
  let module: WebAssembly.Module;
  if (source instanceof WebAssembly.Module) module = source;
  else {
    let buffer: ArrayBuffer = new Uint8Array(source).buffer;
    const bytes = new Uint8Array(buffer);
    if (bytes[0] === 0x1f && bytes[1] === 0x8b) {
      if (typeof DecompressionStream === "undefined") throw new Error("This environment requires gzip DecompressionStream support");
      buffer = await new Response(new Blob([buffer]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer();
    }
    module = await WebAssembly.compile(buffer);
  }
  const wasm = (await WebAssembly.instantiate(module)).exports as Exports;
  const functions = ["nmck_abi_version", "nmck_max_input", "nmck_prepare", "nmck_convert", "nmck_output_ptr"];
  if (!(wasm.memory instanceof WebAssembly.Memory) || functions.some(name => typeof wasm[name] !== "function")) {
    throw new Error("Missing no-more-cn-in-ko WASM ABI exports");
  }
  if (wasm.nmck_abi_version() !== 2) throw new Error("Unsupported no-more-cn-in-ko ABI");
  const maxInputBytes = wasm.nmck_max_input();
  const encoder = new TextEncoder();
  // 기본 TextDecoder가 제거하는 BOM도 원문대로 보존합니다.
  const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });
  function convert(text: string): string {
    if (text.length === 0) return "";
    if (text.length > maxInputBytes) throw new RangeError(`Input exceeds ${maxInputBytes} bytes`);
    let input: Uint8Array | undefined;
    let length: number;
    // 임시 인코딩 버퍼도 입력 한도를 넘지 않도록 상한을 둡니다.
    // 한도에 가까운 입력은 길이를 먼저 세고 직접 인코딩합니다.
    if (text.length >= NATIVE_ENCODING_THRESHOLD && text.length <= maxInputBytes / 3 &&
        typeof nativeIsWellFormed === "function") {
      if (!nativeIsWellFormed.call(text)) throw new TypeError("Unpaired UTF-16 surrogate");
      input = encoder.encode(text);
      length = input.length;
    } else {
      length = utf8Length(text);
    }
    if (length > maxInputBytes) throw new RangeError(`Input exceeds ${maxInputBytes} bytes`);
    const pointer = wasm.nmck_prepare(length);
    if (pointer === 0) throw new Error("Unable to reserve WASM input");
    // prepare/convert가 메모리를 늘릴 수 있으므로 호출 뒤 새 뷰를 가져옵니다.
    const destination = new Uint8Array(wasm.memory.buffer, pointer, length);
    if (input) {
      destination.set(input);
    } else {
      let { read, written } = encoder.encodeInto(text, destination);
      // 버퍼 길이가 충분해도 한 번에 끝나지 않는 엔진의 부분 인코딩을 처리합니다.
      while (read < text.length) {
        const next = encoder.encodeInto(text.slice(read), destination.subarray(written));
        if (next.read === 0) throw new Error("Incomplete UTF-8 encoding");
        read += next.read;
        written += next.written;
      }
      if (written !== length) throw new Error("Incomplete UTF-8 encoding");
    }
    const outputLength = wasm.nmck_convert(length);
    if (outputLength < 0) throw new Error(`Conversion failed: status ${outputLength}`);
    return decoder.decode(new Uint8Array(wasm.memory.buffer, wasm.nmck_output_ptr(), outputLength));
  }
  return convert;
}

/** 동시 첫 호출이 공유하는 지연 초기화입니다. 로딩 실패 후 재시도할 수 있습니다. */
export function sharedConvert(load: () => Promise<Uint8Array>): (text: string) => Promise<string> {
  let ready: Promise<(text: string) => string> | undefined;
  return async (text: string): Promise<string> => {
    if (text.length === 0) return "";
    if (!ready) {
      ready = load().then(createEngine).catch(error => {
        ready = undefined;
        throw error;
      });
    }
    const convert = await ready;
    return convert(text);
  };
}
