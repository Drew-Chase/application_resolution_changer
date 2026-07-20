set windows-shell := ["powershell.exe", "-NoProfile", "-NoLogo","-Command"]

build:
    @cargo build --release
help:
    @cargo run --bin arc -- --help
list-display:
    @cargo run --bin arc -- --list-displays
installer: build
    @makensis ./installer.nsi