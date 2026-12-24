mod db;
mod llm;
mod metrics;

use chrono::Utc;
use metrics::MetricsSummary;
use serde::{Deserialize, Serialize};
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::SqlitePool;
use tauri::Manager;
use tauri_plugin_store::StoreExt;
use uuid::Uuid;

const STORE_FILE: &str = "app_settings.json";
const KEY_API_KEY: &str = "api_key";
const KEY_LLM_PROVIDER: &str = "llm_provider";

#[derive(Debug, Serialize, Deserialize, sqlx::FromRow, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Lead {
    pub id: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub last_contacted: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

struct AppState {
    db: SqlitePool,
}

// ── Key/value store helpers ───────────────────────────────────────────────────

/// Decides which provider and key to use from the saved settings.
/// LM Studio runs locally, so it does not need a key.
fn resolve_llm_config(
    provider: Option<String>,
    api_key: Option<String>,
) -> Result<(String, String), String> {
    let provider = provider.unwrap_or_else(|| "anthropic".to_string());
    let api_key = api_key.unwrap_or_default();

    match provider.as_str() {
        "none" => {
            Err("AI features are disabled. Update your Settings to enable them.".to_string())
        }
        "lmstudio" => Ok((provider, api_key)),
        _ if api_key.trim().is_empty() => {
            Err("API key not configured. Please add your API key in Settings.".to_string())
        }
        _ => Ok((provider, api_key)),
    }
}

fn read_setting(app: &tauri::AppHandle, key: &str) -> Result<Option<String>, String> {
    let store = app.store(STORE_FILE).map_err(|e| e.to_string())?;
    Ok(store.get(key).and_then(|v| v.as_str().map(str::to_string)))
}

fn get_llm_config(app: &tauri::AppHandle) -> Result<(String, String), String> {
    resolve_llm_config(
        read_setting(app, KEY_LLM_PROVIDER)?,
        read_setting(app, KEY_API_KEY)?,
    )
}

// ── Config commands ───────────────────────────────────────────────────────────

/// True once the user has finished setup, including choosing no AI or a local model.
#[tauri::command]
async fn is_configured(app: tauri::AppHandle) -> Result<bool, String> {
    let provider = read_setting(&app, KEY_LLM_PROVIDER)?;
    if provider.as_deref() == Some("none") {
        return Ok(true);
    }
    Ok(resolve_llm_config(provider, read_setting(&app, KEY_API_KEY)?).is_ok())
}

