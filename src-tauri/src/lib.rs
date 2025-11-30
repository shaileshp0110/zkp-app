mod proto;
mod zkp;
use base64::prelude::*;
use prost::Message;
use proto::zkp::{
    GenerateProofRequest, GenerateProofResponse, VerifyProofRequest, VerifyProofResponse,
};
use std::io::Cursor;
use std::sync::Mutex;
use tauri::State;
use zkp::ZkpManager;

// Create a managed state for ZkpManager
struct ZkpState(Mutex<ZkpManager>);

#[tauri::command]
fn prove(state: State<ZkpState>, request: String) -> Result<String, String> {
    let manager = state.0.lock().unwrap();

    // Decode Base64
    let request_bytes = BASE64_STANDARD
        .decode(request)
        .map_err(|e| format!("Base64 decode error: {}", e))?;

    // Deserialize Protobuf
    let request_proto = GenerateProofRequest::decode(&mut Cursor::new(request_bytes))
        .map_err(|e| format!("Protobuf decode error: {}", e))?;

    let secret = request_proto.secret as u64;

    // Generate Proof
    let (proof, public_inputs) = manager.generate_proof(secret);

    // Create Response Protobuf
    let response_proto = GenerateProofResponse {
        proof,
        public_inputs,
    };

    // Serialize Protobuf
    let mut response_bytes = Vec::new();
    response_proto
        .encode(&mut response_bytes)
        .map_err(|e| format!("Protobuf encode error: {}", e))?;

    // Encode Base64
    Ok(BASE64_STANDARD.encode(response_bytes))
}

#[tauri::command]
fn verify(state: State<ZkpState>, request: String) -> Result<String, String> {
    let manager = state.0.lock().unwrap();

    // Decode Base64
    let request_bytes = BASE64_STANDARD
        .decode(request)
        .map_err(|e| format!("Base64 decode error: {}", e))?;

    // Deserialize Protobuf
    let request_proto = VerifyProofRequest::decode(&mut Cursor::new(request_bytes))
        .map_err(|e| format!("Protobuf decode error: {}", e))?;

    // Verify Proof
    let is_valid = manager.verify_proof(request_proto.proof, request_proto.public_inputs);

    // Create Response Protobuf
    let response_proto = VerifyProofResponse { is_valid };

    // Serialize Protobuf
    let mut response_bytes = Vec::new();
    response_proto
        .encode(&mut response_bytes)
        .map_err(|e| format!("Protobuf encode error: {}", e))?;

    // Encode Base64
    Ok(BASE64_STANDARD.encode(response_bytes))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(ZkpState(Mutex::new(ZkpManager::new())))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![prove, verify])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
