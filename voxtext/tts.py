"""Text-to-speech logic using edge-tts (Microsoft Edge neural voices)."""
import asyncio
from functools import lru_cache

import edge_tts

# Mature-sounding male neural voice per supported language (chosen for a
# natural, mid-life (~40s) timbre rather than a young/energetic read).
MALE_VOICES = {
    "en": "en-US-ChristopherNeural",
    "fa": "fa-IR-FaridNeural",
    "it": "it-IT-DiegoNeural",
    "ar": "ar-SA-HamedNeural",
    "tr": "tr-TR-AhmetNeural",
    "es": "es-ES-AlvaroNeural",
    "zh-cn": "zh-CN-YunyangNeural",
    "de": "de-DE-ConradNeural",
    "fr": "fr-FR-HenriNeural",
    "ro": "ro-RO-EmilNeural",
    "hi": "hi-IN-MadhurNeural",
    "uk": "uk-UA-OstapNeural",
}

# Default speaking rate offset (percent, relative to the voice's normal pace).
DEFAULT_SPEED = -15

# Slight pitch drop to deepen the voice toward a mid-life (~40s) timbre.
PITCH = "-8Hz"


async def _synthesize(text: str, voice: str, rate: str) -> bytes:
    communicate = edge_tts.Communicate(text, voice, rate=rate, pitch=PITCH)
    chunks = bytearray()
    async for chunk in communicate.stream():
        if chunk["type"] == "audio":
            chunks.extend(chunk["data"])
    return bytes(chunks)


@lru_cache(maxsize=128)
def text_to_speech(text: str, lang: str = "en", speed: int = DEFAULT_SPEED) -> bytes:
    """Convert text to speech using a natural male voice and return MP3 bytes.

    Cached: repeated requests for the same (text, lang, speed) return instantly.

    Args:
        text: The text to convert to speech.
        lang: Language code (e.g., 'en', 'es', 'fr').
        speed: Speaking rate offset in percent, e.g. -50 (slower) to +50 (faster).

    Returns:
        MP3 audio data as bytes.
    """
    voice = MALE_VOICES.get(lang, MALE_VOICES["en"])
    rate = f"{speed:+d}%"
    return asyncio.run(_synthesize(text, voice, rate))