#[tauri::command]
async fn set_api_key(app: tauri::AppHandle, provider: String, key: String) -> Result<(), String> {
    let store = app.store(STORE_FILE).map_err(|e| e.to_string())?;
    store.set(KEY_LLM_PROVIDER, serde_json::json!(provider));
    store.set(KEY_API_KEY, serde_json::json!(key));
    store.save().map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_llm_provider(app: tauri::AppHandle) -> Result<String, String> {
    Ok(read_setting(&app, KEY_LLM_PROVIDER)?.unwrap_or_else(|| "anthropic".to_string()))
}

#[tauri::command]
async fn test_lmstudio_connection() -> Result<bool, String> {
    let client = reqwest::Client::new();
    let resp = client.get("http://127.0.0.1:1234/v1/models").send().await;
    match resp {
        Ok(r) if r.status().is_success() => Ok(true),
        Ok(r) => Err(format!("Server reachable but returned error: {}", r.status())),
        Err(e) => Err(format!("Could not connect. Is LM Studio running? ({})", e)),
    }
}

// ── Lead CRUD commands ────────────────────────────────────────────────────────

#[tauri::command]
async fn get_leads(state: tauri::State<'_, AppState>) -> Result<Vec<Lead>, String> {
    sqlx::query_as::<_, Lead>("SELECT * FROM leads ORDER BY updated_at DESC")
        .fetch_all(&state.db)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn create_lead(
    state: tauri::State<'_, AppState>,
    name: String,
    email: Option<String>,
    phone: Option<String>,
    status: String,
    notes: Option<String>,
) -> Result<Lead, String> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO leads (id, name, email, phone, last_contacted, status, notes, created_at, updated_at)
         VALUES (?, ?, ?, ?, NULL, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&name)
    .bind(&email)
    .bind(&phone)
    .bind(&status)
    .bind(&notes)
    .bind(&now)
    .bind(&now)
    .execute(&state.db)
    .await
    .map_err(|e| e.to_string())?;

    sqlx::query_as::<_, Lead>("SELECT * FROM leads WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn update_lead(
    state: tauri::State<'_, AppState>,
    id: String,
    name: String,
    email: Option<String>,
    phone: Option<String>,
    status: String,
    notes: Option<String>,
    last_contacted: Option<String>,
) -> Result<Lead, String> {
    let now = Utc::now().to_rfc3339();

    sqlx::query(
        "UPDATE leads SET name=?, email=?, phone=?, status=?, notes=?, last_contacted=?, updated_at=? WHERE id=?",
    )
    .bind(&name)
    .bind(&email)
    .bind(&phone)
    .bind(&status)
    .bind(&notes)
    .bind(&last_contacted)
    .bind(&now)
    .bind(&id)
    .execute(&state.db)
    .await
    .map_err(|e| e.to_string())?;

    sqlx::query_as::<_, Lead>("SELECT * FROM leads WHERE id = ?")
        .bind(&id)
        .fetch_one(&state.db)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn delete_lead(state: tauri::State<'_, AppState>, id: String) -> Result<(), String> {
    sqlx::query("DELETE FROM leads WHERE id = ?")
        .bind(&id)
        .execute(&state.db)
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}

// ── Metrics command ───────────────────────────────────────────────────────────

#[tauri::command]
async fn get_metrics(state: tauri::State<'_, AppState>) -> Result<MetricsSummary, String> {
    metrics::compute(&state.db)
        .await
        .map_err(|e| e.to_string())
}

// ── LLM commands ─────────────────────────────────────────────────────────────

#[tauri::command]
async fn draft_followup_email(
    app: tauri::AppHandle,
    lead_name: String,
    notes: Option<String>,
    last_contacted: Option<String>,
) -> Result<String, String> {
    let (provider, api_key) = get_llm_config(&app)?;
    let system = "You are a professional assistant helping someone \
        draft concise, warm follow-up emails to their contacts. \
        Write in a friendly but professional tone. Keep it under 150 words. \
        Do not include a subject line — just the email body.";
    let user_msg = format!(
        "Draft a follow-up email for {}.\nNotes: {}\nLast contacted: {}",
        lead_name,
        notes.as_deref().unwrap_or("none"),
        last_contacted.as_deref().unwrap_or("never"),
    );
    llm::call(&provider, &api_key, system, &user_msg).await
}

#[tauri::command]
async fn summarize_notes(
    app: tauri::AppHandle,
    notes: String,
) -> Result<String, String> {
    let (provider, api_key) = get_llm_config(&app)?;
    let system = "Summarize the following CRM notes into 2–3 concise bullet points. \
        Focus on the most actionable information. Use plain language.";
    llm::call(&provider, &api_key, system, &notes).await
}

// ── App entry point ───────────────────────────────────────────────────────────

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&app_data_dir)?;
            let db_path = app_data_dir.join("cozy-crm.db");

            let pool = tauri::async_runtime::block_on(async {
                let opts = SqliteConnectOptions::new()
                    .filename(&db_path)
                    .create_if_missing(true);
                let pool = SqlitePool::connect_with(opts).await?;
                db::init_schema(&pool).await?;
                Ok::<SqlitePool, sqlx::Error>(pool)
            })?;

            app.manage(AppState { db: pool });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            is_configured,
            set_api_key,
            get_llm_provider,
            test_lmstudio_connection,
            get_leads,
            create_lead,
            update_lead,
            delete_lead,
            get_metrics,
            draft_followup_email,
            summarize_notes,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::resolve_llm_config;

    fn resolve(provider: Option<&str>, key: Option<&str>) -> Result<(String, String), String> {
        resolve_llm_config(provider.map(String::from), key.map(String::from))
    }

    #[test]
    fn local_provider_needs_no_key() {
        assert_eq!(resolve(Some("lmstudio"), Some("")).unwrap().0, "lmstudio");
        assert!(resolve(Some("lmstudio"), None).is_ok());
    }

    #[test]
    fn hosted_provider_needs_a_key() {
        assert!(resolve(Some("openai"), None).is_err());
        assert!(resolve(Some("openai"), Some("  ")).is_err());
        assert_eq!(resolve(Some("openai"), Some("k")).unwrap().1, "k");
    }

    #[test]
    fn disabled_provider_is_rejected() {
        assert!(resolve(Some("none"), Some("k")).unwrap_err().contains("disabled"));
    }
}
