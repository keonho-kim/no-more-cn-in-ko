//! 한자를 고정된 한국 한자음으로 변환합니다. 번역이나 입출력은 수행하지 않습니다.
//! 미등록 글자와 한자 외 텍스트는 보존하며 사전은 변경하지 않습니다.

use std::fmt;
#[cfg(feature = "bundled")]
use std::sync::OnceLock;
use yada::DoubleArray;

pub const MAGIC: &[u8; 8] = b"NMCK0002";
pub const HEADER_LEN: usize = 24;
/// 파일 형식에 포함된 BMP 직접 조회표의 바이트 크기입니다.
#[doc(hidden)]
pub const DENSE_LEN: usize = ((0xa000 - 0x3400) + (0xfb00 - 0xf900)) * 2;

#[doc(hidden)]
pub fn dense_slot(c: char) -> Option<usize> {
    let cp = c as usize;
    match cp {
        0x3400..=0x9fff => Some(cp - 0x3400),
        0xf900..=0xfaff => Some(0xa000 - 0x3400 + cp - 0xf900),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DictionaryError;
impl fmt::Display for DictionaryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid no-more-cn-in-ko dictionary")
    }
}
impl std::error::Error for DictionaryError {}

/// 바이너리 사전을 빌려 읽습니다. HashMap이나 항목별 String을 만들지 않습니다.
pub struct Dictionary<'a> {
    dense: &'a [u8],
    character_count: usize,
    codepoints: &'a [u8],
    syllables: &'a [u8],
    trie: DoubleArray<&'a [u8]>,
    offsets: &'a [u8],
    readings: &'a str,
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset.checked_add(4)?)?.try_into().ok()?,
    ))
}

impl<'a> Dictionary<'a> {
    /// 파일 구조와 검색 색인을 한 번 검증하고 원본 저장 공간을 빌려 사용합니다.
    pub fn from_bytes(bytes: &'a [u8]) -> Result<Self, DictionaryError> {
        let parse = || -> Option<Self> {
            if bytes.get(..8)? != MAGIC {
                return None;
            }
            let count = read_u32(bytes, 8)? as usize;
            let trie_len = read_u32(bytes, 12)? as usize;
            let reading_count = read_u32(bytes, 16)? as usize;
            let supplementary_count = read_u32(bytes, 20)? as usize;
            if count == 0 || reading_count == 0 || supplementary_count > count {
                return None;
            }
            let dense_end = HEADER_LEN + DENSE_LEN;
            let keys_end = dense_end.checked_add(supplementary_count.checked_mul(4)?)?;
            let values_end = keys_end.checked_add(supplementary_count.checked_mul(2)?)?;
            let trie_end = values_end.checked_add(trie_len)?;
            let offsets_end =
                trie_end.checked_add(reading_count.checked_add(1)?.checked_mul(4)?)?;
            let dense = bytes.get(HEADER_LEN..dense_end)?;
            let codepoints = bytes.get(dense_end..keys_end)?;
            let syllables = bytes.get(keys_end..values_end)?;
            let trie = DoubleArray::new(bytes.get(values_end..trie_end)?).ok()?;
            let offsets = bytes.get(trie_end..offsets_end)?;
            let readings = std::str::from_utf8(bytes.get(offsets_end..)?).ok()?;
            let mut populated = 0;
            for value in dense.chunks_exact(2) {
                let value = u16::from_le_bytes(value.try_into().ok()?);
                if value != 0 {
                    if !(0xac00..=0xd7a3).contains(&value) {
                        return None;
                    }
                    populated += 1;
                }
            }
            if populated + supplementary_count != count {
                return None;
            }
            let mut previous = 0;
            for (i, key) in codepoints.chunks_exact(4).enumerate() {
                let cp = u32::from_le_bytes(key.try_into().ok()?);
                let c = char::from_u32(cp)?;
                if cp <= previous || !is_han(c) || dense_slot(c).is_some() {
                    return None;
                }
                let syllable = u16::from_le_bytes(syllables[i * 2..i * 2 + 2].try_into().ok()?);
                if !(0xac00..=0xd7a3).contains(&syllable) {
                    return None;
                }
                previous = cp;
            }
            if read_u32(offsets, 0)? != 0 {
                return None;
            }
            let mut previous = 0;
            for i in 1..=reading_count {
                let end = read_u32(offsets, i * 4)? as usize;
                if end <= previous || !readings.is_char_boundary(end) {
                    return None;
                }
                if !readings
                    .get(previous..end)?
                    .chars()
                    .all(|c| ('가'..='힣').contains(&c))
                {
                    return None;
                }
                previous = end;
            }
            if previous != readings.len() {
                return None;
            }
            Some(Self {
                dense,
                character_count: count,
                codepoints,
                syllables,
                trie,
                offsets,
                readings,
            })
        };
        parse().ok_or(DictionaryError)
    }

