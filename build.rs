// Embed the app icon into the Windows executable (Explorer, taskbar, shortcuts).
fn main() {
    println!("cargo:rerun-if-changed=assets/icon/icon.ico");
    theme_presets();
    locales();
    lastfm_key();
    lyrics_key();
    projectm();
    // Recognize song's Core Audio tap is macOS 14.2 on: weakly, so the app still starts on
    // older macOS, which it checks before tapping.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rustc-link-arg=-Wl,-weak_framework,CoreAudio");
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            // Export `RTSSHooksCompatibility` from the executable so RTSS can read it.
            println!("cargo:rustc-link-arg=/EXPORT:RTSSHooksCompatibility,DATA");
        }
        winresource::WindowsResource::new()
            .set_icon("assets/icon/icon.ico")
            // Windows shows these as the program's name (Task Manager, the volume mixer, a
            // taskbar pin). Unset, they're the package's. The fork's name: `APP_NAME` in main.rs.
            .set("ProductName", "YouTube Music")
            .set("FileDescription", "YouTube Music")
            .set_manifest(MANIFEST)
            .compile()
            .expect("failed to embed Windows icon");
    }
}

// The segment heap returns freed memory to the OS far more readily than the default
// NT heap, which keeps the resident footprint down after bursts (images, JSON).
const MANIFEST: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <application xmlns="urn:schemas-microsoft-com:asm.v3">
    <windowsSettings>
      <heapType xmlns="http://schemas.microsoft.com/SMI/2020/WindowsSettings">SegmentHeap</heapType>
    </windowsSettings>
  </application>
</assembly>
"#;

// The Last.fm API key and secret, from YTM_LASTFM_API_KEY and YTM_LASTFM_API_SECRET
// (GitHub secrets in release builds), masked; src/lastfm.rs unmasks them. A build
// without them gets `None`, and Last.fm is off.
fn lastfm_key() {
    println!("cargo:rerun-if-env-changed=YTM_LASTFM_API_KEY");
    println!("cargo:rerun-if-env-changed=YTM_LASTFM_API_SECRET");
    let var = |name| std::env::var(name).map(|v| v.trim().to_owned()).unwrap_or_default();
    let (key, secret) = (var("YTM_LASTFM_API_KEY"), var("YTM_LASTFM_API_SECRET"));
    let out = if key.is_empty() || secret.is_empty() { "None".to_owned() } else { masked(&format!("{key}\n{secret}")) };
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("lastfm_key.rs"), out).unwrap();
}

// The access key for the hosted lyrics proxy, from LYRICS_PROXY_KEY (a GitHub secret in
// release builds), masked; src/lyrics.rs unmasks it. A build without one gets `None`, and
// doesn't ask that proxy.
fn lyrics_key() {
    println!("cargo:rerun-if-env-changed=LYRICS_PROXY_KEY");
    let key = std::env::var_os("LYRICS_PROXY_KEY").unwrap_or_default().to_string_lossy().trim().to_owned();
    // The form the proxy takes: it wouldn't know a release by any other key. The value
    // stays out of the message, which ends up in the build's log.
    let valid = (32..=128).contains(&key.len()) && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    assert!(key.is_empty() || valid, "LYRICS_PROXY_KEY isn't a key: it takes 32 to 128 letters, digits, - and _");
    let out = if key.is_empty() { "None".to_owned() } else { masked(&key) };
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("lyrics_key.rs"), out).unwrap();
}

// `text` XORed with random bytes made for this build, and those bytes, as the source of a
// `Some((masked, pad))`: so it isn't a plain string in the binary.
fn masked(text: &str) -> String {
    use std::hash::{BuildHasher, RandomState};
    // RandomState is seeded from the OS, so each build has its own pad.
    let seed = RandomState::new();
    let pad: Vec<u8> = (0..text.len()).map(|i| seed.hash_one(i) as u8).collect();
    let masked: Vec<u8> = text.bytes().zip(&pad).map(|(a, b)| a ^ b).collect();
    format!("Some((&{masked:?}, &{pad:?}))")
}

