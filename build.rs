use std::path::Path;

fn main() {
    // A fresh clone uses generated signage and no bundled recording.
    // Existing local installations can keep their private artwork and track.
    for (flag, paths) in [
        (
            "local_marks",
            &["assets/whut-mark.png", "assets/whut-signature.png"][..],
        ),
        ("local_track", &["web/zhuoyue.mp3"][..]),
    ] {
        println!("cargo:rustc-check-cfg=cfg({flag})");
        for file in paths {
            // Watch the directory when a local file is missing. Watching a
            // nonexistent file would make Cargo rebuild on every invocation.
            let path = Path::new(file);
            let watch = if path.is_file() {
                path
            } else {
                path.parent().unwrap()
            };
            println!("cargo:rerun-if-changed={}", watch.display());
        }
        if paths.iter().all(|file| Path::new(file).is_file()) {
            println!("cargo:rustc-cfg={flag}");
        }
    }
}
