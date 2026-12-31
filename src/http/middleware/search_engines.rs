use laravel::http::{Next, middleware};
use laravel::prelude::*;

#[middleware]
pub async fn refuse_indexing(request: Request, next: Next) -> Response {
    next.run(request).await.with_header("x-robots-tag", "noindex, nofollow")
}
