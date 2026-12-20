//! Cloud speech-to-text manager.
//!
//! Captured 16 kHz mono audio is encoded as WAV and sent to the selected
//! provider. Nothing is downloaded or inferred locally.

use crate::audio_toolkit::chunking::join_transcripts;
use crate::audio_toolkit::{
    apply_custom_words, normalize_transcription_output, remove_filler_words, OutputLanguageEvidence,
};
use crate::chinese_script::{chinese_variety_for_text, convert_chinese_script};
use crate::language_detection::{LanguageDecision, LanguageSource};
use crate::languages::language_identity;
use crate::settings::{
    get_settings, AppSettings, CloudTranscriptionProtocol, CloudTranscriptionProvider,
};
use anyhow::{anyhow, bail, Context, Result};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use log::{debug, info};
use reqwest::multipart::{Form, Part};
use reqwest::Response;
use serde_json::{json, Value};
use std::io::Cursor;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::AppHandle;

const SAMPLE_RATE: usize = 16_000;
const MAX_CHUNK_SECONDS: usize = 6 * 60;
const MAX_CHUNK_SAMPLES: usize = SAMPLE_RATE * MAX_CHUNK_SECONDS;
const QUIET_SEARCH_SECONDS: usize = 2;
const QUIET_FRAME_SAMPLES: usize = 512;
const ASSEMBLYAI_TIMEOUT: Duration = Duration::from_secs(180);

/// A finished cloud transcription.
pub struct Transcription {
    pub text: String,
    pub language: Option<LanguageDecision>,
}

struct ResolvedConfig {
    settings: AppSettings,
    provider: CloudTranscriptionProvider,
    api_key: String,
    model: String,
    language: Option<String>,
    custom_words: Vec<String>,
    vocabulary_prompted: bool,
}

#[derive(Clone)]
pub struct CloudTranscriptionManager {
    app_handle: AppHandle,
    client: reqwest::Client,
}

