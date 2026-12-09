use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::LimitUploads;
use laravel::prelude::*;

use crate::http::handlers::{auth, dashboard, drive, passwords};

pub fn routes(route: &mut Router) {
    route.view("/", "app");

    route.get("/s/{token}", drive::shared);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", auth::show_register);
        route.post("/register", auth::register);
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
        route.get("/forgot-password", passwords::show_forgot_password);
        route.post("/forgot-password", passwords::send_reset_link);
        route.get("/reset-password/{token}", passwords::show_reset_password);
        route.post("/reset-password", passwords::reset_password);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", auth::logout);

        route.get("/auth/google/redirect", drive::connect);
        route.get("/auth/google/callback", drive::callback);
        route.post("/drive/disconnect", drive::disconnect);

        route
            .post("/files", drive::upload)
            .middleware(LimitUploads::megabytes(100));
        route.post("/files/{id}/share", drive::share);
        route.post("/files/{id}/delete", drive::destroy);
    });

    route.fallback(async || laravel::abort(404));
}
