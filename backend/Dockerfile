# Stage 1: build the program.
FROM rust:1.100.1-slim-trixie AS build
WORKDIR /app

# Install the exact Rust version pinned for the project.
COPY rust-toolchain.toml ./
RUN rustup toolchain install

COPY Cargo.toml Cargo.lock ./
COPY src ./src
# The cache mounts keep downloaded and compiled packages between builds.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/medwind-backend /medwind-backend

# Stage 2: only the program, with no shell or compiler, run as a normal user.
FROM gcr.io/distroless/cc-debian13:nonroot
COPY --from=build /medwind-backend /medwind-backend
ENV BIND_ADDRESS=0.0.0.0:3000
EXPOSE 3000
ENTRYPOINT ["/medwind-backend"]
