use app::actions::{activity_log, entities, item_types, items};
use app::models::{Entity, Item, ItemType};
use app::testing::activities;
use laravel::testing::prelude::*;
use spatie_activitylog::{Activity, ActivityLog, ModelRef};

#[laravel::test]
async fn pruning_deletes_the_activities_older_than_a_year(app: Application) -> laravel::Result<()> {
    let logger = ActivityLog::default();
    logger.activity().log("old").await?;
    app.travel(200.days());
    logger.activity().log("recent").await?;

    app.travel(166.days());
    activity_log::prune().await?;

    let left: Vec<String> = Activity::query()
        .get()
        .await?
        .into_iter()
        .map(|activity| activity.description)
        .collect();
    assert_eq!(left, ["recent"]);

    Ok(())
}

/// What the log still has, oldest first.
async fn kept() -> laravel::Result<Vec<String>> {
    Ok(activities()
        .await?
        .into_iter()
        .map(|activity| activity.description)
        .collect())
}

#[laravel::test]
async fn pruning_keeps_the_history_of_the_items_and_entities_that_exist(app: Application) -> laravel::Result<()> {
    let item = Item::factory().create().await?;
    let entity = Entity::factory().create().await?;
    activity_log::clear().await?;
    let logger = ActivityLog::default();
    logger.activity().performed_on(ModelRef::of(&item)).log("item").await?;
    logger
        .activity()
        .performed_on(ModelRef::of(&entity))
        .log("entity")
        .await?;
    // The same key, but another subject.
    logger
        .activity()
        .performed_on(ModelRef::new("item_type", item.id))
        .log("type")
        .await?;

    app.travel(800.days());
    activity_log::prune().await?;

    assert_eq!(kept().await?, ["item", "entity"]);

    Ok(())
}

#[laravel::test]
async fn pruning_deletes_the_old_history_of_the_items_and_entities_that_are_gone(
    app: Application,
) -> laravel::Result<()> {
    let item = Item::factory().create().await?;
    let of_deleted_type = Item::factory().create().await?;
    let entity = Entity::factory().create().await?;
    activity_log::clear().await?;
    let logger = ActivityLog::default();
    for subject in [
        ModelRef::of(&item),
        ModelRef::of(&of_deleted_type),
        ModelRef::of(&entity),
    ] {
        logger.activity().performed_on(subject).log("old").await?;
    }

    app.travel(200.days());
    items::delete(item).await?;
    entities::delete(entity).await?;
    item_types::delete(ItemType::find_or_fail(of_deleted_type.item_type_id).await?).await?;
    app.travel(166.days());
    activity_log::prune().await?;
    assert_eq!(
        kept().await?,
        ["deleted", "deleted", "deleted"],
        "the deletions are recent"
    );

    app.travel(200.days());
    activity_log::prune().await?;
    assert_eq!(kept().await?, [""; 0]);

    Ok(())
}
