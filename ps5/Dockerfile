# PS5 payload toolchain: Rust (build-std) + ps5-payload-dev SDK. Built by ps5/build.sh.
# Runs on arm64 or x86-64 hosts: everything here cross-compiles, nothing is emulated.
# ponytail: the Rust image is pinned by digest and the SDK by SHA-256; Debian's clang-19 packages
# float within trixie (point releases only). Pin a snapshot.debian.org date if that ever bites.
FROM rust:1.100.0-slim-trixie@sha256:e9d95b74296f7126a83ae3d041aeaba1ff4c478f13abc5cc034fcf7c131c3d4a
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates clang-19 lld-19 llvm-19 make curl unzip python3 \
    && rm -rf /var/lib/apt/lists/*
ENV PS5_PAYLOAD_SDK=/opt/ps5-payload-sdk LLVM_CONFIG=/usr/bin/llvm-config-19
ENV PATH=/usr/lib/llvm-19/bin:$PATH
# The image's own toolchain, the one rust-toolchain.toml pins: build-std needs its patched rust-src.
ENV RUSTUP_TOOLCHAIN=1.100.0 RUSTUP_AUTO_INSTALL=0
ARG SDK_URL=https://github.com/ps5-payload-dev/sdk/releases/download/v0.50/ps5-payload-sdk.zip
ARG SDK_SHA256=2993a69e52fea04a32bf1753318fc60b3f918ab635bdf946870e7d1849557bb2
RUN curl -fsSL --proto =https --retry 3 "$SDK_URL" -o /tmp/sdk.zip \
    && echo "$SDK_SHA256  /tmp/sdk.zip" | sha256sum -c - \
    && unzip -q /tmp/sdk.zip -d /opt && rm /tmp/sdk.zip \
    && test -x "$PS5_PAYLOAD_SDK/bin/prospero-clang"
# SDK master differs from v0.50 only in crt/ (firmware 14.23 to 14.42 offsets); drop at the next SDK release.
ARG SDK_COMMIT=dfcd88c5b30c6afd60a8ee771e46fef23e6a6aa0
ARG SDK_COMMIT_SHA256=f7c0c8f221c4634355576b4e12d83bda072df0f0614e77147828bc43c6cb1955
RUN curl -fsSL --proto =https --retry 3 "https://github.com/ps5-payload-dev/sdk/archive/$SDK_COMMIT.tar.gz" -o /tmp/sdk.tar.gz \
    && echo "$SDK_COMMIT_SHA256  /tmp/sdk.tar.gz" | sha256sum -c - \
    && tar -xzf /tmp/sdk.tar.gz -C /tmp \
    && make -C "/tmp/sdk-$SDK_COMMIT/crt" install DESTDIR="$PS5_PAYLOAD_SDK" \
    && rm -rf /tmp/sdk.tar.gz "/tmp/sdk-$SDK_COMMIT"
RUN rustup component add rust-src
COPY prepare-rust-std.py /tmp/
RUN python3 /tmp/prepare-rust-std.py && rm /tmp/prepare-rust-std.py
WORKDIR /work
