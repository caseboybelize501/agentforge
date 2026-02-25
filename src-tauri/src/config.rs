use serde::{Deserialize, Serialize};
use tauri::Manager;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppSettings {
    pub qwen_model: String,
    pub temperature: f32,
    pub top_p: f32,
    pub github_token: Option<String>,
    pub output_directory: Option<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            qwen_model: "qwen2.5-coder:32b".to_string(),
            temperature: 0.7,
            top_p: 0.9,
            github_token: None,
            output_directory: None,
        }
    }
}

pub fn load_settings(app: &tauri::AppHandle) -> Result<AppSettings, Box<dyn std::error::Error>> {
    let settings = app.state::<AppSettings>();
    Ok(settings.clone())
}

pub fn save_settings(app: &tauri::AppHandle, settings: &AppSettings) -> Result<(), Box<dyn std::error::Error>> {
    let settings_str = serde_json::to_string(settings)?;
    app.manage(settings.clone());
    Ok(())
}
