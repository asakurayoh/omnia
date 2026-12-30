use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// The addresses or networks of the reverse proxies in front of the application, or `*` for whichever calls it.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
