FROM rust:1.79 AS build
WORKDIR /src
COPY sid/Cargo.toml sid/Cargo.lock ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && cargo build --release --locked && rm -rf src
COPY sid/src ./src
RUN touch src/main.rs && cargo build --release --locked

FROM debian:12-slim
COPY --from=build /src/target/release/sid /usr/local/bin/sid
ENTRYPOINT ["sid"]
