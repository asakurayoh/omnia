# Permissions

Who may do what comes from roles and permissions, stored by
[spatie-laravel-permission](https://github.com/spatie/laravel-permission-rust) (the `spatie_permission` crate, pinned
to an exact version because it is young). Users get roles, roles hold permissions, and the code only ever checks
permissions: a new role needs no code change, only its share of the permissions.

## The catalogue

| Role | Permissions |
| --- | --- |
| `admin` | `manage settings` ([settings](settings.md), and the [diagnostics page](setup.md#diagnostics) after setup), `manage item types` ([item types](item-types.md)), `manage entity types` ([entity types](entity-types.md), and deleting or [merging](entities.md#merging-two-entities) [entities](entities.md)), `view activity log` ([activity log](activity-log.md), and the authors in the [history of an entity](entities.md#history)) |

The first user gets `admin` at [setup](setup.md). There is no page to manage roles.

The code takes the names from `src/models/permissions.rs`, and the frontend from the `Permission` type of
`resources/js/types/index.ts`. The migrations that create them write the names out, so they never change once run:
renaming one takes a new migration. All grants use the `web` guard, without teams or wildcards.

## Checking a permission

- **On the server**, a policy asks the crate, through its `HasRoles` trait on `User`:
  `user.has_permission_to(permissions::MANAGE_SETTINGS).await`. Policies are therefore async and return
  `laravel::Result<bool>`.
- **In pages**, `auth.user.permissions` lists the names of every permission the user's roles give them (see
  [shared props](authentication.md#shared-props)), like `user?.permissions.includes('manage settings')`.

A user's roles and permissions are read from the database on every check, so revoking a role takes effect on the next
request. Only the crate's administrative list of permission names is cached, and the registrar resets it when it
creates or deletes a permission: run `ddev laravel permission:cache-reset` only after editing the tables directly.

## Adding a permission

1. Add a migration that creates it and gives it to `admin`, with `laravel::resolve::<PermissionRegistrar>()` as in
   `2026_12_20_000000_create_permission_tables`. Never edit a migration once deployed.
2. Add its name to `src/models/permissions.rs` and to the `Permission` type.
3. Check it in a policy, and in the page if it shows or hides something.
4. Give its name as the `permission` of the [help pages](help-pages.md) that describe what it allows.

`ddev laravel permission:show` lists the roles and permissions in the database. The crate's other commands
(`permission:create-role`, `permission:assign-role`…) work too, but anything the application relies on belongs in a
migration.

In tests, `User::factory().admin()` creates a user with the `admin` role.

## Tables

The `2026_12_20_000000_create_permission_tables` migration creates the crate's tables (`roles`, `permissions`,
`role_has_permissions`, `model_has_roles`, `model_has_permissions`) and the catalogue above, but for
`view activity log`, which `2026_12_20_000001_create_view_activity_log_permission` adds, and `manage entity types`,
which `2026_12_21_000003_create_manage_entity_types_permission` adds. `model_has_roles` and
`model_has_permissions` point to users by their integer `id` and the `model_type` `user`.
