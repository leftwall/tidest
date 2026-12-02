# Add the Windows binary target, compile for it, and run with Wine

rustup target add x86_64-pc-windows-$1
cargo build --target x86_64-pc-windows-$1 --release
wine target/x86_64-pc-windows-$1/release/tidest.exe
