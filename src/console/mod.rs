mod erase_spaces;
mod inspire;
mod mail_test;
mod setup_token;
mod sign_in_code;
mod superadmin;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.command("spaces:erase").daily_at("08:00").without_overlapping();
}