    pub fn character_count(&self) -> usize {
        self.character_count
    }

    /// 글자별 대표음을 반환합니다. 미등록 글자는 원문을 반환합니다.
    pub fn character(&self, c: char) -> char {
        if let Some(index) = dense_slot(c) {
            let offset = index * 2;
            let value = u16::from_le_bytes([self.dense[offset], self.dense[offset + 1]]);
            return if value == 0 {
                c
            } else {
                char::from_u32(value as u32).expect("validated Hangul")
            };
        }
        let mut lo = 0;
        let mut hi = self.codepoints.len() / 4;
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let key = read_u32(self.codepoints, mid * 4).expect("validated table");
            match key.cmp(&(c as u32)) {
                std::cmp::Ordering::Less => lo = mid + 1,
                std::cmp::Ordering::Greater => hi = mid,
                std::cmp::Ordering::Equal => {
                    let v = u16::from_le_bytes(
                        self.syllables[mid * 2..mid * 2 + 2].try_into().unwrap(),
                    );
                    return char::from_u32(v as u32).expect("validated Hangul");
                }
            }
        }
        c
    }

    fn reading(&self, id: u32) -> Option<&str> {
        let i = id as usize;
        let start = read_u32(self.offsets, i.checked_mul(4)?)? as usize;
        let end = read_u32(self.offsets, i.checked_add(1)?.checked_mul(4)?)? as usize;
        self.readings.get(start..end)
    }

    pub fn convert(&self, input: &str) -> String {
        let mut output = String::with_capacity(input.len());
        self.convert_into(input, &mut output);
        output
    }

    /// 완성된 문자열을 변환하며 출력 버퍼를 비우고 재사용합니다.
    /// 언어 설정 확인과 스트리밍 조립은 호출자가 담당합니다.
    pub fn convert_into(&self, input: &str, output: &mut String) {
        output.clear();
        output.reserve(input.len());
        let mut pos = 0;
        while pos < input.len() {
            let rest = &input[pos..];
            let Some((skip, c)) = rest.char_indices().find(|(_, c)| is_han(*c)) else {
                output.push_str(rest);
                break;
            };
            // 변환하지 않는 구간은 글자마다 처리하지 않고 한 번에 복사합니다.
            output.push_str(&rest[..skip]);
            pos += skip;
            let rest = &input[pos..];
            let matched = self
                .trie
                .common_prefix_search(rest.as_bytes())
                .filter(|(_, len)| rest.is_char_boundary(*len))
                .last()
                .and_then(|(id, len)| self.reading(id).map(|r| (r, len)));
            if let Some((reading, len)) = matched {
                output.push_str(reading);
                pos += len;
            } else {
                output.push(self.character(c));
                pos += c.len_utf8();
            }
        }
    }
}

/// 호환 한자와 확장 평면을 포함한 한자 범위를 검사합니다.
/// 중국어 감지가 아닌 문자 범위 검사입니다.
pub fn is_han(c: char) -> bool {
    matches!(c as u32, 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff |
        0x20000..=0x2ee5f | 0x2f800..=0x2fa1f | 0x30000..=0x3347f)
}

#[cfg(feature = "bundled")]
pub fn dictionary() -> &'static Dictionary<'static> {
    static DICTIONARY: OnceLock<Dictionary<'static>> = OnceLock::new();
    DICTIONARY.get_or_init(|| {
        Dictionary::from_bytes(include_bytes!("../data/dictionary.bin"))
            .expect("bundled dictionary must pass generation validation")
    })
}

#[cfg(feature = "bundled")]
pub fn convert(input: &str) -> String {
    dictionary().convert(input)
}
