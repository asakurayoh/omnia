use app::models::{User, permissions};
use laravel::testing::prelude::*;
use spatie_permission::{HasRoles, PermissionRegistrar};

#[laravel::test]
async fn pages_follow_permissions_not_roles(app: Application) -> laravel::Result<()> {
    let registrar = laravel::resolve::<PermissionRegistrar>().await?;
    let curator = registrar.create_role("curator", "web", None).await?;
    registrar
        .role(&curator)
        .await?
        .give_permission_to(permissions::MANAGE_ITEM_TYPES)
        .await?;

    let user = User::factory().create().await?;
    user.assign_role("curator").await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.user.permissions", json!(["manage item types"]));
    app.get("/item-types").acting_as(&user).await.assert_ok();
    app.get("/settings").acting_as(&user).await.assert_forbidden();

    Ok(())
}
