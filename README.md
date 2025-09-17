# GTK Amp

A Winamp clone for Linux built with Rust and GTK 4.

## Features

- Play MP3 and OGG audio files
- Playlist management
- Simple and intuitive GTK 4 interface
- Cross-platform audio playback with rodio

## Building

### Prerequisites

- Rust (latest stable)
- GTK 4 development libraries
- Audio system libraries (ALSA/PulseAudio)

On Ubuntu/Debian:
```bash
sudo apt install libgtk-4-dev libasound2-dev
```

On Fedora:
```bash
sudo dnf install gtk4-devel alsa-lib-devel
```

### Build from source

```bash
cargo build --release
```

Or use the provided build script:
```bash
./build.sh
```

## Packaging

### DEB Package
```bash
dpkg-buildpackage -us -uc
```

### RPM Package
```bash
rpmbuild -ba gtkamp.spec
```

### Flatpak
```bash
flatpak-builder build-dir org.gtkamp.GtkAmp.yml
```

## Usage

Run the application:
```bash
./target/release/gtkamp
```

1. Click "Add Files" to add MP3 or OGG files to your playlist
2. Select songs from the playlist
3. Use the playback controls (Play, Pause, Stop)

## License

MIT License