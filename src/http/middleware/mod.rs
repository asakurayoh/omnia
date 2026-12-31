mod handle_inertia_requests;
mod main_language;
mod main_site;
mod search_engines;

pub use handle_inertia_requests::HandleInertiaRequests;
pub use main_language::in_main_language;
pub use main_site::open_main_site;
pub use search_engines::refuse_indexing;
