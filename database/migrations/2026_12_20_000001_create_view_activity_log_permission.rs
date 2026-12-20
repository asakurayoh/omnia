use laravel::db::Transaction;
use spatie_permission::PermissionRegistrar;

const GUARD: &str = "web";
const PERMISSION: &str = "view activity log";

/// The permission to read the activity log, given to `admin`.
pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    registrar.create_permission(PERMISSION, GUARD).await?;

    let admin = registrar.find_role("admin", GUARD, None).await?;
    registrar.role(&admin).await?.give_permissions_to([PERMISSION]).await
}
