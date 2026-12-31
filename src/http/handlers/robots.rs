use laravel::http::File;

pub async fn show() -> File {
    File::new("public/robots.txt")
}
