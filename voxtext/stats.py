"""Dashboard statistics calculations."""
import json
from pathlib import Path
from threading import Lock

STATS_FILE = Path(__file__).parent.parent / "stats.json"
_lock = Lock()

def _default_stats() -> dict:
    return {
        "total_conversions": 0,
        "total_characters": 0,
        "per_language": {}
    }


def _load_stats() -> dict:
    if STATS_FILE.exists():
        try:
            with open(STATS_FILE, "r") as f:
                return json.load(f)
        except (json.JSONDecodeError, OSError):
            pass
    return _default_stats()


def _save_stats(stats: dict) -> None:
    with open(STATS_FILE, "w") as f:
        json.dump(stats, f)


def get_stats() -> dict:
    """Get current statistics."""
    with _lock:
        stats = _load_stats()
        total = stats["total_conversions"]
        chars = stats["total_characters"]
        stats["avg_characters"] = chars // total if total > 0 else 0
        return stats


def increment_stats(language: str, char_count: int) -> None:
    """Increment statistics after a conversion."""
    with _lock:
        stats = _load_stats()
        stats["total_conversions"] += 1
        stats["total_characters"] += char_count
        stats["per_language"][language] = stats["per_language"].get(language, 0) + 1
        _save_stats(stats)