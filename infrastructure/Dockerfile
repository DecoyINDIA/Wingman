# Official image index lists 1.100.0-bookworm; install the repository's exact
# patched toolchain explicitly instead of assuming a 1.100.1 image tag exists.
FROM rust:1.100.0-bookworm AS build
RUN rustup toolchain install 1.100.1 --profile minimal
ENV RUSTUP_TOOLCHAIN=1.100.1
WORKDIR /source
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY services ./services
COPY benchmarks ./benchmarks
RUN cargo build --locked --release -p wingman-service --bins

FROM debian:bookworm-slim AS runtime
LABEL org.opencontainers.image.source="https://github.com/DecoyINDIA/Wingman"
LABEL org.opencontainers.image.description="Wingman single-owner reminder API and durable worker; development foundation"
COPY --from=build /source/target/release/wingman-api /usr/local/bin/wingman-api
COPY --from=build /source/target/release/wingman-worker /usr/local/bin/wingman-worker
USER 65532:65532
WORKDIR /tmp
EXPOSE 8080
CMD ["wingman-api"]
