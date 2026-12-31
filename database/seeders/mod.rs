use laravel::db::{self, seeder};
use laravel::model::{create, update};
use laravel::str::Ulid;
use laravel::time::ToSpan;
use serde_json::json;

use crate::actions::item_types::{self, Choices, fields, shared_fields};
use crate::actions::{journal, memberships};
use crate::models::{
    FieldKind, Gender, Installation, Invitation, ManagerChange, ManagerRequest, Role, Settings, Space, TextFormat, User,
};
use crate::support::locale::Locale;

/// The demo data: an installation ready to use, with two spaces. The developer toolbar uses it too.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let mut installation = Installation::current().await?;
    if !installation.is_installed() {
        update!(installation {
            language: Locale::Fr,
            installed_at: laravel::now(),
            setup_token: None::<String>
        })
        .await?;
    }

    let ann = create!(User {
        name: "Ann Roy",
        email: "ann@example.com",
        superadmin: true
    })
    .await?;
    let sam = create!(User {
        name: "Sam Côté",
        email: "sam@example.com"
    })
    .await?;
    let kim = create!(User {
        name: "Kim Tran",
        email: "kim@example.com"
    })
    .await?;
    let lou = create!(User {
        name: "Lou Gagnon",
        email: "lou@example.com"
    })
    .await?;

    let family = create!(Space {
        address: "famille",
        name: "Famille",
        language: Locale::Fr,
        language_confirmed: true
    })
    .await?;
    let club = create!(Space {
        address: "club",
        name: "Club",
        language: Locale::En
    })
    .await?;

    memberships::add(&sam, &family, Role::Manager).await?;
    memberships::add(&kim, &family, Role::Manager).await?;
    memberships::add(&sam, &club, Role::Reader).await?;
    memberships::add(&lou, &family, Role::Member).await?;
    memberships::add(&kim, &club, Role::Manager).await?;

    // Without a link, since no email is sent: "Send again" creates one...
    let now = laravel::now().timestamp();
    for (email, expires_at) in [("alex@example.com", now + (7 * 24).hours()), ("max@example.com", now)] {
        create!(Invitation {
            space_id: family.id,
            email: email,
            role: Role::Reader,
            invited_by: sam.id,
            expires_at: expires_at
        })
        .await?;
    }

    create!(ManagerRequest {
        space_id: family.id,
        user_id: kim.id,
        asker_id: sam.id,
        change: ManagerChange::Member,
        expires_at: now + (7 * 24).hours()
    })
    .await?;

    // The commands seed in a transaction, which the connection of the space can't see before its commit...
    db::after_commit(async move || {
        write_journal(&family, &ann, &sam, &lou, &kim).await;
        create_item_types(&family, &sam, &club, &kim).await
    })
    .await
}

async fn write_journal(family: &Space, ann: &User, sam: &User, lou: &User, kim: &User) {
    for (user, action, details) in [
        (
            ann,
            "space.created",
            json!({ "name": "Famille", "address": "famille", "language": "fr" }),
        ),
        (
            sam,
            "member.joined",
            json!({ "email": "sam@example.com", "role": "manager" }),
        ),
        (
            lou,
            "member.joined",
            json!({ "email": "lou@example.com", "role": "reader" }),
        ),
        (
            sam,
            "member.role_changed",
            json!({ "name": "Lou Gagnon", "email": "lou@example.com", "role": { "from": "reader", "to": "member" } }),
        ),
        (
            kim,
            "member.joined",
            json!({ "email": "kim@example.com", "role": "manager" }),
        ),
        (
            sam,
            "manager_request.sent",
            json!({ "name": "Kim Tran", "email": "kim@example.com", "change": "member" }),
        ),
    ] {
        journal::record(family, user, action, details).await;
    }
    for (action, details, during_visit) in [
        ("visit.started", json!({}), false),
        (
            "space.changed",
            json!({ "name": { "from": "La famille", "to": "Famille" } }),
            true,
        ),
        ("visit.ended", json!({ "end": "departure" }), false),
    ] {
        let now = laravel::now().timestamp();
        journal::write(family, ann, action, details, during_visit, now).await;
    }
}

