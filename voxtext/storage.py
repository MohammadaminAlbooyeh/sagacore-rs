"""Saves generated audio to the user's local Downloads folder."""
from datetime import datetime
from pathlib import Path

DOWNLOADS_DIR = Path.home() / "Downloads"


def save_to_downloads(audio_bytes: bytes, language: str) -> Path:
    """Write MP3 bytes to ~/Downloads with a unique, timestamped filename.

    Returns:
        The full path of the saved file.
    """
    DOWNLOADS_DIR.mkdir(parents=True, exist_ok=True)
    timestamp = datetime.now().strftime("%Y%m%d_%H%M%S_%f")
    safe_language = language.lower().replace(" ", "_")
    file_path = DOWNLOADS_DIR / f"voxtext_{safe_language}_{timestamp}.mp3"
    file_path.write_bytes(audio_bytes)
    return file_path
