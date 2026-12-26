use std::env;

fn main() {
    println!("cargo:rerun-if-env-changed=VERSION");
    println!("cargo:rerun-if-env-changed=COMMIT_ID");
    println!("cargo:rerun-if-env-changed=BUILD_EPOCH");
    println!("cargo:rerun-if-changed=site.txt");

    for key in ["VERSION", "COMMIT_ID", "BUILD_EPOCH"] {
        println!(
            "cargo:rustc-env=APP_{key}={}",
            env::var(key).unwrap_or_default()
        );
    }

    if let Ok(idea) = std::fs::read_to_string("IDEA.md") {
        for key in ["internal_name", "internal_org"] {
            if let Some(value) = idea.lines().find_map(|line| {
                line.strip_prefix(&format!("{key}:"))
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
            }) {
                println!("cargo:rustc-env=APP_{}={value}", key.to_ascii_uppercase());
            }
        }
    }

    let site = std::fs::read_to_string("site.txt").unwrap_or_default();
    println!("cargo:rustc-env=APP_SITE={}", site.trim());
}
