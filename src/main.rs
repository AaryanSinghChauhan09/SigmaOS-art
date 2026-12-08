use art::*;
use std::collections::BTreeMap;

fn main() {
    let roots = [
        "/usr/share/backgrounds",
        "/usr/share/pixmaps",
        "/usr/share/icons",
        "/usr/share/wallpapers",
        "/usr/share/sounds",
    ];
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut unknown = 0;
    let mut total = 0;
    for r in roots {
        let Ok(rd) = std::fs::read_dir(r) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            total += 1;
            let f = identify(&p);
            *counts.entry(f.name().to_string()).or_default() += 1;
            if f == Format::Unknown {
                unknown += 1;
            }
        }
    }
    println!("art assets: {total} files");
    for (f, n) in &counts {
        println!("  {f}: {n}");
    }
    println!("unidentified: {unknown}");
}
