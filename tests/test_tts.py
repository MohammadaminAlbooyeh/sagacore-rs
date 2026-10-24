"""Unit tests for TTS and stats logic."""
import pytest
from voxtext.tts import text_to_speech
from voxtext.stats import get_stats, increment_stats
from voxtext.languages import SUPPORTED_LANGUAGES
from voxtext.storage import save_to_downloads, DOWNLOADS_DIR


class TestTTS:
    def test_text_to_speech_returns_bytes(self):
        audio = text_to_speech("Hello world", "en")
        assert isinstance(audio, bytes)
        assert len(audio) > 0

    def test_text_to_speech_different_languages(self):
        for lang_code in ["en", "es", "fr", "de"]:
            audio = text_to_speech("Test", lang_code)
            assert isinstance(audio, bytes)
            assert len(audio) > 0

    def test_text_to_speech_custom_speed(self):
        audio = text_to_speech("Slow test", "en", -40)
        assert isinstance(audio, bytes)
        assert len(audio) > 0

    def test_text_to_speech_is_cached(self):
        first = text_to_speech("Cache me", "en", -15)
        second = text_to_speech("Cache me", "en", -15)
        assert first is second


class TestStorage:
    def test_save_to_downloads_writes_file(self):
        path = save_to_downloads(b"fake mp3 data", "English")
        try:
            assert path.exists()
            assert path.parent == DOWNLOADS_DIR
            assert path.read_bytes() == b"fake mp3 data"
        finally:
            path.unlink(missing_ok=True)


class TestStats:
    def test_get_stats_default(self):
        stats = get_stats()
        assert "total_conversions" in stats
        assert "total_characters" in stats
        assert "per_language" in stats
        assert "avg_characters" in stats

    def test_increment_stats(self):
        initial = get_stats()
        initial_conversions = initial["total_conversions"]
        
        increment_stats("English", 100)
        
        updated = get_stats()
        assert updated["total_conversions"] == initial_conversions + 1
        assert updated["total_characters"] == initial["total_characters"] + 100
        assert updated["per_language"]["English"] == initial["per_language"].get("English", 0) + 1

    def test_avg_characters_calculation(self):
        stats = get_stats()
        if stats["total_conversions"] > 0:
            expected_avg = stats["total_characters"] // stats["total_conversions"]
            assert stats["avg_characters"] == expected_avg


class TestLanguages:
    def test_supported_languages_not_empty(self):
        assert len(SUPPORTED_LANGUAGES) > 0

    def test_language_codes_are_strings(self):
        for name, code in SUPPORTED_LANGUAGES.items():
            assert isinstance(name, str)
            assert isinstance(code, str)
            assert len(code) >= 2

    def test_supports_twelve_languages(self):
        assert len(SUPPORTED_LANGUAGES) == 12