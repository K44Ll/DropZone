use laravel::auth::Authenticated;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::view::View;

use crate::http::handlers::drive::human_size;
use crate::models::{DriveFile, User};

#[derive(serde::Serialize)]
struct FileRow {
    id: u64,
    name: String,
    badge: &'static str,
    badge_class: &'static str,
    size: String,
    created_at: Timestamp,
    share_url: Option<String>,
    drive_link: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn show(user: Authenticated<User>) -> laravel::Result<View> {
    let initials = user
        .name
        .split_whitespace()
        .filter_map(|part| part.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase();

    let files = DriveFile::query()
        .filter(DriveFile::user_id.eq(user.id))
        .order_by(DriveFile::created_at.desc())
        .get()
        .await?;

    let app_url = laravel::config().app.url.trim_end_matches('/').to_owned();

    let rows: Vec<FileRow> = files
        .iter()
        .map(|file| {
            let (badge, badge_class) = badge(&file.name);

            FileRow {
                id: file.id,
                name: file.name.clone(),
                badge,
                badge_class,
                size: human_size(file.size),
                created_at: file.created_at,
                share_url: file.share_token.as_ref().map(|token| format!("{app_url}/s/{token}")),
                drive_link: file.web_view_link.clone(),
            }
        })
        .collect();

    let total_size: u64 = files.iter().map(|file| file.size).sum();
    let file_count = rows.len();
    let shared_count = rows.iter().filter(|row| row.share_url.is_some()).count();

    Ok(laravel::view(
        "dashboard",
        data! {
            user_name => &user.name,
            user_initials => initials,
            drive_connected => user.google_token.is_some(),
            google_email => user.google_email.as_deref(),
            files => rows,
            file_count,
            shared_count,
            total_size => human_size(total_size),
        },
    ))
}

fn badge(name: &str) -> (&'static str, &'static str) {
    let extension = name
        .rsplit_once('.')
        .map(|(_, extension)| extension.to_ascii_lowercase());

    match extension.as_deref() {
        Some("pdf") => ("PDF", "file-type-pdf"),
        Some("png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "heic") => ("IMG", "file-type-image"),
        Some("zip" | "rar" | "7z" | "tar" | "gz") => ("ZIP", "file-type-zip"),
        Some("mp4" | "mov" | "webm" | "mkv") => ("VID", "file-type-video"),
        Some("doc" | "docx" | "txt" | "md" | "csv" | "xls" | "xlsx" | "ppt" | "pptx") => ("DOC", "file-type-doc"),
        _ => ("FILE", "file-type-file"),
    }
}