impl CloudTranscriptionManager {
    pub fn new(app_handle: AppHandle) -> Self {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(15))
            .timeout(Duration::from_secs(120))
            .user_agent(concat!("Handy-Cloud/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("Failed to build HTTP client");

        Self { app_handle, client }
    }

    /// The user-facing reason the current provider cannot transcribe, if any.
    pub fn configuration_error(&self) -> Option<String> {
        resolve_config(&get_settings(&self.app_handle))
            .err()
            .map(|error| error.to_string())
    }

    pub fn provider_label(&self) -> String {
        let settings = get_settings(&self.app_handle);
        settings
            .active_cloud_transcription_provider()
            .map(|provider| provider.label.clone())
            .unwrap_or_else(|| "Cloud".to_string())
    }

    pub async fn transcribe(&self, audio: Vec<f32>) -> Result<Transcription> {
        self.transcribe_with_progress(audio, None).await
    }

    pub async fn transcribe_with_progress(
        &self,
        audio: Vec<f32>,
        progress: Option<Arc<dyn Fn(u8) + Send + Sync>>,
    ) -> Result<Transcription> {
        let settings = get_settings(&self.app_handle);
        let config = resolve_config(&settings)?;

        if audio.is_empty() {
            return Ok(Transcription {
                text: String::new(),
                language: language_decision(config.language.as_deref()),
            });
        }

        let started = Instant::now();
        let chunks = split_audio(&audio);
        let total = chunks.len();
        let mut texts = Vec::with_capacity(total);

        for (index, chunk) in chunks.iter().enumerate() {
            let wav = encode_wav(chunk)?;
            debug!(
                "Cloud transcription: provider={} model={} chunk={}/{} samples={}",
                config.provider.id,
                config.model,
                index + 1,
                total,
                chunk.len()
            );
            let text = self.transcribe_chunk(&config, &wav).await?;
            texts.push(text);
            if let Some(progress) = &progress {
                progress((((index + 1) * 100) / total.max(1)).min(100) as u8);
            }
        }

        let raw = join_transcripts(&texts);
        let text = finish_text(
            raw,
            &config.settings,
            config.language.as_deref(),
            config.vocabulary_prompted,
        );

        let audio_secs = audio.len() as f64 / SAMPLE_RATE as f64;
        info!(
            "Cloud transcription completed in {:.2}s for {:.2}s of audio using {} ({})",
            started.elapsed().as_secs_f64(),
            audio_secs,
            config.provider.label,
            config.model
        );

        Ok(Transcription {
            text,
            language: language_decision(config.language.as_deref()),
        })
    }

    async fn transcribe_chunk(&self, config: &ResolvedConfig, wav: &[u8]) -> Result<String> {
        let result = match config.provider.protocol {
            CloudTranscriptionProtocol::OpenAi => self.transcribe_openai(config, wav).await,
            CloudTranscriptionProtocol::GoogleGemini => self.transcribe_gemini(config, wav).await,
            CloudTranscriptionProtocol::XAi => self.transcribe_xai(config, wav).await,
            CloudTranscriptionProtocol::Deepgram => self.transcribe_deepgram(config, wav).await,
            CloudTranscriptionProtocol::AssemblyAi => self.transcribe_assemblyai(config, wav).await,
            CloudTranscriptionProtocol::ElevenLabs => self.transcribe_elevenlabs(config, wav).await,
        };

        result.with_context(|| format!("{} transcription failed", config.provider.label))
    }

    fn openai_form(config: &ResolvedConfig, wav: &[u8]) -> Result<Form> {
        let mut form = Form::new().text("model", config.model.clone());
        if let Some(language) = &config.language {
            form = form.text("language", language.clone());
        }
        if config.vocabulary_prompted {
            form = form.text(
                "prompt",
                format!("Vocabulary: {}", config.custom_words.join(", ")),
            );
        }
        let file = Part::bytes(wav.to_vec())
            .file_name("handy-cloud.wav")
            .mime_str("audio/wav")?;
        Ok(form.part("file", file))
    }

    async fn transcribe_openai(&self, config: &ResolvedConfig, wav: &[u8]) -> Result<String> {
        let url = format!(
            "{}/audio/transcriptions",
            config.provider.base_url.trim_end_matches('/')
        );
        let mut request = self
            .client
            .post(url)
            .multipart(Self::openai_form(config, wav)?);
        if !config.api_key.is_empty() {
            request = request.bearer_auth(&config.api_key);
        }
        let body = response_json(request.send().await?, &config.provider.label).await?;
        extract_text_field(&body, "/text")
            .ok_or_else(|| anyhow!("{} returned no transcript", config.provider.label))
    }

    async fn transcribe_xai(&self, config: &ResolvedConfig, wav: &[u8]) -> Result<String> {
        let url = format!("{}/v1/stt", config.provider.base_url.trim_end_matches('/'));
        let mut form = Form::new()
            .text("model", config.model.clone())
            .text("format", "true");
        if let Some(language) = &config.language {
            form = form.text("language", language.clone());
        }
        if config.vocabulary_prompted {
            for term in &config.custom_words {
                form = form.text("keyterm", term.clone());
            }
        }
        // xAI requires the file field last.
        let file = Part::bytes(wav.to_vec())
            .file_name("handy-cloud.wav")
            .mime_str("audio/wav")?;
        form = form.part("file", file);

        let body = response_json(
            self.client
                .post(url)
                .bearer_auth(&config.api_key)
                .multipart(form)
                .send()
                .await?,
            &config.provider.label,
        )
        .await?;
        extract_text_field(&body, "/text").ok_or_else(|| anyhow!("xAI returned no transcript"))
    }

    async fn transcribe_elevenlabs(&self, config: &ResolvedConfig, wav: &[u8]) -> Result<String> {
        let url = format!(
            "{}/v1/speech-to-text",
            config.provider.base_url.trim_end_matches('/')
        );
        let mut form = Form::new().text("model_id", config.model.clone());
        if let Some(language) = &config.language {
            form = form.text("language_code", language.clone());
        }
        let file = Part::bytes(wav.to_vec())
            .file_name("handy-cloud.wav")
            .mime_str("audio/wav")?;
        form = form.part("file", file);

        let body = response_json(
            self.client
                .post(url)
                .header("xi-api-key", &config.api_key)
                .multipart(form)
                .send()
                .await?,
            &config.provider.label,
        )
        .await?;
        extract_text_field(&body, "/text")
            .ok_or_else(|| anyhow!("ElevenLabs returned no transcript"))
    }

    async fn transcribe_deepgram(&self, config: &ResolvedConfig, wav: &[u8]) -> Result<String> {
        let mut url = format!(
            "{}/v1/listen?model={}&smart_format=true&punctuate=true",
            config.provider.base_url.trim_end_matches('/'),
            urlencode(&config.model)
        );
        if let Some(language) = &config.language {
            url.push_str(&format!("&language={}", urlencode(language)));
        }

        let body = response_json(
            self.client
                .post(url)
                .header("Authorization", format!("Token {}", config.api_key))
                .header("Content-Type", "audio/wav")
                .body(wav.to_vec())
                .send()
                .await?,
            &config.provider.label,
        )
        .await?;
        extract_text_field(&body, "/results/channels/0/alternatives/0/transcript")
            .ok_or_else(|| anyhow!("Deepgram returned no transcript"))
    }

    async fn transcribe_gemini(&self, config: &ResolvedConfig, wav: &[u8]) -> Result<String> {
        let url = format!(
            "{}/models/{}:generateContent",
            config.provider.base_url.trim_end_matches('/'),
            config.model
        );

        let mut transcription_config = serde_json::Map::new();
        if let Some(language) = &config.language {
            transcription_config.insert("languageCodes".to_string(), json!([language]));
        }
        if config.vocabulary_prompted {
            transcription_config.insert("customVocabulary".to_string(), json!(config.custom_words));
        }

        let mut generation_config = serde_json::Map::new();
        if !transcription_config.is_empty() {
            generation_config.insert(
                "audioTranscriptionConfig".to_string(),
                Value::Object(transcription_config),
            );
        }

        let mut parts = vec![json!({
            "inlineData": {
                "mimeType": "audio/wav",
                "data": BASE64.encode(wav)
            }
        })];
        // Dedicated transcription models take audio directly. General Gemini
        // models need a short instruction to return only the transcript.
        if !config.model.starts_with("gemini-transcribe") {
            parts.push(json!({
                "text": "Transcribe the speech in this audio verbatim. Return only the transcript, with no commentary or quotes."
            }));
        }

        let mut request_body = json!({
            "contents": [{ "parts": parts }]
        });
        if !generation_config.is_empty() {
            request_body["generationConfig"] = Value::Object(generation_config);
        }

        let body = response_json(
            self.client
                .post(url)
                .header("x-goog-api-key", &config.api_key)
                .json(&request_body)
                .send()
                .await?,
            &config.provider.label,
        )
        .await?;

        gemini_text(&body).ok_or_else(|| anyhow!("Gemini returned no transcript"))
    }

    async fn transcribe_assemblyai(&self, config: &ResolvedConfig, wav: &[u8]) -> Result<String> {
        let base = config.provider.base_url.trim_end_matches('/');

        let upload = response_json(
            self.client
                .post(format!("{base}/v2/upload"))
                .header("authorization", &config.api_key)
                .header("content-type", "application/octet-stream")
                .body(wav.to_vec())
                .send()
                .await?,
            "AssemblyAI upload",
        )
        .await?;
        let upload_url = extract_text_field(&upload, "/upload_url")
            .ok_or_else(|| anyhow!("AssemblyAI upload returned no URL"))?;

        let mut request_body = json!({
            "audio_url": upload_url,
            "speech_models": [config.model]
        });
        if let Some(language) = &config.language {
            request_body["language_code"] = json!(language);
        } else {
            request_body["language_detection"] = json!(true);
        }

        let submitted = response_json(
            self.client
                .post(format!("{base}/v2/transcript"))
                .header("authorization", &config.api_key)
                .json(&request_body)
                .send()
                .await?,
            "AssemblyAI",
        )
        .await?;
        let id = extract_text_field(&submitted, "/id")
            .ok_or_else(|| anyhow!("AssemblyAI returned no transcript id"))?;

        let poll_url = format!("{base}/v2/transcript/{id}");
        let deadline = Instant::now() + ASSEMBLYAI_TIMEOUT;
        loop {
            let result = response_json(
                self.client
                    .get(&poll_url)
                    .header("authorization", &config.api_key)
                    .send()
                    .await?,
                "AssemblyAI",
            )
            .await?;
            match result.get("status").and_then(Value::as_str) {
                Some("completed") => {
                    return extract_text_field(&result, "/text")
                        .ok_or_else(|| anyhow!("AssemblyAI returned no transcript"));
                }
                Some("error") => {
                    let error = result
                        .get("error")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown error");
                    bail!("AssemblyAI transcription failed: {error}");
                }
                _ if Instant::now() >= deadline => {
                    bail!("AssemblyAI transcription timed out");
                }
                _ => tokio::time::sleep(Duration::from_secs(1)).await,
            }
        }
    }
}

fn resolve_config(settings: &AppSettings) -> Result<ResolvedConfig> {
    let provider = settings
        .active_cloud_transcription_provider()
        .cloned()
        .ok_or_else(|| anyhow!("No cloud transcription provider is selected"))?;
    let provider_id = provider.id.clone();
    let model = settings
        .cloud_transcription_models
        .get(&provider_id)
        .cloned()
        .unwrap_or_default()
        .trim()
        .to_string();
    if model.is_empty() {
        bail!("No model is selected for {}", provider.label);
    }
    if provider.base_url.trim().is_empty() {
        bail!("No endpoint is configured for {}", provider.label);
    }
    let api_key = settings
        .cloud_transcription_api_keys
        .get(&provider_id)
        .cloned()
        .unwrap_or_default()
        .trim()
        .to_string();
    if api_key.is_empty() && provider.id != "custom" {
        bail!("An API key is required for {}", provider.label);
    }

    let language = match settings.selected_language.trim() {
        "" | "auto" => None,
        code => Some(language_identity(code)),
    };
    let custom_words = settings
        .custom_words
        .iter()
        .map(|word| word.trim().to_string())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>();
    let vocabulary_prompted = !custom_words.is_empty()
        && matches!(
            provider.protocol,
            CloudTranscriptionProtocol::GoogleGemini | CloudTranscriptionProtocol::XAi
        )
        || (!custom_words.is_empty() && matches!(provider.id.as_str(), "openai" | "groq"));

    Ok(ResolvedConfig {
        settings: settings.clone(),
        provider,
        api_key,
        model,
        language,
        custom_words,
        vocabulary_prompted,
    })
}

fn language_decision(selected: Option<&str>) -> Option<LanguageDecision> {
    selected.map(|language| LanguageDecision {
        language: Some(language.to_string()),
        source: LanguageSource::Selected,
    })
}

fn split_audio(audio: &[f32]) -> Vec<Vec<f32>> {
    if audio.len() <= MAX_CHUNK_SAMPLES {
        return vec![audio.to_vec()];
    }

    let mut chunks = Vec::new();
    let mut start = 0;
    while audio.len() - start > MAX_CHUNK_SAMPLES {
        let cut = find_quiet_cut(&audio[start..]);
        chunks.push(audio[start..start + cut].to_vec());
        start += cut;
    }
    if start < audio.len() {
        chunks.push(audio[start..].to_vec());
    }
    chunks
}

fn find_quiet_cut(audio: &[f32]) -> usize {
    let search_start = MAX_CHUNK_SAMPLES.saturating_sub(SAMPLE_RATE * QUIET_SEARCH_SECONDS);
    let mut best_cut = MAX_CHUNK_SAMPLES;
    let mut best_energy = f32::MAX;
    let mut at = search_start;
    while at + QUIET_FRAME_SAMPLES <= MAX_CHUNK_SAMPLES && at + QUIET_FRAME_SAMPLES <= audio.len() {
        let frame = &audio[at..at + QUIET_FRAME_SAMPLES];
        let energy = frame.iter().map(|sample| sample * sample).sum::<f32>();
        if energy < best_energy {
            best_energy = energy;
            best_cut = at + QUIET_FRAME_SAMPLES;
        }
        at += QUIET_FRAME_SAMPLES;
    }
    best_cut.max(1)
}

fn encode_wav(samples: &[f32]) -> Result<Vec<u8>> {
    let mut cursor = Cursor::new(Vec::new());
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE as u32,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec)?;
        for &sample in samples {
            let value = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
            writer.write_sample(value)?;
        }
        writer.finalize()?;
    }
    Ok(cursor.into_inner())
}

