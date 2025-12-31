FROM alpine:latest AS foundry
WORKDIR /foundry
RUN apk add --no-cache git cargo make linux-headers
RUN git clone https://github.com/foundry-rs/foundry.git .
RUN cargo build --release --bin cast

FROM alpine:latest AS run
COPY --from=foundry /foundry/target/release/cast /usr/local/bin
RUN apk add --no-cache libgcc
COPY ./docker/crontab /etc/crontabs/root
ENTRYPOINT ["crond", "-f"]
