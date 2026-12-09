use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn missing_pages_render_the_inertia_error_page(app: Application) {
    app.get("/pagina-que-nao-existe")
        .await
        .assert_status(404)
        .assert_see("Error");
}
