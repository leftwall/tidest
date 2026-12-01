# Add the Windows binary target, compile for it, and run with Wine

rustup target add x86_64-pc-windows-gnu
cargo build --target x86_64-pc-windows-gnu --release
wine target/x86_64-pc-windows-gnu/release/tidest.exe
