FROM rust:1-bookworm AS build
WORKDIR /app
COPY . .
RUN cp "$(cargo bench --no-run --message-format=json | sed -n 's/.*"executable":"\([^"]*\/suite-[^"]*\)".*/\1/p')" /suite

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=build /suite /usr/local/bin/suite
ENTRYPOINT ["suite", "--bench"]
