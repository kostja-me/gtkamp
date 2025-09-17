#!/bin/bash

set -e

echo "Building GTK Amp..."

# Build the Rust application
cargo build --release

echo "Build completed successfully!"
echo "Binary location: target/release/gtkamp"

# Make binary executable
chmod +x target/release/gtkamp

echo ""
echo "Packaging options:"
echo "1. For DEB package: dpkg-buildpackage -us -uc"
echo "2. For RPM package: rpmbuild -ba gtkamp.spec"
echo "3. For Flatpak: flatpak-builder build-dir org.gtkamp.GtkAmp.yml"
echo ""
echo "To run directly: ./target/release/gtkamp"