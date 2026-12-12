# syntax=docker/dockerfile:1

FROM --platform=$BUILDPLATFORM rust:1-bookworm AS builder

WORKDIR /src

RUN rustup target add wasm32-unknown-unknown

COPY Cargo.toml Cargo.lock ./
# Match wasm-bindgen-cli exactly to the locked wasm-bindgen crate version.
RUN WB_VER="$(awk '/^name = "wasm-bindgen"$/{f=1;next} f && /^version = /{gsub(/"/,"",$3); print $3; exit}' Cargo.lock)" \
    && echo "Installing wasm-bindgen-cli ${WB_VER}" \
    && cargo install --locked wasm-bindgen-cli --version "${WB_VER}"

COPY src ./src
COPY assets ./assets
COPY web ./web
COPY logo.svg ./logo.svg

RUN cargo build --release --locked --target wasm32-unknown-unknown \
    && mkdir -p /out/pkg \
    && wasm-bindgen --target web --no-typescript --out-dir /out/pkg \
         target/wasm32-unknown-unknown/release/chimsim.wasm \
    && cp web/index.html /out/index.html \
    && cp web/app.html /out/app.html \
    && cp logo.svg /out/logo.svg \
    && cp assets/icon.png /out/icon.png

FROM nginx:1.27-alpine

LABEL org.opencontainers.image.source="https://github.com/polychroms/ChimSim" \
      org.opencontainers.image.url="https://github.com/polychroms/ChimSim" \
      org.opencontainers.image.licenses="MIT" \
      org.opencontainers.image.title="ChimSim Web" \
      org.opencontainers.image.description="Pure-Rust 2D chemistry equation calculator compiled to WebAssembly"

ENV AI_UPSTREAM="" \
    AI_MODEL="chimsim-qwen2.5-0.5b-ro-q8_0.gguf" \
    DB_API_UPSTREAM=""

COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --chmod=0755 web/docker-entrypoint-ai.sh /docker-entrypoint.d/40-chimsim-ai.sh
COPY --from=builder /out /usr/share/nginx/html

EXPOSE 80
