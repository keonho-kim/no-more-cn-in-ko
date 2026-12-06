use no_more_cn_in_ko::{convert, dictionary, is_han, Dictionary};
use proptest::prelude::*;

#[test]
fn representative_readings_and_variants() {
    for (input, expected) in [
        ("大 行", "대 행"),
        ("學校 学校", "학교 학교"),
        ("音樂 音乐", "음악 음악"),
        ("娛樂 娱乐", "오락 오락"),
        ("大韓民國", "대한민국"),
        ("한국어 English 😀 123\0", "한국어 English 😀 123\0"),
        ("", ""),
        ("\u{10ffff}", "\u{10ffff}"),
    ] {
        assert_eq!(convert(input), expected, "{input}");
    }
}

#[test]
fn reuses_output_without_retaining_input_state() {
    let mut output = String::with_capacity(1024);
    for text in ["音", "乐", "音乐", "學校", "English 😀\0", "", "娛樂 娱乐"] {
        dictionary().convert_into(text, &mut output);
        assert_eq!(output, convert(text));
    }
    assert_eq!(output, "오락 오락");
    assert!(output.capacity() >= 1024);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]
    #[test]
    fn buffer_reuse_and_idempotence(chars in prop::collection::vec(
        prop::sample::select("學校学校音樂音乐娛樂娱乐大韓民國行列後臺后台한글\n a\0😀𠀀".chars().collect::<Vec<_>>()), 0..200)) {
        let text: String = chars.iter().collect();
        let mut output = "previous output must be cleared".to_owned();
        dictionary().convert_into(&text, &mut output);
        prop_assert_eq!(output, convert(&text));
        prop_assert_eq!(convert(&convert(&text)), convert(&text));
    }

    #[test]
    fn preserves_non_han_unicode(chars in prop::collection::vec(any::<char>(), 0..200)) {
        let text: String = chars.into_iter().filter(|c| !is_han(*c)).collect();
        prop_assert_eq!(convert(&text), text);
    }

    #[test]
    fn malformed_dictionary_is_rejected(bytes in prop::collection::vec(any::<u8>(), 0..1024)) {
        prop_assert!(Dictionary::from_bytes(&bytes).is_err());
    }
}
