use laravel::db::Transaction;
use spatie_permission::PermissionRegistrar;

const GUARD: &str = "web";
const PERMISSION: &str = "manage entity types";

/// The permission to define the entity types, given to `admin`.
pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    registrar.create_permission(PERMISSION, GUARD).await?;

    let admin = registrar.find_role("admin", GUARD, None).await?;
    registrar.role(&admin).await?.give_permissions_to([PERMISSION]).await
}
