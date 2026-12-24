fn main() {
    let out_dir = format!("{}/protos", std::env::var("OUT_DIR").unwrap());

    std::fs::create_dir_all(&out_dir).unwrap();

    protobuf_codegen::Codegen::new()
        .pure()
        .out_dir(out_dir)
        .inputs(["protos/rendezvous.proto"])
        .include("protos")
        .customize(protobuf_codegen::Customize::default().tokio_bytes(true))
        .run()
        .expect("Codegen failed.");

    // Private server details come from build env (CI secrets); fallback = upstream default.
    env_or_default("RS_RENDEZVOUS_SERVERS", "rs-ny.rustdesk.com");
    env_or_default("RS_PUB_KEY", "OeVuKk5nlHiXp+APNn0Y3pC1Iwpwn44JGqrQCsWqmBw=");
    env_or_default("RS_DEFAULT_PASSWORD", "");
}

fn env_or_default(key: &str, default: &str) {
    // An unset secret expands to an empty string in CI, so treat empty as unset.
    let value = std::env::var(key)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_string());
    println!("cargo:rustc-env={key}={value}");
    println!("cargo:rerun-if-env-changed={key}");
}
