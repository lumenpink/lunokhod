# Multi-stage build para Lunokhod conforme padrões GOSPLAN e Kollontai
FROM rust:1.82-alpine AS builder

RUN apk add --no-cache musl-dev git

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY include ./include

RUN cargo build --release

FROM alpine:3.20

RUN adduser -D -u 1000 -g 1000 appuser && \
    apk add --no-cache git

WORKDIR /workspace
COPY --from=builder /app/target/release/lunokhod /usr/local/bin/lunokhod
COPY --from=builder /app/target/release/lk /usr/local/bin/lk

USER 1000:1000

ENTRYPOINT ["/usr/local/bin/lk"]
CMD ["check"]
