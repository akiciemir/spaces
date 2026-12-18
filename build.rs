fn main() {
    println!("cargo:rerun-if-changed=assets");
    embed_resource::compile("assets/spaces.rc", embed_resource::NONE)
        .manifest_required()
        .expect("embedding assets/spaces.rc failed (needs windres or rc.exe)");
}
