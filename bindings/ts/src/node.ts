import { readFile } from "node:fs/promises";
import { sharedConvert } from "./internal.js";

/** 문자열의 한자를 한국 한자음으로 변환하며 내장 WASM을 재사용합니다. */
export const convert = sharedConvert(() => readFile(new URL("../converter.wasm.gz", import.meta.url)));
