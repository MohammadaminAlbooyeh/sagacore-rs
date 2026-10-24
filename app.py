import streamlit as st
from voxtext.tts import text_to_speech, DEFAULT_SPEED
from voxtext.languages import SUPPORTED_LANGUAGES
from voxtext.stats import get_stats, increment_stats
from voxtext.storage import save_to_downloads

st.set_page_config(page_title="VoxText - Text to Speech", page_icon="🎙️", layout="centered")

st.title("🎙️ VoxText - Text to Speech Converter")

if "history" not in st.session_state:
    st.session_state.history = []

with st.sidebar:
    st.header("Settings")
    language_name = st.selectbox("Language", list(SUPPORTED_LANGUAGES.keys()))
    language_code = SUPPORTED_LANGUAGES[language_name]
    speed = st.slider(
        "Speech Speed",
        min_value=-50,
        max_value=50,
        value=DEFAULT_SPEED,
        step=5,
        format="%d%%",
        help="Negative values slow the speech down (useful for language learners), positive values speed it up.",
    )

    st.divider()
    st.header("📊 Dashboard")
    stats = get_stats()
    st.metric("Total Conversions", stats["total_conversions"])
    st.metric("Total Characters", stats["total_characters"])
    st.metric("Avg Characters/Conversion", stats["avg_characters"])

    st.subheader("Per Language")
    if stats["per_language"]:
        st.bar_chart(stats["per_language"])
    else:
        st.text("No conversions yet.")

st.subheader("Input Text")
text_input = st.text_area("Enter text to convert", height=200, placeholder="Type or paste your text here...")

col1, col2 = st.columns([1, 4])
with col1:
    convert_btn = st.button("Convert to Speech", type="primary", use_container_width=True)

if convert_btn and text_input.strip():
    with st.spinner("Generating audio..."):
        try:
            audio_bytes = text_to_speech(text_input, language_code, speed)
            increment_stats(language_name, len(text_input))
            saved_path = save_to_downloads(audio_bytes, language_name)
            st.session_state.history.insert(0, {
                "text": text_input,
                "language": language_name,
                "speed": speed,
                "audio": audio_bytes,
                "saved_path": saved_path,
            })
            st.success(f"Audio generated and saved to: {saved_path}")
            st.audio(audio_bytes, format="audio/mp3")
            st.download_button(
                label="Download MP3",
                data=audio_bytes,
                file_name="voxtext_output.mp3",
                mime="audio/mp3"
            )
        except Exception as e:
            st.error(f"Error: {e}")
elif convert_btn:
    st.warning("Please enter some text first.")

if st.session_state.history:
    st.divider()
    st.subheader("🕑 Session History")
    for i, entry in enumerate(st.session_state.history):
        preview = entry["text"][:60] + ("…" if len(entry["text"]) > 60 else "")
        label = f"{entry['language']} ({entry['speed']:+d}%) — {preview}"
        with st.expander(label):
            st.audio(entry["audio"], format="audio/mp3")
            st.caption(f"Saved to: {entry['saved_path']}")
            st.download_button(
                label="Download MP3",
                data=entry["audio"],
                file_name=f"voxtext_output_{i}.mp3",
                mime="audio/mp3",
                key=f"history_download_{i}",
            )
