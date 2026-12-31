use app::models::Space;
use app::support::locale::Locale;
use app::testing::install;
use laravel::http::Method;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn every_response_refuses_indexing(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;
    create!(Space::factory() { address: "famille" }).await?;

    for (path, status) in [
        ("/login", 200),
        ("/famille", 302),
        ("/inconnu/page", 404),
        ("/images/logo.svg", 200),
        ("/robots.txt", 200),
        ("/api/inconnu", 404),
    ] {
        app.get(path)
            .await
            .assert_status(status)
            .assert_header("x-robots-tag", "noindex, nofollow");
    }

    Ok(())
}

#[laravel::test]
async fn a_response_of_another_global_middleware_refuses_indexing(app: Application) {
    app.request(Method::OPTIONS, "/api/version")
        .header("origin", "https://example.com")
        .header("access-control-request-method", "GET")
        .await
        .assert_ok()
        .assert_header("x-robots-tag", "noindex, nofollow");
}

#[laravel::test]
async fn robots_may_visit_to_read_the_header(app: Application) {
    let response = app.get("/robots.txt").await;

    response
        .assert_ok()
        .assert_header_contains("content-type", "text/plain")
        .assert_header_missing("set-cookie");
    assert_eq!(response.text(), "User-agent: *\nDisallow:\n");
}
