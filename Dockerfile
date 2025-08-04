FROM rust:1.75

WORKDIR /app
COPY . .

RUN apt-get update && apt-get install -y pkg-config libssl-dev
RUN cargo build --release

CMD ["cargo", "run", "--release"]