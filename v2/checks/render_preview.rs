//! Headless check; copied into the pinned engine checkout by CI, not a mod dependency.
use sand_host::script_scene::ScriptScene;
use serde_json::json;
use std::{collections::BTreeSet, env, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let mut scene = ScriptScene::load(Path::new(&args[0]))?;
    let out = Path::new(&args[1]);
    fs::create_dir_all(out)?;
    let (width, height) = scene.size();
    assert_eq!((width, height), (1280, 400));
    let mut frames = BTreeSet::new();
    for (name, unix) in [
        ("winter-day", 1797850800_i64),
        ("summer-day", 1782039600_i64),
        ("twilight", 1797866100_i64),
        ("full-moon-night", 1798075680_i64),
        ("waxing-moon", 1782071400_i64),
    ] {
        scene.dispatch("clock.changed", json!({"unixSeconds": unix}))?;
        let pixels = scene.frame();
        let mut ppm = format!("P6\n{width} {height}\n255\n").into_bytes();
        for pixel in &pixels {
            ppm.extend([(*pixel >> 16) as u8, (*pixel >> 8) as u8, *pixel as u8]);
        }
        assert!(frames.insert(pixels), "scene unexpectedly reused another frame");
        fs::write(out.join(format!("{name}.ppm")), ppm)?;
    }
    Ok(())
}
