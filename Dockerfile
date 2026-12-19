# ---- Build: statically linked against musl (Alpine). The result is a single file without runtime dependencies.
FROM rust:1-alpine AS build
RUN apk add --no-cache musl-dev build-base
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
COPY crates crates
COPY src-tauri src-tauri
RUN cargo build --release -p audiobook_server
# License texts of the built-in Rust libraries (python3 only in the build stage).
RUN apk add --no-cache python3
COPY scripts/rust-licenses.py scripts/
RUN python3 -I scripts/rust-licenses.py audiobook_server > /THIRD-PARTY-RUST.txt

# ---- Runtime: Alpine + FFmpeg from the official packages (instead of Debian FFmpeg with ~290 packages).
FROM alpine:3.25
RUN apk add --no-cache ffmpeg
COPY --from=build /src/target/release/audiobook_server /usr/local/bin/audiobook-creator
COPY LICENSE THIRD-PARTY-NOTICES.md /usr/share/licenses/audiobook-creator/
COPY --from=build /THIRD-PARTY-RUST.txt /usr/share/licenses/audiobook-creator/
ENV ABC_BIND=0.0.0.0:8080 ABC_ROOT=/data
VOLUME /data
EXPOSE 8080
USER 1000:1000
CMD ["audiobook-creator"]
