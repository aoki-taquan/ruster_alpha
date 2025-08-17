FROM rust:1.89.0-bookworm

RUN apt-get update && apt-get install -y \
    build-essential \
    libbpf-dev \
    libbpf-tools \
    ethtool \
    iproute2

RUN cargo init --bin ruster

WORKDIR /ruster

COPY ./Cargo.lock ./Cargo.lock
COPY ./Cargo.toml ./Cargo.toml

RUN cargo build 

RUN rm src/*.rs
COPY ./src ./src

# src/main.rsの更新が検知されないで，build cacheが使われることがあるため
RUN touch -c src/main.rs

# 開発中のためdebugビルド
RUN cargo build

CMD ["cargo", "run"]
#CMD ["sleep", "100000000"]