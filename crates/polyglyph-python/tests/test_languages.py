from itertools import product
from string import ascii_letters, ascii_lowercase, digits

import polyglyph as pg

NOT_CODES = ["", "d", "DE", "deu", "de-DE", "en-US", "pt-BR", "de ", "english", "é", "日本", "😀", "\0\0"]


def accepted_by_options(code: str) -> bool:
    try:
        pg.FitOptions(min_size=5, max_size=9, hyphenate=code)
    except ValueError:
        return False
    return True


def test_only_codes_with_hyphenation_rules_are_supported() -> None:
    assert all(pg.supports_hyphenation(code) for code in ["de", "en", "fr", "nb", "pt", "uk"])
    for code in ["ja", "zh", "ar", "he", "xx", *NOT_CODES]:
        assert not pg.supports_hyphenation(code), code


def test_the_check_agrees_with_the_options() -> None:
    letters = f"{ascii_letters}{digits}-_ é"
    short = ["".join(code) for length in (1, 2) for code in product(letters, repeat=length)]
    long = ["".join(code) for code in product(ascii_lowercase, repeat=3)]
    codes = [*short, *long, *NOT_CODES]
    supported = [code for code in codes if pg.supports_hyphenation(code)]
    assert len(supported) == 50
    assert supported == [code for code in codes if accepted_by_options(code)]
