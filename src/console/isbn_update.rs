use laravel::console::{Console, command};

use crate::actions::activity_log;
use crate::actions::isbn_table::{self, Updated};
use crate::models::Author;

/// Update the table that places the hyphens of ISBNs, as the schedule does every week.
#[command("isbn:update")]
pub async fn isbn_update(console: &mut Console) -> laravel::Result<u8> {
    match activity_log::as_author(Author::Console, isbn_table::update()).await? {
        Ok(Updated::Replaced) => console.success("The ISBN table is updated, with the titles that show an ISBN."),
        Ok(Updated::Unchanged) => console.info("The ISBN table was already up to date."),
        Err(refused) => {
            console.error(format!("The ISBN table wasn't updated: {refused}."));

            return Ok(1);
        }
    }

    Ok(0)
}
