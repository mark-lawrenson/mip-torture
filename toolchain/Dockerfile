# The same toolchain as an image, for hosts that are not orbs:
#   docker build -f toolchain/Dockerfile -t mip-torture .
#   docker run --rm --security-opt seccomp=unconfined mip-torture ./ci
# The sandbox needs unprivileged user namespaces, which Docker's default seccomp profile forbids.
# Untested: the hosts this was developed on have no Docker daemon.
FROM debian:trixie-slim
RUN apt-get update -qq && apt-get install -y -qq --no-install-recommends \
        ca-certificates curl git sudo jq build-essential cmake ninja-build bubblewrap \
        libgmp-dev libmpfr-dev libboost-dev zlib1g-dev util-linux \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -m fuzz && echo 'fuzz ALL=(ALL) NOPASSWD:ALL' > /etc/sudoers.d/fuzz
USER fuzz
WORKDIR /home/fuzz/mip-torture
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --component clippy,rustfmt
ENV PATH=/home/fuzz/.cargo/bin:$PATH
COPY --chown=fuzz toolchain/build.sh toolchain/build.sh
COPY --chown=fuzz workers workers
RUN toolchain/build.sh
COPY --chown=fuzz . .
RUN cargo build --release -p mip-torture
