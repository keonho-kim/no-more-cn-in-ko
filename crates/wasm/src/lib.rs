//! 호스트에 의존하지 않는 WASM ABI입니다. WASI·JS 임포트·wasm-bindgen을 사용하지 않습니다.
#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;

const MAX_INPUT: usize = 16 * 1024 * 1024;
#[derive(Default)]
struct Buffers {
    input: Vec<u8>,
    output: String,
}
thread_local! { static BUFFERS: RefCell<Buffers> = RefCell::new(Buffers::default()); }

#[no_mangle]
pub extern "C" fn nmck_abi_version() -> u32 {
    2
}
#[no_mangle]
pub extern "C" fn nmck_max_input() -> u32 {
    MAX_INPUT as u32
}

/// 입력 공간을 준비합니다. 호스트는 convert 호출 전에 len바이트를 기록해야 합니다.
/// 반환 포인터는 메모리를 할당할 수 있는 다음 ABI 호출 전까지 유효합니다.
#[no_mangle]
pub extern "C" fn nmck_prepare(len: u32) -> u32 {
    if len as usize > MAX_INPUT {
        return 0;
    }
    BUFFERS.with_borrow_mut(|b| {
        b.input.resize(len as usize, 0);
        b.input.as_mut_ptr() as u32
    })
}

/// UTF-8 출력 길이를 반환합니다. 잘못된 UTF-8은 -1, 준비하지 않은 입력 길이는 -2입니다.
/// 완성된 문자열만 변환하고 스트리밍 상태는 유지하지 않습니다.
#[no_mangle]
pub extern "C" fn nmck_convert(len: u32) -> i32 {
    BUFFERS.with_borrow_mut(|b| {
        b.output.clear();
        if len as usize != b.input.len() {
            return -2;
        }
        let Ok(text) = std::str::from_utf8(&b.input) else {
            return -1;
        };
        no_more_cn_in_ko::dictionary().convert_into(text, &mut b.output);
        b.output.len() as i32
    })
}

#[no_mangle]
pub extern "C" fn nmck_output_ptr() -> u32 {
    BUFFERS.with_borrow(|b| b.output.as_ptr() as u32)
}
