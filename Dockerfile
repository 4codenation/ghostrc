FROM rust:1-bookworm AS build

WORKDIR /src

COPY Cargo.toml Cargo.lock ./
COPY Resources ./Resources
COPY src ./src

RUN cargo build --locked --release

FROM debian:bookworm-slim

RUN useradd --system --uid 10001 --create-home ghostrc \
    && mkdir /workspace \
    && chown ghostrc:ghostrc /workspace

COPY --from=build /src/target/release/ghostrc /usr/local/bin/ghostrc

WORKDIR /workspace
USER ghostrc

ENTRYPOINT ["ghostrc"]