async fn create_item_types(family: &Space, sam: &User, club: &Space, kim: &User) -> laravel::Result<()> {
    let masculine = Some(Gender::Masculine);
    let feminine = Some(Gender::Feminine);

    for (space, manager, plural_name, singular_name, address, gender, icon) in [
        (family, sam, "Livres", "Livre", "livres", masculine, "book"),
        (family, sam, "Disques", "Disque", "disques", masculine, "disc-3"),
        (family, sam, "Figurines", "Figurine", "figurines", feminine, "bot"),
        (club, kim, "Board games", "Board game", "board-games", None, "dices"),
        (club, kim, "Books", "Book", "books", None, "book"),
    ] {
        let choices = Choices {
            plural_name: plural_name.to_owned(),
            singular_name: singular_name.to_owned(),
            address: address.to_owned(),
            gender,
            icon: icon.to_owned(),
        };
        let item_type = item_types::create(manager, space, choices)
            .await?
            .map_err(|refused| laravel::Error::msg(format!("`{address}` can't be created: {refused:?}")))?;
        match address {
            "livres" => {
                add_fields(space, manager, item_type.id).await?;
                share_location(space, manager, item_type.id).await?;
            }
            "disques" => add_location(space, manager, item_type.id).await?,
            _ => {}
        }
    }

    Ok(())
}

/// A field of each kind.
async fn add_fields(space: &Space, manager: &User, type_id: Ulid) -> laravel::Result<()> {
    let none = Settings::default();
    let isbn = Settings {
        format: Some(TextFormat::Isbn),
        ..none.clone()
    };
    let summary = Settings {
        max_length: Some(2000),
        ..none.clone()
    };
    let price = Settings {
        decimals: Some(2),
        minimum: Some(0.into()),
        ..none.clone()
    };
    let links = Settings {
        several: Some(true),
        ..none.clone()
    };

    for (name, address, kind, help, settings) in [
        ("ISBN", "isbn", FieldKind::Text, Some("Sous le code-barres."), isbn),
        ("Résumé", "resume", FieldKind::LongText, None, summary),
        (
            "Prix payé",
            "prix-paye",
            FieldKind::Number,
            Some("En dollars, avec les taxes."),
            price,
        ),
        ("Année de parution", "annee", FieldKind::Year, None, none.clone()),
        ("Date d'achat", "date-d-achat", FieldKind::Date, None, none.clone()),
        ("Durée du livre audio", "duree", FieldKind::Duration, None, none.clone()),
        ("Liens", "liens", FieldKind::Link, None, links),
        ("Dédicacé", "dedicace", FieldKind::YesNo, None, none),
    ] {
        let choices = fields::Choices {
            name: name.to_owned(),
            address: address.to_owned(),
            help: help.map(str::to_owned),
            settings,
        };
        fields::add(manager, space, type_id, kind, choices, kind == FieldKind::Year)
            .await?
            .map_err(|refused| laravel::Error::msg(format!("`{address}` can't be added: {refused:?}")))?;
    }

    Ok(())
}

/// Add a required field, and share it.
async fn share_location(space: &Space, manager: &User, type_id: Ulid) -> laravel::Result<()> {
    let choices = fields::Choices {
        name: "Emplacement".to_owned(),
        address: "emplacement".to_owned(),
        help: Some("La pièce et le meuble.".to_owned()),
        settings: Settings::default(),
    };
    let refused = |refused| laravel::Error::msg(format!("`emplacement` can't be shared: {refused:?}"));
    fields::add(manager, space, type_id, FieldKind::Text, choices, true)
        .await?
        .map_err(refused)?;
    let places = fields::all(space, type_id).await?.map(|(_, places)| places);
    let id = places
        .and_then(|places| places.last().map(|place| place.field_id))
        .ok_or_else(|| laravel::Error::msg("`emplacement` can't be found"))?;

    shared_fields::share(manager, space, type_id, id)
        .await?
        .map_err(refused)
}

/// Add the shared field to another type, where it is optional.
async fn add_location(space: &Space, manager: &User, type_id: Ulid) -> laravel::Result<()> {
    for field in shared_fields::all(space).await? {
        shared_fields::add(manager, space, type_id, field.id, false)
            .await?
            .map_err(|refused| laravel::Error::msg(format!("`{}` can't be added: {refused:?}", field.address)))?;
    }

    Ok(())
}
