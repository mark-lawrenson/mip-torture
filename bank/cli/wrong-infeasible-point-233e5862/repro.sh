#!/bin/sh
cargo run --release -q -p mip-torture -- replay bank/cli/wrong-infeasible-point-233e5862 --solver highs-cli