async fn response_json(response: Response, provider: &str) -> Result<Value> {
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    if !status.is_success() {
        bail!("{provider} error ({status}): {}", excerpt(&body));
    }
    serde_json::from_str(&body)
        .with_context(|| format!("{provider} returned invalid JSON: {}", excerpt(&body)))
}

fn excerpt(body: &str) -> String {
    let flat = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > 500 {
        format!("{}…", flat.chars().take(500).collect::<String>())
    } else if flat.is_empty() {
        "empty response".to_string()
    } else {
        flat
    }
}

fn extract_text_field(value: &Value, pointer: &str) -> Option<String> {
    value
        .pointer(pointer)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_string)
}

fn gemini_text(value: &Value) -> Option<String> {
    let parts = value
        .pointer("/candidates/0/content/parts")
        .and_then(Value::as_array)?;
    let mut text = String::new();
    for part in parts {
        if part.get("thought").and_then(Value::as_bool) == Some(true) {
            continue;
        }
        if let Some(chunk) = part.get("text").and_then(Value::as_str) {
            text.push_str(chunk);
        }
    }
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}

fn urlencode(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

fn finish_text(
    raw: String,
    settings: &AppSettings,
    selected_language: Option<&str>,
    vocabulary_prompted: bool,
) -> String {
    let evidence = match selected_language {
        Some(language) => OutputLanguageEvidence::UserSelected(language.to_string()),
        None => OutputLanguageEvidence::Unknown,
    };

    let raw = match chinese_variety_for_text(&raw, &evidence) {
        Some(variety) => convert_chinese_script(&raw, variety, settings.chinese_script),
        None => raw,
    };
    let corrected = if !settings.custom_words.is_empty() && !vocabulary_prompted {
        apply_custom_words(
            &raw,
            &settings.custom_words,
            settings.word_correction_threshold,
        )
    } else {
        raw
    };
    let without_fillers = remove_filler_words(
        &corrected,
        &evidence,
        &settings.custom_filler_words,
        settings.filler_word_removal_enabled,
    );
    let text = normalize_transcription_output(&without_fillers);
    if text.chars().any(char::is_alphanumeric) {
        text
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::get_default_settings;

    #[test]
    fn wav_is_16khz_mono_pcm16() {
        let bytes = encode_wav(&[0.0, 0.5, -0.5]).unwrap();
        let reader = hound::WavReader::new(Cursor::new(bytes)).unwrap();
        let spec = reader.spec();
        assert_eq!(spec.sample_rate, 16_000);
        assert_eq!(spec.channels, 1);
        assert_eq!(spec.bits_per_sample, 16);
        assert_eq!(reader.len(), 3);
    }

    #[test]
    fn chunks_long_audio_without_losing_samples() {
        let samples = vec![0.1_f32; MAX_CHUNK_SAMPLES + 2 * SAMPLE_RATE];
        let chunks = split_audio(&samples);
        assert!(chunks.len() == 2);
        assert_eq!(chunks.iter().map(Vec::len).sum::<usize>(), samples.len());
        assert!(chunks.iter().all(|chunk| chunk.len() <= MAX_CHUNK_SAMPLES));
    }

    #[test]
    fn extracts_provider_text_shapes() {
        assert_eq!(
            extract_text_field(&serde_json::json!({"text":" hello "}), "/text"),
            Some("hello".to_string())
        );
        assert_eq!(
            extract_text_field(
                &serde_json::json!({"results":{"channels":[{"alternatives":[{"transcript":"salut"}]}]}}),
                "/results/channels/0/alternatives/0/transcript"
            ),
            Some("salut".to_string())
        );
        assert_eq!(
            gemini_text(
                &serde_json::json!({"candidates":[{"content":{"parts":[{"text":"bonjour"}]}}]})
            ),
            Some("bonjour".to_string())
        );
    }

    #[test]
    fn default_configuration_asks_for_an_api_key() {
        let settings = get_default_settings();
        let error = resolve_config(&settings).err().unwrap().to_string();
        assert!(error.contains("API key"), "unexpected error: {error}");
    }

    #[test]
    fn selected_provider_uses_its_default_model_and_normalised_language() {
        let mut settings = get_default_settings();
        settings.cloud_transcription_provider_id = "groq".to_string();
        settings
            .cloud_transcription_api_keys
            .insert("groq".to_string(), "test-key".to_string());
        settings.selected_language = "fr-FR".to_string();

        let config = resolve_config(&settings).unwrap();
        assert_eq!(config.provider.id, "groq");
        assert_eq!(config.model, "whisper-large-v3-turbo");
        assert_eq!(config.language.as_deref(), Some("fr"));
    }

    #[test]
    fn custom_provider_allows_an_empty_key_but_needs_a_model() {
        let mut settings = get_default_settings();
        settings.cloud_transcription_provider_id = "custom".to_string();
        settings
            .cloud_transcription_api_keys
            .insert("custom".to_string(), String::new());
        settings
            .cloud_transcription_models
            .insert("custom".to_string(), String::new());
        assert!(resolve_config(&settings).is_err());

        settings
            .cloud_transcription_models
            .insert("custom".to_string(), "whisper-1".to_string());
        assert!(resolve_config(&settings).is_ok());
    }
}
