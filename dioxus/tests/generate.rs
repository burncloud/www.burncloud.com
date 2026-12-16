//! Exercise the built generator without writing to the repository's public site.
#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::{Command, Output};

struct Sandbox(PathBuf);

impl Sandbox {
    fn new(label: &str) -> io::Result<Self> {
        let root =
            std::env::temp_dir().join(format!("burncloud-www-{}-{label}", std::process::id()));
        fs::create_dir(&root)?;
        Ok(Self(root))
    }

    fn run(&self) -> io::Result<Output> {
        Command::new(env!("CARGO_BIN_EXE_burncloud-www"))
            .current_dir(&self.0)
            .output()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn bilingual_routes_and_publication_boundaries() -> io::Result<()> {
    let sandbox = Sandbox::new("routes")?;
    let root = &sandbox.0;
    fs::create_dir(root.join("assets"))?;
    fs::write(root.join("assets/style.css"), "body{}")?;
    fs::write(root.join("index.html"), "existing site")?;
    let output = sandbox.run()?;
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(
        fs::read_to_string(root.join("index.html"))?,
        "existing site"
    );
    let dist = root.join("dist");
    assert_eq!(fs::read_to_string(dist.join("assets/style.css"))?, "body{}");
    let sitemap = fs::read_to_string(dist.join("sitemap.xml"))?;
    let guide = fs::read_to_string(dist.join("llms.txt"))?;
    assert_eq!(sitemap.matches("<loc>").count(), 10);
    for (prefix, lang) in [("", "en"), ("zh-cn/", "zh-CN")] {
        for route in ["", "models/", "gpu/", "docs/", "contact/", "pay/"] {
            let path = format!("{prefix}{route}");
            let url = format!("https://www.burncloud.com/{path}");
            let page = fs::read_to_string(dist.join(&path).join("index.html"))?;
            assert!(page.contains(&format!("<html lang=\"{lang}\">")), "{url}");
            assert!(
                page.contains(&format!("rel=\"canonical\" href=\"{url}\"")),
                "{url}"
            );
            let payment = route == "pay/";
            assert_eq!(page.contains("noindex,nofollow,noarchive"), payment);
            assert_eq!(sitemap.contains(&format!("<loc>{url}</loc>")), !payment);
            assert_eq!(guide.contains(&format!("]({url})")), !payment);
        }
    }
    assert!(fs::read_to_string(dist.join("404.html"))?.contains("noindex"));
    Ok(())
}

#[test]
fn missing_assets_fail_without_replacing_existing_pages() -> io::Result<()> {
    let sandbox = Sandbox::new("missing")?;
    let index = sandbox.0.join("dist/index.html");
    fs::create_dir(sandbox.0.join("dist"))?;
    fs::write(&index, "old")?;
    assert!(!sandbox.run()?.status.success());
    assert_eq!(fs::read_to_string(index)?, "old");
    Ok(())
}
