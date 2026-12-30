#!/usr/bin/env bash
set -e

cd "$(dirname "$0")"

echo "Building Industrialize..."
cargo build --release --workspace

_dist="dist/Industrialize"
_release="target/release"
_config_path="config.toml"

if [ -d "$_dist" ]; then
    rm -rf "$_dist"
fi

mkdir -p "$_dist/foundation/lib"
mkdir -p "$_dist/modification/industrialize"
mkdir -p "$_dist/profiles"

if [ ! -f "$_release/launcher" ]; then
    echo "launcher not found"
    exit 1
fi

if [ ! -f "$_release/libfoundation.so" ]; then
    echo "libfoundation.so not found"
    exit 1
fi

if [ ! -f "$_release/libindustrialize.so" ]; then
    echo "libindustrialize.so not found"
    exit 1
fi

if [ ! -f "$_config_path" ]; then
    cat > "$_config_path" <<'EOF'
[graphics]
width = 1280
height = 720
fullscreen = false
fps_limit = 0
brightness = 100
antialiasing = 2
EOF
fi

cp "$_release/launcher" "$_dist/"
cp "$_release/libfoundation.so" "$_dist/foundation/"
cp "$_release/libindustrialize.so" "$_dist/modification/industrialize/"
cp "industrialize/mod.toml" "$_dist/modification/industrialize/"
cp "$_config_path" "$_dist/"

find "$_release" -maxdepth 1 -type f -name "*.so" \
    ! -name "libfoundation.so" \
    ! -name "libindustrialize.so" \
    -exec cp {} "$_dist/foundation/lib/" \;

if [ -d "industrialize/assets" ]; then
    cp -r "industrialize/assets" "$_dist/modification/industrialize/"
fi

echo "Build completed: $_dist"