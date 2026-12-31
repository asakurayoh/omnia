use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// What someone did in a space.
#[model]
pub struct JournalEntry {
    pub id: Ulid,
    pub user_id: Option<u64>,
    pub action: String,
    /// Whether an administrator of the installation did it while visiting the space.
    #[default]
    pub during_visit: bool,
    pub created_at: Timestamp,
}

#[factory(JournalEntry)]
pub struct JournalEntryFactory;

impl JournalEntryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<JournalEntry> {
        create!(JournalEntry { action: fake.word() })
    }
}
