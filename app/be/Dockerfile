# syntax=docker/dockerfile:1
FROM rust:1.99-bookworm AS build
WORKDIR /src
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release && cp target/release/sora-restaurant-be /sora-restaurant-be

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=build /sora-restaurant-be /usr/local/bin/sora-restaurant-be
COPY database ./database
COPY public ./public
COPY storage ./storage
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000 8080
ENTRYPOINT ["sora-restaurant-be"]
