#![forbid(unsafe_code)]

fn main() -> std::io::Result<()> {
    burncloud_www::write_site(std::path::Path::new("."))
}
