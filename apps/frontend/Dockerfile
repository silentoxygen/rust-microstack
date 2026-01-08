# syntax=docker/dockerfile:1
FROM rust:1.83-alpine AS build
WORKDIR /app

RUN apk add --no-cache musl-dev

# Copy full workspace (simple + reliable)
COPY . .

# Build only frontend
RUN cargo build -p frontend --release

FROM alpine:3.20
RUN addgroup -S app && adduser -S -G app app && apk add --no-cache ca-certificates
USER app
WORKDIR /home/app

ENV FRONTEND_LISTEN=0.0.0.0:8080
EXPOSE 8080

COPY --from=build /app/target/release/frontend /usr/local/bin/frontend
ENTRYPOINT ["frontend"]
