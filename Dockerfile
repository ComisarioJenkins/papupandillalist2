FROM rust:slim-bookworm AS builder

# Instalar dependencias del sistema para SSL y Postgres
RUN apt-get update && apt-get install -y pkg-config libssl-dev libpq-dev && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY . .

# Instalar sqlx-cli para crear las tablas en Neon durante la compilación
RUN cargo install sqlx-cli --no-default-features --features rustls,postgres

# Recibir la URL de Neon al construir la imagen, crear tablas y compilar
ARG DATABASE_URL
ENV DATABASE_URL=$DATABASE_URL
RUN cargo sqlx migrate run
RUN cargo build --release -p pointercrate-example

# Imagen final liviana para ejecutar el servidor
FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates libssl3 libpq5 && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/pointercrate-example /app/pointercrate-example
COPY --from=builder /app/pointercrate-example/static /app/pointercrate-example/static
COPY --from=builder /app/pointercrate-core-pages/static /app/pointercrate-core-pages/static
COPY --from=builder /app/pointercrate-user-pages/static /app/pointercrate-user-pages/static
COPY --from=builder /app/pointercrate-demonlist-pages/static /app/pointercrate-demonlist-pages/static


# Configuración de red para Koyeb y creación del archivo .secret
ENV ROCKET_ADDRESS=0.0.0.0
ENV ROCKET_PORT=8000
EXPOSE 8000

CMD ["sh", "-c", "echo \"${SECRET_KEY:-clave-secreta-aleatoria-12345}\" > .secret && ./pointercrate-example"]
