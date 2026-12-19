use laravel::config::Section;

#[derive(Clone, Debug, Section)]
pub struct Proxies {
    /// The load balancers in front of the application, like `10.0.0.0/8`, or `*` for whichever proxy calls it.
    /// Without them, every client seems to come from the proxy, and per-address limits would apply to everyone.
    #[env("TRUSTED_PROXIES", separator = ",")]
    pub trusted: Vec<String>,
}
