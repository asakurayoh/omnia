use laravel::config::Config;
use tenancy::{Isolation, TenancyConfig};

/// The first segments of the paths that belong to the whole installation, which no space may have as its address.
const RESERVED_ADDRESSES: [&str; 9] = [
    "admin",
    "connexion",
    "deconnexion",
    "invitation",
    "login",
    "logout",
    "profil",
    "profile",
    "setup",
];

/// The paths of the server itself. No address may even start with one.
const TECHNICAL_PATHS: [&str; 5] = ["api", "broadcasting", "build", "images", "up"];

/// Whether no space may have this address.
pub fn is_reserved(address: &str) -> bool {
    RESERVED_ADDRESSES.contains(&address) || TECHNICAL_PATHS.iter().any(|path| address.starts_with(path))
}

/// Set here rather than in the environment, so that no installation can run without them.
pub fn protect_spaces(config: &mut Config) {
    let tenancy = config.section_mut::<TenancyConfig>();
    tenancy.isolation = Isolation::Rows;
    tenancy.strict = true;
    // Replaces the crate's own list, which is meant for subdomains and would refuse `blog` or `media`...
    tenancy.reserved_keys = [RESERVED_ADDRESSES.as_slice(), TECHNICAL_PATHS.as_slice()]
        .concat()
        .into_iter()
        .map(str::to_owned)
        .collect();
}
