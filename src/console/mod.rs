mod google_configure;
mod google_disable;
mod setup_token;

use laravel::schedule::{self, Schedule};

use crate::actions::email_changes;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(email_changes::prune).daily();
}
