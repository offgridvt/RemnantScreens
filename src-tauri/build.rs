fn main() {
    // The Sentry DSN for crash reports is read at build time (crash.rs).
    println!("cargo:rerun-if-env-changed=SENTRY_DSN");
    tauri_build::build()
}
