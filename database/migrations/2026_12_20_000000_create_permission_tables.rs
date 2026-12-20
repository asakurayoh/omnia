use laravel::db::Transaction;
use spatie_permission::PermissionRegistrar;

const GUARD: &str = "web";
const PERMISSIONS: [&str; 2] = ["manage settings", "manage item types"];

/// The package's roles and permissions tables, with an `admin` role holding every permission.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    spatie_permission::migrate(tx).await?;

    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    for permission in PERMISSIONS {
        registrar.create_permission(permission, GUARD).await?;
    }

    let admin = registrar.create_role("admin", GUARD, None).await?;
    registrar.role(&admin).await?.give_permissions_to(PERMISSIONS).await
}
