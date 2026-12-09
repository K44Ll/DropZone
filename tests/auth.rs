use app::http::handlers::auth;
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_from_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn logged_in_users_are_sent_home_from_guest_pages(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login").await.assert_ok().assert_see("Entre na sua conta");
}

#[laravel::test]
async fn users_can_register(app: Application) {
    let response = app
        .post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated();

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_ok()
        .assert_see("Taylor");
}

#[laravel::test]
async fn registration_rejects_a_duplicate_email(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_log_out(app: Application) -> laravel::Result<()> {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    let response = app
        .post("/login")
        .form([("email", "taylor@example.com"), ("password", "password")])
        .await;

    response.assert_redirect_to("/dashboard").assert_authenticated_as(&user);

    app.post("/logout")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_redirects_back_with_an_email_error(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/login")
        .from("/login")
        .form([("email", "taylor@example.com"), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
        password: "password",
    })
    .await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to(route!(auth::show_login)?);

    Ok(())
}
