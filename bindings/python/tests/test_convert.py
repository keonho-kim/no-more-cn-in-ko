"""공개 API, 공통 독음, Unicode 경계와 동시 호출을 검증합니다."""

import concurrent.futures
import json
from pathlib import Path
import random
import unittest

import no_more_cn_in_ko as hanja


class ConvertTests(unittest.TestCase):
    def test_public_api(self):
        self.assertEqual(hanja.__all__, ["convert"])
        self.assertEqual([name for name in dir(hanja) if not name.startswith("_")], ["convert"])

    def test_shared_fixtures(self):
        source = Path(__file__).with_name("fixtures.json")
        for case in json.loads(source.read_text(encoding="utf-8")):
            with self.subTest(text=case["input"]):
                self.assertEqual(hanja.convert(case["input"]), case["output"])

    def test_unicode_and_errors(self):
        text = "\ufeff한국어 English 😀 \x00 \U0010ffff"
        self.assertEqual(hanja.convert(text), text)
        self.assertEqual(hanja.convert(""), "")
        for invalid in ("\ud800", "\udc00", "한" * 1500 + "\ud800"):
            with self.assertRaises(UnicodeEncodeError):
                hanja.convert(invalid)
        with self.assertRaises(TypeError):
            hanja.convert(b"not a string")
        with self.assertRaises(ValueError):
            hanja.convert("a" * (16 * 1024 * 1024 + 1))
        self.assertEqual(hanja.convert("大"), "대")

    def test_long_input_and_reuse(self):
        first = hanja.convert("大")
        self.assertEqual(hanja.convert("學校 😀 " * 25000), "학교 😀 " * 25000)
        self.assertEqual(first, "대")
        self.assertEqual(hanja.convert("音樂"), "음악")

    def test_concurrent_calls(self):
        inputs = ["學校 音乐 娱乐 😀", "大 行", "한국어 English\x00"] * 100
        expected = ["학교 음악 오락 😀", "대 행", "한국어 English\x00"] * 100
        with concurrent.futures.ThreadPoolExecutor(max_workers=8) as pool:
            self.assertEqual(list(pool.map(hanja.convert, inputs)), expected)

    def test_idempotence(self):
        rng = random.Random(1234)
        alphabet = "學校学校音樂音乐娛樂娱乐한글 abc😀\x00"
        for _ in range(100):
            text = "".join(rng.choice(alphabet) for _ in range(100))
            self.assertEqual(hanja.convert(hanja.convert(text)), hanja.convert(text))


if __name__ == "__main__":
    unittest.main()
