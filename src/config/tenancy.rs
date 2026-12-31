use laravel::config::Config;
use tenancy::{Isolation, TenancyConfig};

/// The first segments of the paths that belong to the whole installation, which no space may have as its address.
const RESERVED_ADDRESSES: [&str; 12] = [
    "api",
    "broadcasting",
    "build",
    "connexion",
    "deconnexion",
    "images",
    "login",
    "logout",
    "profil",
    "profile",
    "setup",
    "up",
];

/// Set here rather than in the environment, so that no installation can run without them.
pub fn protect_spaces(config: &mut Config) {
    let tenancy = config.section_mut::<TenancyConfig>();
    tenancy.isolation = Isolation::Rows;
    tenancy.strict = true;
    // Replaces the crate's own list, which is meant for subdomains and would refuse `blog` or `media`...
    tenancy.reserved_keys = RESERVED_ADDRESSES.map(str::to_owned).to_vec();
}
