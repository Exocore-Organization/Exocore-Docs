//! Generate the same guide for static hosting and offline reading.
use super::{App, BUNDLE, site};
use std::{fs, io, path::Path};
use zip::{ZipWriter, write::FileOptions};

pub fn bundle(root: &Path) -> io::Result<()> {
    let mut paths = Vec::new();
    for dir in [
        "Exomotion",
        "Exomotion/assets",
        "Exomotion/images/desktop",
        "Exomotion/images/mobile",
    ] {
        for item in fs::read_dir(root.join(dir))? {
            let item = item?;
            let p = item.path();
            if item.file_type()?.is_file()
                && matches!(
                    p.extension().and_then(|s| s.to_str()),
                    Some(
                        "html"
                            | "md"
                            | "txt"
                            | "mp4"
                            | "zip"
                            | "glb"
                            | "png"
                            | "webp"
                            | "exoplugins"
                            | "json"
                    )
                )
            {
                paths.push((dir, item.file_name()));
            }
        }
    }
    paths.sort();
    let file = root.join(BUNDLE);
    let temp = file.with_extension("zip.tmp");
    let mut archive = ZipWriter::new(fs::File::create(&temp)?);
    for (dir, name) in paths {
        archive.start_file(
            format!("{dir}/{}", name.to_string_lossy()),
            FileOptions::default(),
        )?;
        if dir == "Exomotion" && name == "index.html" {
            use std::io::Write;
            archive.write_all(site::offline(root)?.as_bytes())?;
        } else {
            io::copy(
                &mut fs::File::open(root.join(dir).join(name))?,
                &mut archive,
            )?;
        }
    }
    archive.finish()?.sync_all()?;
    fs::rename(temp, file)
}

pub fn build(app: &App, output: &Path) -> io::Result<()> {
    // Fail on stale output instead of publishing files left by a previous build.
    fs::create_dir(output)?;
    let write = |url: &str, bytes: &[u8]| -> io::Result<()> {
        let dest = output.join(url.trim_start_matches('/'));
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::write(dest, bytes)
    };
    for (url, p) in &app.pages {
        let end = if url.ends_with('/') {
            "index.html"
        } else if url.ends_with(".css") {
            ""
        } else {
            ".html"
        };
        write(&format!("{url}{end}"), &p.plain)?;
    }
    for (url, a) in &app.assets {
        let dest = output.join(url.trim_start_matches('/'));
        fs::create_dir_all(dest.parent().unwrap())?;
        fs::copy(&a.path, dest)?;
    }
    write("404.html", site::missing().as_bytes())?;
    write("search.html", app.index.static_search().as_bytes())?;
    write("public/search.js", include_bytes!("../public/search.js"))
}
