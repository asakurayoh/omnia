use laravel::db::{self, AssertSqlSafe, Builder, Json};
use laravel::model::{BelongsTo, model};
use laravel::str::Ulid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{List, Merge, PropertyFilters, SentFilters, StoredFilters, TypeProperty, User};

/// Filters that a user named on the list of an item type or of an entity type, to choose them again. Nobody else sees
/// them.
#[model]
pub struct SavedView {
    pub id: Ulid,
    pub user_id: u64,
    pub item_type_id: Option<Ulid>,
    pub entity_type_id: Option<Ulid>,
    /// Unique among the user's views of the list, whatever the case.
    pub name: String,
    pub filters: Json<StoredFilters>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

impl SavedView {
    /// The user's own views: someone else's are as good as none.
    pub fn owned_by(user: &User) -> Builder<Self> {
        Self::query().filter(Self::user_id.eq(user.id))
    }

    /// Make the filters of every user's views that look for the entity that `merge` deletes look for the one it keeps.
    /// Their `updated_at` stays: it isn't an edit of them.
    pub async fn merge_links(merge: Merge) -> laravel::Result<()> {
        let Merge { kept, deleted } = merge;
        db::default_connection()?
            .query(AssertSqlSafe(format!(
                r#"UPDATE saved_views
                   SET filters = (
                       SELECT jsonb_object_agg(key, CASE WHEN value = '"{deleted}"' THEN '"{kept}"' ELSE value END)
                       FROM jsonb_each(filters)
                   )
                   WHERE jsonb_path_exists(filters, '$.* ? (@ == "{deleted}")')"#
            )))
            .update()
            .await?;

        Ok(())
    }
}

/// The views that a user can choose on a list, and the one chosen.
#[derive(Debug, Default, Serialize)]
pub struct ListViews {
    chosen: Option<Ulid>,
    /// In alphabetical order.
    choices: Vec<ViewChoice>,
}

#[derive(Debug, Serialize)]
struct ViewChoice {
    id: Ulid,
    name: String,
    filters: PropertyFilters,
}

impl ListViews {
    /// The user's views of the list, whose type has these `properties`, with the filters that still make sense. The
    /// address `sent` names the one chosen, unless its filters, those `applied`, are no longer the view's: a list never
    /// shows the name of a view with something else in it.
    pub async fn of(
        user: &User,
        list: List,
        properties: &[impl TypeProperty],
        sent: &SentFilters,
        applied: &PropertyFilters,
    ) -> laravel::Result<Self> {
        let (item_type, entity_type) = list.keys();
        let views = SavedView::owned_by(user)
            .filter(SavedView::item_type_id.eq(item_type))
            .filter(SavedView::entity_type_id.eq(entity_type))
            .order_by(db::raw!("name COLLATE ignore_case_accents"))
            .order_by(SavedView::id)
            .get()
            .await?;
        let stored: Vec<&StoredFilters> = views.iter().map(|view| &*view.filters).collect();
        let filters = PropertyFilters::read_stored(&stored, properties).await?;
        let choices: Vec<ViewChoice> = views
            .iter()
            .zip(filters)
            .map(|(view, filters)| ViewChoice {
                id: view.id,
                name: view.name.clone(),
                filters,
            })
            .collect();
        let chosen = choices
            .iter()
            .find(|view| sent.view() == Some(view.id) && view.filters.stored() == applied.stored())
            .map(|view| view.id);

        Ok(Self { chosen, choices })
    }

    /// The query string that keeps the view chosen, for the links to the other pages of the list.
    pub fn query(&self) -> [(&'static str, Option<Ulid>); 1] {
        [("view", self.chosen)]
    }
}
