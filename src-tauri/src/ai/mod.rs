pub mod ollama;
pub mod openai_compat;
pub mod prompts;

use crate::db::models::{get_setting, set_setting};
use crate::secrets;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AiConfig {
    Ollama {
        base_url: String,
        model: String,
    },
    OpenAiCompat {
        base_url: String,
        model: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        api_key: Option<String>,
    },
}

impl AiConfig {
    pub async fn generate_raw(
        &self,
        http: &reqwest::Client,
        system_prompt: &str,
        user_prompt: &str,
    ) -> anyhow::Result<String> {
        match self {
            AiConfig::Ollama { base_url, model } => {
                ollama::generate(http, base_url, model, system_prompt, user_prompt).await
            }
            AiConfig::OpenAiCompat {
                base_url,
                model,
                api_key,
            } => {
                openai_compat::generate(
                    http,
                    base_url,
                    model,
                    api_key.as_deref(),
                    system_prompt,
                    user_prompt,
                )
                .await
            }
        }
    }

    pub async fn generate_cover_letter(
        &self,
        http: &reqwest::Client,
        resume_text: &str,
        vacancy_title: &str,
        company: &str,
        vacancy_text: &str,
    ) -> anyhow::Result<prompts::GeneratedLetter> {
        let user_prompt = prompts::build_user_prompt(resume_text, vacancy_title, company, vacancy_text);
        let raw = self
            .generate_raw(http, prompts::SYSTEM_PROMPT, &user_prompt)
            .await?;
        prompts::parse_response(&raw)
    }
}

const KEY_KIND: &str = "ai_provider_kind";
const KEY_OLLAMA_BASE_URL: &str = "ai_ollama_base_url";
const KEY_OLLAMA_MODEL: &str = "ai_ollama_model";
const KEY_OPENAI_BASE_URL: &str = "ai_openai_base_url";
const KEY_OPENAI_MODEL: &str = "ai_openai_model";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSettingsView {
    pub kind: String, // "ollama" | "openai_compat" | "unset"
    pub ollama_base_url: String,
    pub ollama_model: String,
    pub openai_base_url: String,
    pub openai_model: String,
    pub has_api_key: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AiSettingsInput {
    pub kind: String,
    pub ollama_base_url: String,
    pub ollama_model: String,
    pub openai_base_url: String,
    pub openai_model: String,
    /// Only set when the user is changing the key; omitted/empty means "keep existing".
    pub api_key: Option<String>,
}

pub async fn load_settings_view(db: &SqlitePool) -> anyhow::Result<AiSettingsView> {
    let kind = get_setting(db, KEY_KIND).await?.unwrap_or_else(|| "unset".into());
    let ollama_base_url = get_setting(db, KEY_OLLAMA_BASE_URL)
        .await?
        .unwrap_or_else(|| "http://localhost:11434".into());
    let ollama_model = get_setting(db, KEY_OLLAMA_MODEL).await?.unwrap_or_default();
    let openai_base_url = get_setting(db, KEY_OPENAI_BASE_URL).await?.unwrap_or_default();
    let openai_model = get_setting(db, KEY_OPENAI_MODEL).await?.unwrap_or_default();
    let has_api_key = secrets::get_secret(secrets::keys::AI_API_KEY)?.is_some();

    Ok(AiSettingsView {
        kind,
        ollama_base_url,
        ollama_model,
        openai_base_url,
        openai_model,
        has_api_key,
    })
}

pub async fn save_settings(db: &SqlitePool, input: &AiSettingsInput) -> anyhow::Result<()> {
    set_setting(db, KEY_KIND, &input.kind).await?;
    set_setting(db, KEY_OLLAMA_BASE_URL, &input.ollama_base_url).await?;
    set_setting(db, KEY_OLLAMA_MODEL, &input.ollama_model).await?;
    set_setting(db, KEY_OPENAI_BASE_URL, &input.openai_base_url).await?;
    set_setting(db, KEY_OPENAI_MODEL, &input.openai_model).await?;
    if let Some(key) = &input.api_key {
        if !key.is_empty() {
            secrets::set_secret(secrets::keys::AI_API_KEY, key)?;
        }
    }
    Ok(())
}

pub async fn build_active_config(db: &SqlitePool) -> anyhow::Result<AiConfig> {
    let view = load_settings_view(db).await?;
    match view.kind.as_str() {
        "ollama" => Ok(AiConfig::Ollama {
            base_url: view.ollama_base_url,
            model: view.ollama_model,
        }),
        "openai_compat" => {
            let api_key = secrets::get_secret(secrets::keys::AI_API_KEY)?;
            Ok(AiConfig::OpenAiCompat {
                base_url: view.openai_base_url,
                model: view.openai_model,
                api_key,
            })
        }
        other => anyhow::bail!("AI provider not configured (kind = {other:?}). Set it up in Settings first."),
    }
}
