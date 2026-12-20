# The Rust toolchain and the Laravel CLI, added to DDEV's web image. Node.js comes from `nodejs_version`.
COPY --from=rust:1.100-bookworm /usr/local/cargo /usr/local/cargo
COPY --from=rust:1.100-bookworm /usr/local/rustup /usr/local/rustup
ENV RUSTUP_HOME=/usr/local/rustup PATH=/usr/local/cargo/bin:$PATH
RUN rustup component add rustfmt clippy

RUN curl -fsSL https://laravel.com/install.sh \
    | LARAVEL_CLI_UNMANAGED_INSTALL=/usr/local/bin LARAVEL_CLI_DISABLE_UPDATE=1 LARAVEL_CLI_PRINT_QUIET=1 sh \
    && laravel --version
