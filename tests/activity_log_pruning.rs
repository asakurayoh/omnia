use app::actions::activity_log;
use laravel::testing::prelude::*;
use spatie_activitylog::{Activity, ActivityLog};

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
