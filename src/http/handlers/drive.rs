use laravel::auth::Authenticated;
use laravel::auth::social::{self, Provider, Token};
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::view::View;

use crate::http::handlers::dashboard;
use crate::models::{DriveFile, User};
use crate::services::google_drive;

pub async fn connect() -> laravel::Result<Redirect> {
    social::provider(Provider::GOOGLE)
        .scopes(["https://www.googleapis.com/auth/drive.file"])
        .with([("access_type", "offline"), ("prompt", "consent")])
        .redirect()
}

pub async fn callback(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    let profile = social::user(Provider::GOOGLE).await?;
    let email = profile.email.as_ref().map(|email| email.address.clone());

    update!(user {
        google_token: profile.token,
        google_email: email,
    })
    .await?;

    Ok(redirect!(dashboard::show).with("status", "Google Drive conectado com sucesso!"))
}

pub async fn disconnect(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(user {
        google_token: None::<Token>,
        google_email: None::<String>,
    })
    .await?;

    Ok(Redirect::back().with("status", "Google Drive desconectado."))
}

#[laravel::input]
#[validate(authenticated)]
pub struct UploadFile {
    #[validate(required, max_kilobytes(102400))]
    file: UploadedFile,
}

pub async fn upload(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UploadFile>,
) -> laravel::Result<Redirect> {
    if user.google_token.is_none() {
        return Ok(Redirect::back().with("status", "Conecte seu Google Drive antes de enviar arquivos."));
    }

    let uploaded = google_drive::upload(&mut user, &form.file).await?;

    create!(DriveFile {
        user_id: user.id,
        drive_file_id: &uploaded.id,
        name: &uploaded.name,
        mime_type: form.file.content_type().map(str::to_owned),
        size: form.file.size(),
        web_view_link: uploaded.link,
    })
    .await?;

    Ok(Redirect::back().with("status", format!("“{}” foi enviado para o seu Drive.", uploaded.name)))
}

pub async fn share(Authenticated(mut user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut file = DriveFile::find_or_fail(id).await?;
    laravel::abort_unless(file.user_id == user.id, 404)?;

    google_drive::share(&mut user, &file.drive_file_id).await?;

    let token = laravel::str::random(40);

    update!(file {
        share_token: token.as_str(),
        shared_at: laravel::now(),
    })
    .await?;

    Ok(Redirect::back().with("status", "Link de compartilhamento criado."))
}

pub async fn destroy(
    Authenticated(mut user): Authenticated<User>,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    let file = DriveFile::find_or_fail(id).await?;
    laravel::abort_unless(file.user_id == user.id, 404)?;

    if user.google_token.is_some() {
        google_drive::delete(&mut user, &file.drive_file_id).await?;
    }

    file.delete().await?;

    Ok(Redirect::back().with("status", "Arquivo removido."))
}

pub async fn shared(Params(token): Params<String>) -> laravel::Result<View> {
    let file = DriveFile::first_where(DriveFile::share_token.eq(&token)).await?;
    let file = file.or_abort(404)?;

    Ok(laravel::view(
        "share",
        data! {
            name => &file.name,
            size => human_size(file.size),
            link => &file.web_view_link,
            shared_at => file.shared_at,
        },
    ))
}

pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];

    if bytes == 0 {
        return "0 B".to_owned();
    }

    let exponent = (bytes.ilog(1024) as usize).min(UNITS.len() - 1);
    let value = bytes as f64 / 1024f64.powi(exponent as i32);

    if exponent == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[exponent])
    }
}
