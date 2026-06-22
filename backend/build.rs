fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        .build_server(true)
        .compile_protos(&["proto/platform.proto"], &["proto"])?;

    // Bake the build date into the binary for 30-day trial enforcement.
    let output = std::process::Command::new("sh")
        .args(["-c", "date +%Y-%m-%d"])
        .output()
        .expect("failed to get build date");
    let date = String::from_utf8(output.stdout).expect("date output is not UTF-8");
    println!("cargo:rustc-env=RAGNAROK_BUILD_DATE={}", date.trim());
    println!("cargo:rerun-if-changed=build.rs");

    Ok(())
}
