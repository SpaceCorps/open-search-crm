FROM rust:1-bookworm AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs example.json ./
COPY src/ src/
ENV CARGO_TARGET_DIR=/build
RUN cargo build --locked --release

FROM debian:bookworm-slim
COPY --from=build /build/release/open-search-crm /usr/local/bin/open-search-crm
USER 10001:10001
ENV OPEN_SEARCH_CRM_DATA=/tmp/open-search-crm/audit.json
ENTRYPOINT ["open-search-crm"]
