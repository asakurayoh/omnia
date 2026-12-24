//! What reaches the browser: compressed, and kept when its name changes with its content.

use std::fs;
use std::path::{Path, PathBuf};

use app::models::User;
use laravel::Application;
use laravel::testing::prelude::*;

/// A built file, deleted at the end of the test.
struct BuiltFile(PathBuf);

impl BuiltFile {
    fn new(name: &str) -> Self {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/app/public/build/assets")
            .join(name);
        fs::create_dir_all(path.parent().expect("a folder")).expect("the folder of the built files");
        fs::write(&path, "export const omnia = 'omnia';\n".repeat(100)).expect("a built file");

        Self(path)
    }
}

impl Drop for BuiltFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

#[laravel::test]
async fn built_files_are_compressed_and_kept_by_the_browser(app: Application) {
    let _file = BuiltFile::new("delivery-test.js");

    app.get("/build/assets/delivery-test.js")
        .header("Accept-Encoding", "gzip")
        .await
        .assert_ok()
        .assert_header("Content-Encoding", "gzip")
        .assert_header("Cache-Control", "public, max-age=31536000, immutable");
}

#[laravel::test]
async fn a_missing_built_file_is_not_kept(app: Application) {
    app.get("/build/assets/gone.js")
        .await
        .assert_not_found()
        .assert_header_missing("Cache-Control");
}

#[laravel::test]
async fn pages_are_compressed_and_never_kept_as_built_files_are(app: Application) -> laravel::Result<()> {
    // Without a user, every page leads to setup.
    User::factory().create().await?;

    let response = app.get("/help").header("Accept-Encoding", "gzip").await;

    response.assert_ok().assert_header("Content-Encoding", "gzip");
    let kept = response
        .header("Cache-Control")
        .is_some_and(|value| value.contains("immutable"));
    assert!(!kept);

    Ok(())
}
