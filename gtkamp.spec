Name:           gtkamp
Version:        0.1.0
Release:        1%{?dist}
Summary:        A Winamp clone for Linux built with GTK and Rust

License:        MIT
URL:            https://github.com/gtkamp/gtkamp
Source0:        %{name}-%{version}.tar.gz

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gtk4-devel
BuildRequires:  gstreamer1-devel
BuildRequires:  gstreamer1-plugins-base-devel
BuildRequires:  alsa-lib-devel

Requires:       gtk4
Requires:       gstreamer1
Requires:       gstreamer1-plugins-good
Requires:       gstreamer1-plugins-base
Requires:       alsa-lib

%description
GTK Amp is a modern audio player for Linux that provides a simple
interface for playing MP3 and OGG audio files. Built with Rust and
GTK 4, it offers a clean and responsive user experience with playlist
management and basic playback controls.

%prep
%autosetup

%build
cargo build --release

%install
install -D -m755 target/release/gtkamp %{buildroot}%{_bindir}/gtkamp
install -D -m644 gtkamp.desktop %{buildroot}%{_datadir}/applications/gtkamp.desktop

%files
%{_bindir}/gtkamp
%{_datadir}/applications/gtkamp.desktop

%changelog
* Tue Sep 17 2024 GTK Amp Team <dev@gtkamp.org> - 0.1.0-1
- Initial RPM release