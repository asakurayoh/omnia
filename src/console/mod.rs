mod google_configure;
mod google_disable;
mod images_regenerate;
mod setup_token;
mod user_email;

use laravel::schedule::{self, Schedule};

use crate::actions::{activity_log, email_changes};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(email_changes::prune).daily();
    schedule.call(activity_log::prune).daily();
}
