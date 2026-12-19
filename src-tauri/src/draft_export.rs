use std::fs::{self, OpenOptions};
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::Manager;

const MAX_BYTES: usize = 1024 * 1024;

#[tauri::command]
pub fn save_exam_draft(
    app: tauri::AppHandle,
    payload: String,
) -> Result<String, String> {
    if payload.is_empty() || payload.len() > MAX_BYTES {
        return Err("Invalid examination package size.".into());
    }

    let data: serde_json::Value =
        serde_json::from_str(&payload)
            .map_err(|_| "Invalid examination JSON.".to_string())?;

    if data.get("format").and_then(|v| v.as_str())
        != Some("redshift.exam.draft")
        || data.get("version").and_then(|v| v.as_u64())
            != Some(1)
    {
        return Err("Unsupported examination draft.".into());
    }

    let exam_id = data.get("examId")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "Missing examination ID.".to_string())?;

    if exam_id.is_empty()
        || exam_id.len() > 80
        || !exam_id.bytes().all(|b|
            b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
        )
    {
        return Err("Invalid examination ID.".into());
    }

    let directory = app.path().download_dir()
        .map_err(|e| e.to_string())?
        .join("Red Shift Examinations");

    fs::create_dir_all(&directory)
        .map_err(|e| e.to_string())?;

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_millis();

    let filename = format!(
        "RedShift-{}-{}-{}.rsexam",
        exam_id,
        timestamp,
        std::process::id()
    );

    let path = directory.join(filename);

    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|e| e.to_string())?;

    let result = file.write_all(payload.as_bytes())
        .and_then(|_| file.sync_all());

    drop(file);

    if let Err(error) = result {
        let _ = fs::remove_file(&path);
        return Err(error.to_string());
    }

    Ok(path.to_string_lossy().into_owned())
}