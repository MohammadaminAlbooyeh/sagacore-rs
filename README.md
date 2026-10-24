# VoxText - Text to Speech Converter

VoxText is a lightweight text-to-speech web app built with Python and Streamlit. Paste or type any text, pick a language, and get natural-sounding speech you can play instantly or download as an MP3.

## Features

- Text-to-speech powered by Microsoft Edge's neural voices (via `edge-tts`), using a natural-sounding male voice for every language
- 12 supported languages: Persian, Italian, English, Arabic, Turkish, Spanish, Chinese, German, French, Romanian, Hindi, and Ukrainian
- Optional slow-speech mode for language learners
- MP3 download for every conversion
- Built-in dashboard showing total conversions, total characters processed, a per-language usage chart, and a session history with playback
- Every generated MP3 is automatically saved to your `~/Downloads` folder, in addition to the in-browser player and download button
- Cached synthesis, so repeated requests for the same text return instantly

## Tech stack

Python, Streamlit, edge-tts

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd voxtext-streamlit
```

2. Create a virtual environment (recommended):
```bash
python -m venv venv
source venv/bin/activate  # On Windows: venv\Scripts\activate
```

3. Install dependencies:
```bash
pip install -r requirements.txt
```

## Usage

Run the Streamlit app:
```bash
streamlit run app.py
```

The app will open in your browser at `http://localhost:8501`.

**Note:** edge-tts requires an internet connection, since it streams audio from Microsoft Edge's online text-to-speech service.

## Project Structure

```
voxtext-streamlit/
├── app.py                  # Streamlit UI entry point
├── voxtext/
│   ├── __init__.py         # Package marker
│   ├── tts.py              # Text-to-speech logic (gTTS wrapper, cached)
│   ├── languages.py        # Supported languages mapping
│   └── stats.py            # Dashboard statistics
├── tests/
│   └── test_tts.py         # Unit tests
├── requirements.txt        # Python dependencies
├── .gitignore
└── LICENSE
```

## Running Tests

```bash
pytest tests/
```

## Supported Languages

Persian, Italian, English, Arabic, Turkish, Spanish, Chinese, German, French, Romanian, Hindi, Ukrainian.

## License

MIT License - see [LICENSE](LICENSE) for details.
