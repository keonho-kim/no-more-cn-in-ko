//! Python에서도 같은 Rust 코어를 직접 호출합니다. 별도 WASM 실행기는 필요하지 않습니다.
use pyo3::prelude::*;

/// 완성된 문자열의 한자를 한국 한자음으로 치환합니다.
#[pyfunction]
fn convert(py: Python<'_>, text: &str) -> PyResult<String> {
    // 다른 바인딩과 입력 한도를 일치시키고 초기화는 코어의 OnceLock에 맡깁니다.
    if text.len() > 16 * 1024 * 1024 {
        return Err(pyo3::exceptions::PyValueError::new_err(
            "입력은 UTF-8 16 MiB를 넘을 수 없습니다.",
        ));
    }
    if text.is_empty() {
        return Ok(String::new());
    }
    Ok(py.detach(|| no_more_cn_in_ko::convert(text)))
}

#[pymodule]
fn _native(module: &Bound<'_, PyModule>) -> PyResult<()> {
    module.add_function(wrap_pyfunction!(convert, module)?)?;
    Ok(())
}
