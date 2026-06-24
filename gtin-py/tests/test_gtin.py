"""Tests for the gtin Python bindings. Run with: maturin develop && pytest."""

import threading

import gtin
import pytest


# ── core single-item functions ─────────────────────────────────────────


def test_clean():
    assert gtin.clean("7-350 053.850.019") == "7350053850019"
    assert gtin.clean("abc") == ""


def test_validate():
    assert gtin.validate("7350053850019") is True
    assert gtin.validate("7350053850018") is False
    assert gtin.validate("") is False


def test_normalize():
    assert gtin.normalize("7350053850019") == "07350053850010"
    assert gtin.normalize("") is None


def test_with_check_digit():
    assert gtin.with_check_digit("7350053850019") == "07350053850019"
    assert gtin.with_check_digit("7350053850018") == "07350053850019"  # corrected
    assert gtin.with_check_digit("12345670") == "00000012345670"
    assert gtin.with_check_digit("") is None


def test_compute_check_digit():
    assert gtin.compute_check_digit("0735005385001") == "9"
    assert gtin.compute_check_digit("") is None


def test_strip_padding():
    assert gtin.strip_padding("00000012345670") == "12345670"
    assert gtin.strip_padding("") is None


def test_to_gtin_family():
    assert gtin.to_gtin14("7350053850019") == "07350053850019"
    assert gtin.to_gtin13("07350053850019") == "7350053850019"
    assert gtin.to_gtin12("00012345678905") == "012345678905"
    assert gtin.to_gtin8("00000012345670") == "12345670"
    assert gtin.to_gtin8("07350053850019") is None


def test_detect_format():
    assert gtin.detect_format("7350053850019") == "Ean13"
    assert gtin.detect_format("00000012345670") == "Ean8"
    assert gtin.detect_format("00012345678905") == "UpcA"
    assert gtin.detect_format("99999999999990") == "Gtin14"
    assert gtin.detect_format("") == "Unknown"


# ── analyze + GtinInfo ─────────────────────────────────────────────────


def test_analyze_fields():
    info = gtin.analyze("7350053850019")
    assert info.raw == "7350053850019"
    assert info.digits == "7350053850019"
    assert info.gtin14 == "07350053850019"
    assert info.canonical == "7350053850019"
    assert info.format == "Ean13"
    assert info.is_valid is True
    assert info.check_digit == "9"
    assert info.expected_check_digit == "9"


def test_analyze_invalid_check_digit():
    info = gtin.analyze("7350053850018")
    assert info.is_valid is False
    assert info.check_digit == "8"
    assert info.expected_check_digit == "9"


def test_gtininfo_repr_and_str():
    info = gtin.analyze("7350053850019")
    expected = "GtinInfo(gtin14='07350053850019', format='Ean13', valid=True)"
    assert repr(info) == expected
    assert str(info) == expected


def test_gtininfo_eq():
    a = gtin.analyze("7350053850019")
    b = gtin.analyze("7350053850019")
    c = gtin.analyze("7350053850018")
    assert a == b
    assert a != c


# ── error handling ─────────────────────────────────────────────────────


def test_analyze_empty_raises():
    with pytest.raises(gtin.GtinError) as exc:
        gtin.analyze("")
    assert "empty" in str(exc.value)


def test_analyze_too_long_raises():
    with pytest.raises(gtin.GtinError) as exc:
        gtin.analyze("123456789012345")  # 15 significant digits
    assert "too long" in str(exc.value)
    assert "15" in str(exc.value)


def test_gtinerror_is_valueerror():
    assert issubclass(gtin.GtinError, ValueError)


# ── batch functions ────────────────────────────────────────────────────


def test_validate_batch():
    assert gtin.validate_batch(["7350053850019", "7350053850018", ""]) == [
        True,
        False,
        False,
    ]


def test_clean_batch():
    assert gtin.clean_batch(["7-350", "abc", "0012"]) == ["7350", "", "0012"]


def test_with_check_digit_batch():
    assert gtin.with_check_digit_batch(["7350053850019", "7350053850018"]) == [
        "07350053850019",
        "07350053850019",
    ]


def test_normalize_batch_none_for_errors():
    assert gtin.normalize_batch(["7350053850019", ""]) == ["07350053850010", None]


def test_analyze_batch_returns_none_for_failures():
    results = gtin.analyze_batch(["7350053850019", "", "123456789012345"])
    assert len(results) == 3
    assert results[0].gtin14 == "07350053850019"
    assert results[1] is None  # empty
    assert results[2] is None  # too long


def test_batch_length_always_matches_input():
    items = ["7350053850019", "", "abc", "12345670"]
    assert len(gtin.validate_batch(items)) == len(items)
    assert len(gtin.analyze_batch(items)) == len(items)
    assert len(gtin.detect_format_batch(items)) == len(items)


# ── GIL release / threading ────────────────────────────────────────────


def test_validate_batch_threaded():
    # Many threads hammering validate_batch must not deadlock and must all
    # return correct results (exercises py.allow_threads).
    data = ["7350053850019", "7350053850018", "12345670"] * 1000
    expected = [True, False, True] * 1000
    results = [None] * 8

    def worker(i):
        results[i] = gtin.validate_batch(data)

    threads = [threading.Thread(target=worker, args=(i,)) for i in range(8)]
    for t in threads:
        t.start()
    for t in threads:
        t.join()

    for r in results:
        assert r == expected
