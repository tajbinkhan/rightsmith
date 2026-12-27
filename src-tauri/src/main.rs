#[cfg(not(target_os = "macos"))]
compile_error!("Rightsmith only supports macOS: it extends Finder.");

fn main() {
    rightsmith_lib::run()
}
