#!/bin/sh
set -eu
cd "$(dirname "$0")"
rustc --edition=2021 -O src/main.rs -o CelestialClickerRust
