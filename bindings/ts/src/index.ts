import { sharedConvert } from "./internal.js";

/** 문자열의 한자를 한국 한자음으로 변환합니다. WASM은 첫 사용 시 한 번 로드합니다. */
export const convert = sharedConvert(async () => {
  const response = await fetch(new URL("../converter.wasm.gz", import.meta.url));
  if (!response.ok) throw new Error(`Failed to load WASM: HTTP ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
});
