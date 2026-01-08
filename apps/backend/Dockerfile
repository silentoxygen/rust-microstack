# syntax=docker/dockerfile:1
FROM rust:1.83-alpine AS build
WORKDIR /app

RUN apk add --no-cache musl-dev

# Copy full workspace (simple + reliable)
COPY . .

# Build only backend
RUN cargo build -p backend --release

FROM alpine:3.20
RUN addgroup -S app && adduser -S -G app app && apk add --no-cache ca-certificates
USER app
WORKDIR /home/app

ENV BACKEND_LISTEN=0.0.0.0:8081
EXPOSE 8081

COPY --from=build /app/target/release/backend /usr/local/bin/backend
ENTRYPOINT ["backend"]
