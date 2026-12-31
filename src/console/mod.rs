mod erase_spaces;
mod inspire;
mod mail_test;
mod setup_token;
mod sign_in_code;
mod superadmin;

use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    // After a crash, a lock of 24 hours could also block the next day...
    schedule
        .command("spaces:erase")
        .daily_at("08:00")
        .without_overlapping_for(12.hours());
}
