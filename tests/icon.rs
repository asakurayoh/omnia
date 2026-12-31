use app::support::locale::Locale;
use app::testing::install;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_icon_of_the_tab_is_served(app: Application) -> laravel::Result<()> {
    install(Locale::En).await?;

    // `/{tenant}` takes any path of one segment before the public files.
    app.get("/login")
        .await
        .assert_see_html(r#"<link rel="icon" href="/images/logo.svg" type="image/svg+xml">"#);

    app.get("/images/logo.svg").await.assert_ok();
    assert!(
        tenancy::is_reserved("images"),
        "a space could take the address of the images"
    );

    Ok(())
}
