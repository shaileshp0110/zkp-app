use std::env;
use std::path::PathBuf;

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let protoc_path = root
        .parent()
        .unwrap()
        .join("node_modules/grpc-tools/bin/protoc");
    env::set_var("PROTOC", protoc_path);

    prost_build::compile_protos(&["proto/zkp.proto"], &["proto/"]).unwrap();
    tauri_build::build()
}
