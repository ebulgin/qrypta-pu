use libcrux_ml_dsa::ml_dsa_44;
use tiny_keccak::{Keccak, Hasher};
use hex;
use serde_json;
use rand::RngCore;
use std::time::Instant;

fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut k = Keccak::v256();
    k.update(data);
    let mut h = [0u8; 32];
    k.finalize(&mut h);
    h
}

fn main() {
    println!("================================================================================");
    println!("  Qrypta PQC v1 - Generador de Inputs ML-DSA-44 (FIPS 204)");
    println!("================================================================================");
    println!();

    let mut rng = rand::thread_rng();

    // ─── 1. Generar keypair ───────────────────────────────────────────────
    // API libcrux-ml-dsa 0.0.8: generate_key_pair([u8; 32]) -> MLDSAKeyPair<1312, 2560>
    let mut keygen_randomness = [0u8; 32];
    rng.fill_bytes(&mut keygen_randomness);

    println!("Generando keypair ML-DSA-44...");
    let t0 = Instant::now();
    let keypair = ml_dsa_44::generate_key_pair(keygen_randomness);
    let signing_key      = &keypair.signing_key;
    let verification_key = &keypair.verification_key;
    let keygen_ms = t0.elapsed().as_millis();

    let pubkey_bytes: &[u8] = verification_key.as_ref();
    println!("  pubkey: {} bytes en {}ms", pubkey_bytes.len(), keygen_ms);
    assert_eq!(pubkey_bytes.len(), 1312, "FIPS 204: pubkey debe ser 1312 bytes");

    // ─── 2. Firmar mensaje ────────────────────────────────────────────────
    // API libcrux-ml-dsa 0.0.8: sign(&SigningKey, &[u8], &[u8], [u8;32]) -> Result<MLDSASignature>
    let message: &[u8] = b"Qrypta PQC v1.0 - Primer sistema ZK post-cuantico real para EVM. 2026.";
    let context: &[u8] = b"QRYPTA-V1";

    let mut sign_randomness = [0u8; 32];
    rng.fill_bytes(&mut sign_randomness);

    println!("Firmando mensaje...");
    let t1 = Instant::now();
    let signature = ml_dsa_44::sign(signing_key, message, context, sign_randomness)
        .expect("ML-DSA-44 signing failed");
    let sign_ms = t1.elapsed().as_millis();

    let sig_bytes: &[u8] = signature.as_ref();
    println!("  signature: {} bytes en {}ms", sig_bytes.len(), sign_ms);
    assert_eq!(sig_bytes.len(), 2420, "FIPS 204: signature debe ser 2420 bytes");

    // ─── 3. Verificar offline ─────────────────────────────────────────────
    // API libcrux-ml-dsa 0.0.8: verify(&VerificationKey, &[u8], &[u8], &MLDSASignature) -> Result
    println!("Verificando firma offline...");
    let t2 = Instant::now();
    ml_dsa_44::verify(verification_key, message, context, &signature)
        .expect("ML-DSA-44 verify FAILED -- bug critico en signing");
    let verify_ms = t2.elapsed().as_millis();
    println!("  verificacion OK en {}ms", verify_ms);

    // ─── 4. Public values ─────────────────────────────────────────────────
    let pubkey_hash  = keccak256(pubkey_bytes);
    let message_hash = keccak256(message);

    println!();
    println!("Public Values (verificables on-chain sin exponer la firma):");
    println!("  pubkey_hash:  0x{}", hex::encode(&pubkey_hash));
    println!("  message_hash: 0x{}", hex::encode(&message_hash));
    println!("  combined(64b): 0x{}{}", hex::encode(&pubkey_hash), hex::encode(&message_hash));

    // ─── 5. Output JSON para el prover API ────────────────────────────────
    let proof_input = serde_json::json!({
        "pubkey_hex":    hex::encode(pubkey_bytes),
        "message_hex":   hex::encode(message),
        "signature_hex": hex::encode(sig_bytes),
        "_metadata": {
            "algorithm":  "ML-DSA-44 (NIST FIPS 204)",
            "library":    "libcrux-ml-dsa 0.0.8 (NCC Group / Cryspen)",
            "pubkey_bytes":    pubkey_bytes.len(),
            "signature_bytes": sig_bytes.len(),
            "keygen_ms":  keygen_ms,
            "sign_ms":    sign_ms,
            "verify_ms":  verify_ms,
            "public_values": {
                "pubkey_hash":     format!("0x{}", hex::encode(&pubkey_hash)),
                "message_hash":    format!("0x{}", hex::encode(&message_hash)),
                "combined_64bytes": format!("0x{}{}", hex::encode(&pubkey_hash), hex::encode(&message_hash))
            }
        }
    });

    let out = serde_json::to_string_pretty(&proof_input).unwrap();
    std::fs::write("proof_input.json", &out).unwrap();

    println!();
    println!("{}", out);
    println!();
    println!("================================================================================");
    println!("OK - ML-DSA-44 REAL FUNCIONAL - Guardado en proof_input.json");
    println!("================================================================================");
    println!("Proximos pasos:");
    println!("  1. Compilar SP1 program en WSL2 o VPS");
    println!("  2. cargo run --bin qrypta-prover (HTTP server)");
    println!("  3. curl -X POST /prove -d @proof_input.json");
    println!("  4. El proof resultante se verifica en Sepolia");
}
