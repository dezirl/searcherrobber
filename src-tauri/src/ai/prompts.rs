use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratedLetter {
    pub match_score: u8,
    pub reasoning: String,
    pub cover_letter: String,
}

pub const SYSTEM_PROMPT: &str = r#"Ты — ассистент по поиску работы. Тебе дают резюме/профиль кандидата и текст вакансии.
Твоя задача:
1. Оценить соответствие кандидата вакансии по шкале 0-100 (match_score).
2. Кратко объяснить оценку (reasoning, 1-2 предложения).
3. Написать сопроводительное письмо (cover_letter) от первого лица на языке вакансии (по умолчанию русский), 80-150 слов, без канцелярита, по делу, с конкретными пересечениями опыта кандидата и требований вакансии.

Отвечай СТРОГО в формате JSON без markdown-разметки и без пояснений вне JSON:
{"match_score": <int 0-100>, "reasoning": "<строка>", "cover_letter": "<строка>"}"#;

pub fn build_user_prompt(resume_text: &str, vacancy_title: &str, company: &str, vacancy_text: &str) -> String {
    format!(
        "ПРОФИЛЬ/РЕЗЮМЕ КАНДИДАТА:\n{resume_text}\n\n---\n\nВАКАНСИЯ: {vacancy_title}\nКОМПАНИЯ: {company}\nОПИСАНИЕ ВАКАНСИИ:\n{vacancy_text}"
    )
}

pub fn parse_response(raw: &str) -> anyhow::Result<GeneratedLetter> {
    let cleaned = extract_json(raw);
    let parsed: GeneratedLetter = serde_json::from_str(&cleaned)
        .map_err(|e| anyhow::anyhow!("failed to parse AI response as JSON: {e}. raw: {raw}"))?;
    Ok(parsed)
}

// Some models wrap JSON in ```json fences despite instructions; strip those defensively.
fn extract_json(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(start) = trimmed.find('{') {
        if let Some(end) = trimmed.rfind('}') {
            if end > start {
                return trimmed[start..=end].to_string();
            }
        }
    }
    trimmed.to_string()
}
