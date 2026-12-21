//! The roles and permissions that migrations create. Policies check permissions, never roles, so a new role only
//! needs its share of these.

pub const ADMIN: &str = "admin";

pub const MANAGE_SETTINGS: &str = "manage settings";
pub const MANAGE_ITEM_TYPES: &str = "manage item types";
pub const MANAGE_ENTITY_TYPES: &str = "manage entity types";
pub const VIEW_ACTIVITY_LOG: &str = "view activity log";
