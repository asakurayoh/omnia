use app::actions::email_changes;
use app::models::{EmailChange, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

async fn email_change(user: &User, new_email: &str, sequence: i32) -> laravel::Result<EmailChange> {
    create!(EmailChange {
        user_id: user.id,
        sequence,
        old_email: &user.email,
        new_email,
    })
    .await
}

#[laravel::test]
async fn pruning_deletes_the_requests_whose_links_all_expired(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    email_change(&user, "expired@example.com", 0).await?;
    app.travel(2.days());
    email_change(&user, "recent@example.com", 1).await?;

    app.travel(6.days());
    email_changes::prune().await?;

    app.assert_database_count("email_changes", 1).await;
    app.assert_database_has("email_changes", json!({ "new_email": "recent@example.com" }))
        .await;

    Ok(())
}
