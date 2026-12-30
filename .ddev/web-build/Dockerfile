# Keep this Rust version the same as in .github/workflows/ci.yml.
COPY --from=rust:1.100-bookworm /usr/local/rustup /usr/local/rustup
COPY --from=rust:1.100-bookworm /usr/local/cargo/bin /usr/local/cargo/bin
ENV RUSTUP_HOME=/usr/local/rustup PATH=/usr/local/cargo/bin:$PATH
RUN rustup component add clippy rustfmt