// ytm-rs-plus: the MilkDrop visualizer's engine, projectM (vendor/projectm, LGPL-2.1), built
// into the Windows build. projectM's own CMake build wants CMake and vcpkg; its sources
// compile as they are with the C++ compiler Rust already uses, given the headers
// vendor/projectm/update.py generated. The build script reruns for any of its inputs
// (a locale, a theme), so the libraries are kept in OUT_DIR and rebuilt only when
// vendor/projectm or the flags here change. Elsewhere there's no MilkDrop (`cfg(projectm)`).
fn projectm() {
    println!("cargo::rustc-check-cfg=cfg(projectm)");
    // YTM_NO_PROJECTM=1 builds without it, as other systems do (MilkDrop isn't offered).
    println!("cargo:rerun-if-env-changed=YTM_NO_PROJECTM");
    let var = |name| std::env::var(name).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") != "windows" || var("CARGO_CFG_TARGET_ENV") != "msvc" || !var("YTM_NO_PROJECTM").is_empty() {
        return;
    }
    let root = std::path::Path::new(&var("CARGO_MANIFEST_DIR")).join("vendor/projectm");
    println!("cargo:rerun-if-changed={}", root.display());
    let out = std::path::PathBuf::from(var("OUT_DIR"));
    let lib = root.join("src/libprojectM");
    let mut sources = Vec::new();
    for dir in [lib.clone(), root.join("generated"), root.join("vendor/hlslparser/src"), root.join("vendor/glad/src"), root.join("vendor/stb_image"), root.join("vendor/projectm-eval/projectm-eval")] {
        sources_in(&dir, &mut sources);
    }
    sources.push(root.join("ytm-rs-shim.cpp"));
    sources.sort();
    // What the libraries are built from: every file's path, size and time, and this
    // function's flags (bump FLAGS when they change).
    const FLAGS: u32 = 1;
    let stamp = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        FLAGS.hash(&mut h);
        var("PROFILE").hash(&mut h);
        let mut all = Vec::new();
        files_in(&root, &mut all);
        all.sort();
        for p in &all {
            let meta = std::fs::metadata(p).unwrap();
            (p, meta.len(), meta.modified().ok()).hash(&mut h);
        }
        format!("{:016x}", h.finish())
    };
    let stamp_path = out.join("projectm.stamp");
    let built = ["projectm_cpp.lib", "projectm_c.lib"].iter().all(|l| out.join(l).exists());
    if !built || std::fs::read_to_string(&stamp_path).ok().as_deref() != Some(stamp.as_str()) {
        let includes = [
            root.join("generated"),
            root.join("src/api/include"),
            root.join("src"),
            lib.clone(),
            lib.join("Renderer"),
            lib.join("MilkdropPreset"),
            lib.join("UserSprites"),
            root.join("vendor"),
            root.join("vendor/glad/include"),
            root.join("vendor/hlslparser/src"),
            root.join("vendor/stb_image"),
            root.join("vendor/projectm-eval"),
            root.join("vendor/projectm-eval/projectm-eval/api"),
        ];
        let base = || {
            let mut b = cc::Build::new();
            b.includes(&includes).warnings(false).cargo_metadata(false).flag("/w");
            for d in ["NOMINMAX", "WIN32_LEAN_AND_MEAN", "STBI_NO_DDS", "PROJECTM_STATIC_DEFINE", "PROJECTM_CXX_STATIC_DEFINE"] {
                b.define(d, None);
            }
            b.define("PRJM_F_SIZE", "8");
            b
        };
        let (cpp, c): (Vec<_>, Vec<_>) = sources.iter().partition(|p| p.extension().is_some_and(|e| e == "cpp"));
        // libprojectM's own CMake force-includes config.h into its C++ (features.cmake).
        base().cpp(true).std("c++17").flag("/EHsc").flag("/GR").flag("/FIconfig.h").files(cpp).compile("projectm_cpp");
        // projectm-eval as its CMake builds it: fast math in optimized builds.
        let mut cb = base();
        if var("PROFILE") == "release" {
            cb.flag("/fp:fast");
        }
        cb.files(c).compile("projectm_c");
        std::fs::write(&stamp_path, &stamp).unwrap();
    }
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=projectm_cpp");
    println!("cargo:rustc-link-lib=static=projectm_c");
    println!("cargo:rustc-link-lib=opengl32");
    println!("cargo:rustc-cfg=projectm");
}

/// The C and C++ files under `dir`, at any depth.
fn sources_in(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let mut all = Vec::new();
    files_in(dir, &mut all);
    out.extend(all.into_iter().filter(|p| p.extension().is_some_and(|e| e == "c" || e == "cpp")));
}

fn files_in(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.is_dir() {
            files_in(&p, out);
        } else {
            out.push(p);
        }
    }
}

// Embed every built-in theme (assets/themes/presets/<id>.json) as a table of id and text.
fn theme_presets() {
    let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/themes/presets");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "json")).collect())
        .unwrap_or_default();
    entries.sort();
    let mut out = String::from("&[\n");
    for p in entries {
        println!("cargo:rerun-if-changed={}", p.display());
        let id = p.file_stem().unwrap().to_string_lossy();
        out += &format!("    ({id:?}, include_str!({:?})),\n", p.display().to_string());
    }
    out += "]\n";
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("theme_presets.rs"), out).unwrap();
}

// Embed every language's files (locales/<lang>/*.ftl) as a table of language, percent
// translated and texts. src/i18n.rs reads only the ones a run shows, so the percent, which
// takes them all, is worked out here. .github/scripts/translations.cjs counts the same way.
fn locales() {
    let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("locales");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut langs: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    langs.sort();
    let english = message_ids(&dir.join("en-US"));
    let mut out = String::from("&[\n");
    for lang in langs {
        println!("cargo:rerun-if-changed={}", lang.display());
        let mut files: Vec<_> = std::fs::read_dir(&lang).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ftl")).collect();
        files.sort();
        // Rounded down, so 100 is only ever a complete language.
        let percent = message_ids(&lang).intersection(&english).count() * 100 / english.len();
        out += &format!("    ({:?}, {percent}, &[\n", lang.file_name().unwrap().to_string_lossy());
        for p in files {
            println!("cargo:rerun-if-changed={}", p.display());
            out += &format!("        include_str!({:?}),\n", p.display().to_string());
        }
        out += "    ]),\n";
    }
    out += "]\n";
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("locales.rs"), out).unwrap();
}

// The ids a language's files define: a message starts a line with its id, and its other
// lines are indented.
fn message_ids(lang: &std::path::Path) -> std::collections::HashSet<String> {
    let mut ids = std::collections::HashSet::new();
    for p in std::fs::read_dir(lang).unwrap().filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ftl")) {
        for line in std::fs::read_to_string(&p).unwrap().lines() {
            if let Some((id, _)) = line.split_once('=') {
                let id = id.trim_end_matches(' ');
                if id.starts_with(|c: char| c.is_ascii_alphabetic()) && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                    ids.insert(id.to_owned());
                }
            }
        }
    }
    ids
}
