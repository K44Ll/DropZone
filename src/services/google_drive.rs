use laravel::auth::social::Token;
use laravel::http::UploadedFile;
use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

const DRIVE_API: &str = "https://www.googleapis.com/drive/v3/files";
const DRIVE_UPLOAD: &str = "https://www.googleapis.com/upload/drive/v3/files";
const GOOGLE_TOKEN: &str = "https://oauth2.googleapis.com/token";

pub struct Uploaded {
    pub id: String,
    pub name: String,
    pub link: Option<String>,
}

#[derive(serde::Deserialize)]
struct FilePayload {
    id: String,
    #[serde(default, rename = "webViewLink")]
    web_view_link: Option<String>,
}

#[derive(serde::Deserialize)]
struct RefreshedToken {
    access_token: String,
    #[serde(default)]
    expires_in: Option<i64>,
    #[serde(default)]
    refresh_token: Option<String>,
}

/// Returns a Drive access token, renewing it first when it has expired.
pub async fn access_token(user: &mut User) -> laravel::Result<String> {
    let Some(token) = user.google_token.as_deref().cloned() else {
        return Err(laravel::Error::msg("Conecte seu Google Drive primeiro."));
    };

    if !token.expires_at.is_some_and(|expires_at| expires_at.is_past()) {
        return Ok(token.access.clone());
    }

    let Some(refresh) = token.refresh.clone() else {
        return Ok(token.access.clone());
    };

    let config = laravel::config();
    let credentials = config.social.client("google").ok_or_else(|| {
        laravel::Error::msg("O Google OAuth não está configurado: defina GOOGLE_CLIENT_ID e GOOGLE_CLIENT_SECRET.")
    })?;

    let response = client::post(GOOGLE_TOKEN)
        .form([
            ("client_id", credentials.client_id.as_str()),
            ("client_secret", credentials.client_secret.as_str()),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh.as_str()),
        ])
        .await?;

    if response.failed() {
        return Err(laravel::Error::msg(
            "O Google recusou renovar o acesso. Reconecte seu Drive.",
        ));
    }

    let refreshed: RefreshedToken = response.json()?;
    let access = refreshed.access_token.clone();

    let renewed = Token {
        access: refreshed.access_token,
        refresh: Some(refreshed.refresh_token.unwrap_or(refresh)),
        expires_at: refreshed
            .expires_in
            .map(|seconds| laravel::now().plus(seconds.seconds()).timestamp()),
        scopes: token.scopes.clone(),
    };

    update!(user { google_token: renewed }).await?;

    Ok(access)
}

/// Sends a file to the user's Drive and returns its Drive ID, name, and view link.
pub async fn upload(user: &mut User, file: &UploadedFile) -> laravel::Result<Uploaded> {
    let token = access_token(user).await?;
    let mime = file.content_type().unwrap_or("application/octet-stream");

    let response = client::post(format!("{DRIVE_UPLOAD}?uploadType=media&fields=id,name,webViewLink"))
        .token(&token)
        .body_file(file.path(), mime)
        .await?;

    if response.failed() {
        return Err(laravel::Error::msg("O Google Drive recusou o envio do arquivo."));
    }

    let created: FilePayload = response.json()?;

    let renamed = client::patch(format!("{DRIVE_API}/{}?fields=id,name,webViewLink", created.id))
        .token(&token)
        .json(serde_json::json!({ "name": file.client_name() }))
        .await?;

    let link = if renamed.failed() {
        created.web_view_link
    } else {
        renamed.json::<FilePayload>()?.web_view_link
    };

    Ok(Uploaded {
        id: created.id,
        name: file.client_name().to_owned(),
        link,
    })
}

/// Makes a Drive file readable by anyone with the link and returns that link.
pub async fn share(user: &mut User, drive_file_id: &str) -> laravel::Result<Option<String>> {
    let token = access_token(user).await?;

    let permission = client::post(format!("{DRIVE_API}/{drive_file_id}/permissions"))
        .token(&token)
        .json(serde_json::json!({ "role": "reader", "type": "anyone" }))
        .await?;

    if permission.failed() {
        return Err(laravel::Error::msg(
            "O Google Drive recusou o compartilhamento do arquivo.",
        ));
    }

    let response = client::get(format!("{DRIVE_API}/{drive_file_id}?fields=webViewLink"))
        .token(&token)
        .await?;

    if response.failed() {
        return Ok(None);
    }

    let payload: serde_json::Value = response.json()?;

    Ok(payload["webViewLink"].as_str().map(str::to_owned))
}

/// Deletes a file from the user's Drive. A file that is already gone counts as deleted.
pub async fn delete(user: &mut User, drive_file_id: &str) -> laravel::Result<()> {
    let token = access_token(user).await?;

    let response = client::delete(format!("{DRIVE_API}/{drive_file_id}"))
        .token(&token)
        .await?;

    if response.failed() && response.status().as_u16() != 404 {
        return Err(laravel::Error::msg("O Google Drive recusou a exclusão do arquivo."));
    }

    Ok(())
}
