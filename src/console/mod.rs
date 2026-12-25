mod google_configure;
mod google_disable;
mod images_regenerate;
mod isbn_update;
mod setup_token;
mod user_email;

use laravel::schedule::{self, Schedule};

use crate::actions::{activity_log, assistant_reviews, assistants, email_changes, galleries};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(email_changes::prune).daily();
    schedule.call(activity_log::prune).daily();
    schedule.call(assistants::prune).hourly();
    schedule.call(assistant_reviews::prune).hourly();
    schedule.call(galleries::prune).daily();
    schedule.command("isbn:update").weekly().without_overlapping();
}
