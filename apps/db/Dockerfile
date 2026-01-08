# syntax=docker/dockerfile:1
FROM rust:1.83-alpine AS build
WORKDIR /app

RUN apk add --no-cache musl-dev

# Copy the full workspace (small repo; this is simplest + reliable)
COPY . .

# Build only the db binary
RUN cargo build -p db --release

FROM alpine:3.20
RUN addgroup -S app && adduser -S -G app app && apk add --no-cache ca-certificates
USER app
WORKDIR /home/app

ENV DB_LISTEN=0.0.0.0:9090
ENV DB_DATA_DIR=/home/app/data

# Create writable dir for non-root + optional volume mount
RUN mkdir -p /home/app/data

EXPOSE 9090
VOLUME ["/home/app/data"]

COPY --from=build /app/target/release/db /usr/local/bin/db
ENTRYPOINT ["db"]
