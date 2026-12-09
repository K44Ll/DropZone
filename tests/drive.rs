use app::models::{DriveFile, User};
use laravel::auth::social::{self, Provider, Token};
use laravel::http::client;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use serde_json::json;

async fn user_with_drive() -> laravel::Result<User> {
    let mut user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    update!(user {
        google_token: Token {
            access: "fake-token".to_owned(),
            refresh: None,
            expires_at: None,
            scopes: Vec::new(),
        },
        google_email: "taylor@gmail.com",
    })
    .await?;

    Ok(user)
}

#[laravel::test]
async fn the_dashboard_offers_to_connect_google_drive(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_see("Conectar Google Drive");

    Ok(())
}

#[laravel::test]
async fn linking_google_drive_stores_the_token(app: Application) -> laravel::Result<()> {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email("taylor@gmail.com"),
    );

    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.get("/auth/google/callback")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    let user = User::find_or_fail(user.id).await?;

    assert!(user.google_token.is_some());
    assert_eq!(user.google_email.as_deref(), Some("taylor@gmail.com"));

    Ok(())
}

#[laravel::test]
async fn users_can_upload_files_to_their_drive(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with(
            "www.googleapis.com/upload/drive/v3/files*",
            json!({ "id": "drive-123" }),
        )
        .with(
            "www.googleapis.com/drive/v3/files/drive-123*",
            json!({ "id": "drive-123", "webViewLink": "https://drive.google.com/file/d/drive-123/view" }),
        );

    let user = user_with_drive().await?;

    app.post("/files")
        .acting_as(&user)
        .attach("file", Attachment::from_data(b"hello world".to_vec(), "nota.txt"))
        .await
        .assert_redirect();

    let file = DriveFile::first_where(DriveFile::drive_file_id.eq("drive-123"))
        .await?
        .expect("the uploaded file is recorded");

    assert_eq!(file.user_id, user.id);
    assert_eq!(file.name, "nota.txt");
    assert_eq!(file.size, 11);

    Ok(())
}

#[laravel::test]
async fn uploading_without_a_drive_connection_does_nothing(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/files")
        .acting_as(&user)
        .attach("file", Attachment::from_data(b"hello".to_vec(), "nota.txt"))
        .await
        .assert_redirect();

    assert!(DriveFile::all().await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn users_can_share_a_file_and_anyone_can_open_the_link(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with(
        "www.googleapis.com/drive/v3/files/drive-123*",
        json!({ "webViewLink": "https://drive.google.com/file/d/drive-123/view" }),
    );

    let user = user_with_drive().await?;

    let file = create!(DriveFile {
        user_id: user.id,
        drive_file_id: "drive-123",
        name: "nota.txt",
        mime_type: "text/plain",
        size: 11,
        web_view_link: "https://drive.google.com/file/d/drive-123/view",
    })
    .await?;

    app.post(format!("/files/{}/share", file.id).as_str())
        .acting_as(&user)
        .await
        .assert_redirect();

    let file = DriveFile::find_or_fail(file.id).await?;
    let token = file.share_token.expect("the file is shared");

    app.get(format!("/s/{token}").as_str())
        .await
        .assert_ok()
        .assert_see("nota.txt");

    Ok(())
}

#[laravel::test]
async fn shared_links_of_unknown_files_are_not_found(app: Application) {
    app.get("/s/does-not-exist").await.assert_status(404);
}

#[laravel::test]
async fn users_cannot_touch_files_of_someone_else(app: Application) -> laravel::Result<()> {
    let owner = user_with_drive().await?;
    let other = create!(User {
        name: "Other",
        email: "other@example.com",
        password: "password",
    })
    .await?;

    let file = create!(DriveFile {
        user_id: owner.id,
        drive_file_id: "drive-123",
        name: "nota.txt",
        mime_type: "text/plain",
        size: 11,
    })
    .await?;

    app.post(format!("/files/{}/delete", file.id).as_str())
        .acting_as(&other)
        .await
        .assert_status(404);

    Ok(())
}
