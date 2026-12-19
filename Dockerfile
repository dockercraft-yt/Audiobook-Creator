# ---- Build: statisch gegen musl (Alpine). Ergebnis ist eine einzelne Datei ohne Laufzeit-Abhängigkeiten.
FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev build-base
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY src-tauri src-tauri
RUN cargo build --release -p audiobook_server

# ---- Laufzeit: Alpine + FFmpeg aus den offiziellen Paketen (statt Debian-FFmpeg mit ~290 Paketen).
FROM alpine:3.25
RUN apk add --no-cache ffmpeg
COPY --from=build /src/target/release/audiobook_server /usr/local/bin/audiobook-creator
ENV ABC_BIND=0.0.0.0:8080 ABC_ROOT=/data
VOLUME /data
EXPOSE 8080
USER 1000:1000
CMD ["audiobook-creator"]
