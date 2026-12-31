use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde_json::Value;

/// What someone did in a space.
#[model]
pub struct JournalEntry {
    pub id: Ulid,
    pub user_id: Option<u64>,
    /// The person's name at that time.
    pub user_name: Option<String>,
    pub action: String,
    /// What the action changed.
    #[default]
    pub details: Value,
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
