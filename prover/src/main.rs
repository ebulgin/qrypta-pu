//! Qrypta HTTP API v1 — SP1 prover para ML-DSA-44 (FIPS 204)
//!
//! Endpoints:
//!   POST /prove       → genera proof SP1 sobre la firma ML-DSA-44
//!   GET  /health      → status del servidor
//!   GET  /params      → parametros del sistema
//!
//! Modos (via SP1_PROVER env var):
//!   SP1_PROVER=mock     → segundos, sin ZK real, para testing local
//!   SP1_PROVER=cpu      → ZK real local, lento pero funcional (default)
//!   SP1_PROVER=network  → Succinct Prover Network (proof real, rapido)

use axum::{
    routing::{get, post},
    Router, Json,
    extract::State,
};
use serde::{Deserialize, Serialize};
use sp1_sdk::{CpuProver, Prover, ProverClient, SP1Stdin};
use std::sync::Arc;

// ELF generado con: cd program && cargo prove build
// Reemplazar el placeholder con el ELF real antes de usar en produccion
const QRYPTA_ELF: &[u8] = include_bytes!("../../program/elf/riscv32im-succinct-zkvm-elf");

// ─── Tipos ────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct ProveRequest {
    pubkey_hex:    String,  // ML-DSA-44 pubkey hex (1312 bytes)
    message_hex:   String,  // mensaje firmado hex
    signature_hex: String,  // ML-DSA-44 signature hex (2420 bytes)
}

#[derive(Serialize)]
struct ProveResponse {
    success:            bool,
    proof_hex:          Option<String>,
    public_values_hex:  Option<String>,
    proof_size_bytes:   Option<usize>,
    generation_time_ms: Option<u64>,
    error:              Option<String>,
}

// ─── Estado compartido ────────────────────────────────────────────────────────

#[derive(Clone)]
struct AppState {
    // CpuProver es Send+Sync, se puede compartir via Arc
    prover: Arc<CpuProver>,
    mock:   bool,
}

// ─── Handlers ─────────────────────────────────────────────────────────────────

async fn handle_prove(
    State(state): State<AppState>,
    Json(req): Json<ProveRequest>,
) -> Json<ProveResponse> {
    let start = std::time::Instant::now();

    macro_rules! bail {
        ($msg:expr) => {
            return Json(ProveResponse {
                success: false, proof_hex: None, public_values_hex: None,
                proof_size_bytes: None, generation_time_ms: None,
                error: Some($msg.to_string()),
            })
        };
    }

    let pubkey    = match hex::decode(req.pubkey_hex.trim_start_matches("0x"))    { Ok(b) => b, Err(_) => bail!("invalid pubkey_hex") };
    let message   = match hex::decode(req.message_hex.trim_start_matches("0x"))   { Ok(b) => b, Err(_) => bail!("invalid message_hex") };
    let signature = match hex::decode(req.signature_hex.trim_start_matches("0x")) { Ok(b) => b, Err(_) => bail!("invalid signature_hex") };

    if pubkey.len()    != 1312 { bail!(format!("pubkey debe ser 1312 bytes, got {}", pubkey.len())) }
    if signature.len() != 2420 { bail!(format!("sig debe ser 2420 bytes, got {}", signature.len())) }

    let mut stdin = SP1Stdin::new();
    stdin.write_slice(&pubkey);
    stdin.write_slice(&message);
    stdin.write_slice(&signature);

    let (pk, _vk) = state.prover.setup(QRYPTA_ELF);

    let proof_result = if state.mock {
        state.prover.prove(&pk, &stdin).run()
    } else {
        state.prover.prove(&pk, &stdin).compressed().run()
    };

    let elapsed_ms = start.elapsed().as_millis() as u64;

    match proof_result {
        Ok(proof) => {
            let proof_bytes = proof.bytes();
            let pub_vals    = proof.public_values.as_slice().to_vec();
            tracing::info!("Proof OK: {} bytes en {}ms", proof_bytes.len(), elapsed_ms);
            Json(ProveResponse {
                success: true,
                proof_hex:          Some(hex::encode(&proof_bytes)),
                public_values_hex:  Some(hex::encode(&pub_vals)),
                proof_size_bytes:   Some(proof_bytes.len()),
                generation_time_ms: Some(elapsed_ms),
                error: None,
            })
        }
        Err(e) => {
            tracing::error!("Proof FAILED: {}", e);
            Json(ProveResponse {
                success: false, proof_hex: None, public_values_hex: None,
                proof_size_bytes: None, generation_time_ms: Some(elapsed_ms),
                error: Some(format!("proof failed: {e}")),
            })
        }
    }
}

async fn handle_health(State(state): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status":     "operational",
        "version":    "qrypta-prover-v1.0.0",
        "stack":      "SP1 v5.2.4 + libcrux-ml-dsa 0.0.8 (FIPS 204)",
        "algorithm":  "ML-DSA-44",
        "mode":       if state.mock { "mock (testing)" } else { "cpu (ZK real)" },
    }))
}

async fn handle_params() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "algorithm":       "ML-DSA-44 (NIST FIPS 204)",
        "pubkey_bytes":    1312,
        "signature_bytes": 2420,
        "zkvm":            "SP1 v5 (Succinct Labs — auditado por Veridise)",
        "public_values":   "64 bytes = keccak256(pubkey) || keccak256(message)",
        "on_chain":        "QryptaPQCGateway.sol → ISP1Verifier (Sepolia/Base)",
    }))
}

// ─── Main ─────────────────────────────────────────────────────────────────────

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()))
        .init();

    let port  = std::env::var("PORT").unwrap_or_else(|_| "3030".to_string());
    let mock  = std::env::var("SP1_PROVER").unwrap_or_default() == "mock";

    // Usar builder pattern correcto de SP1 v5
    let prover = if mock {
        tracing::info!("Modo MOCK — proof rapido para testing");
        ProverClient::builder().mock().build()
    } else {
        tracing::info!("Modo CPU — ZK proof real local");
        ProverClient::builder().cpu().build()
    };

    let state = AppState { prover: Arc::new(prover), mock };

    let app = Router::new()
        .route("/prove",  post(handle_prove))
        .route("/health", get(handle_health))
        .route("/params", get(handle_params))
        .with_state(state);

    let addr = format!("0.0.0.0:{port}");
    tracing::info!("Qrypta Prover: http://{}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
