FROM rust:latest AS builder

COPY ./pick-and-put-lib ./pick-and-put-lib
COPY ./pick-and-put-proxy ./pick-and-put-proxy
COPY ./Cargo.toml ./Cargo.toml

RUN cargo build --release --bin main

FROM alpine
 
COPY --from=builder target/release/main ./main
CMD ['./main']