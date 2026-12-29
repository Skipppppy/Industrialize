#!/usr/bin/env bash
set -e

cd "$(dirname "$0")"

echo "Building Industrialize..."
cargo build --release --workspace

dist="dist/Industrialize"
release="target/release"

if [ -d "$dist" ]; then
    rm -rf "$dist"
fi

mkdir -p "$dist/foundation/lib"
mkdir -p "$dist/modification/industrialize"
mkdir -p "$dist/profiles"

if [ ! -f "$release/launcher" ]; then
    echo "launcher not found"
    exit 1
fi

if [ ! -f "$release/libfoundation.so" ]; then
    echo "libfoundation.so not found"
    exit 1
fi

if [ ! -f "$release/libindustrialize.so" ]; then
    echo "libindustrialize.so not found"
    exit 1
fi

cp "$release/launcher" "$dist/"
cp "$release/libfoundation.so" "$dist/foundation/"
cp "$release/libindustrialize.so" "$dist/modification/industrialize/"
cp "industrialize/mod.toml" "$dist/modification/industrialize/"

find "$release" -maxdepth 1 -type f -name "*.so" \
    ! -name "libfoundation.so" \
    ! -name "libindustrialize.so" \
    -exec cp {} "$dist/foundation/lib/" \;

if [ -d "industrialize/assets" ]; then
    cp -r "industrialize/assets" "$dist/modification/industrialize/"
fi

if [ -f "config.toml" ]; then
    cp "config.toml" "$dist/"
fi

echo "Build completed: $dist"