//! The migration that deletes the entries of what the activity log no longer records.

use app::actions::activity_log::{self, Entry};
use app::models::{Author, LogName, User};
use laravel::db::{self, col};
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use spatie_activitylog::{Activity, ModelRef, with_causer};

const MIGRATION: &str = "2026_12_23_000001_delete_activities_no_longer_recorded";

/// Record an entry by an author that is no longer one.
async fn by_former(author: &str, log: LogName, event: &str) -> laravel::Result<()> {
    with_causer(Some(ModelRef::new(author, author)), Entry::new(log, event).record()).await
}

async fn by_console(log: LogName, event: &str) -> laravel::Result<()> {
    activity_log::as_author(Author::Console, Entry::new(log, event).record()).await
}

fn signed_in(user: &User, properties: Value) -> Entry<'_> {
    Entry::new(LogName::Security, "signed_in").by(user).with(properties)
}

#[laravel::test]
async fn only_the_entries_no_longer_recorded_are_deleted(app: Application) -> laravel::Result<()> {
    let ada = User::factory().create().await?;

    // What stays: the real entries, and those that nothing tells apart from them.
    signed_in(&ada, json!({ "method": "code" })).record().await?;
    signed_in(&ada, json!({ "method": "google" })).record().await?;
    signed_in(&ada, json!({})).record().await?;
    Entry::new(LogName::Security, "signed_out").by(&ada).record().await?;
    Entry::new(LogName::Security, "email_change_requested")
        .by(&ada)
        .record()
        .await?;
    Entry::new(LogName::Settings, "updated").by(&ada).record().await?;
    Entry::new(LogName::Items, "updated")
        .by(&ada)
        .with(json!({ "method": "dev_toolbar" }))
        .record()
        .await?;
    by_console(LogName::Security, "email_replaced").await?;
    by_console(LogName::Settings, "updated").await?;
    by_console(LogName::Users, "created").await?;
    by_console(LogName::Items, "created").await?;
    Entry::new(LogName::Security, "signed_out").record().await?;
    // The shared properties, as models and as types record them.
    for event in [
        "created",
        "updated",
        "deleted",
        "unshared",
        "shared_property_added",
        "shared_property_removed",
    ] {
        Entry::new(LogName::ItemTypes, event).by(&ada).record().await?;
    }
    Entry::new(LogName::Entities, "updated")
        .by(&ada)
        .with(json!({ "title": "Gollancz", "entities": { "uk": { "title": "United Kingdom" } } }))
        .record()
        .await?;
    let kept: Vec<i64> = Activity::query().order_by(Activity::id).pluck(Activity::id).await?;
    assert_eq!(kept.len(), 20, "with the creation of the user");

    // What goes: everything by the former authors...
    by_former("dev_toolbar", LogName::Settings, "updated").await?;
    by_former("dev_toolbar", LogName::Items, "created").await?;
    by_former("setup", LogName::Users, "created").await?;
    by_former("visitor", LogName::Security, "sign_in_refused").await?;
    // ...and what is no longer recorded, whoever did it.
    for event in [
        "setup_completed",
        "setup_token_generated",
        "activity_log_cleared",
        "sign_in_refused",
    ] {
        Entry::new(LogName::Security, event).by(&ada).record().await?;
        by_console(LogName::Security, event).await?;
        Entry::new(LogName::Security, event).record().await?;
    }
    signed_in(&ada, json!({ "method": "dev_toolbar" })).record().await?;
    assert_eq!(Activity::query().count().await?, 20 + 4 + 12 + 1);

    db::table("migrations")
        .filter(col("migration").eq(MIGRATION))
        .delete()
        .await?;
    app.command("migrate --force").await.assert_successful();

    let left: Vec<i64> = Activity::query().order_by(Activity::id).pluck(Activity::id).await?;
    assert_eq!(left, kept);

    Ok(())
}
