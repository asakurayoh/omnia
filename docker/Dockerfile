# Development image: the Rust toolchain, Node.js and the Laravel CLI. The source code, Cargo's caches and
# node_modules live on the host and are mounted by bin/dev, so this image holds tools only.
FROM node:24-bookworm-slim AS node

FROM rust:1.100-bookworm

RUN rustup component add rustfmt clippy

COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

RUN curl -fsSL https://laravel.com/install.sh \
    | LARAVEL_CLI_UNMANAGED_INSTALL=/usr/local/bin LARAVEL_CLI_DISABLE_UPDATE=1 LARAVEL_CLI_PRINT_QUIET=1 sh \
    && laravel --version
