FROM alpine:latest AS foundry
WORKDIR /foundry
RUN apk add --no-cache git cargo make linux-headers
RUN git clone https://github.com/foundry-rs/foundry.git .
RUN cargo build --release --bin cast

FROM alpine:latest AS run
COPY --from=foundry /foundry/target/release/cast /usr/local/bin
RUN apk add --no-cache libgcc s-nail sshpass
RUN ln -sf /mnt/lib /var/lib/cron && \
    ln -sf /mnt/log /var/log/cron && \
    ln -sf /mnt/mail /var/spool/mail/reports
COPY ./docker/crontab /etc/crontabs/root
COPY ./docker/mail.rc /etc/mail.rc
COPY ./docker/bin /usr/local/bin/
ENTRYPOINT ["/usr/local/bin/entrypoint"]
