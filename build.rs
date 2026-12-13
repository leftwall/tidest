fn main() {
    cc::Build::new()
        .file("src/runtime/input/io_helpers.c")
        .compile("io_helpers");
}
