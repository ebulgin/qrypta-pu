//! Qrypta SP1 Program — verifica una firma ML-DSA-44 REAL dentro del zkVM
//!
//! Stack:
//!   - SP1 (Succinct Labs) — zkVM RISC-V probado en produccion
//!   - libcrux-ml-dsa >= 0.0.8 — implementacion de FIPS 204 auditada
//!     por NCC Group / Cryspen. Bug critico en 0.0.3 corregido en 0.0.8.
//!
//! Que prueba este program:
//!   Si el proof es valido on-chain, significa que:
//!   1. El programa ejecuto sin panic dentro del zkVM
//!   2. ml_dsa_44::verify() retorno Ok() para (pubkey, message, signature)
//!   3. pubkey y message son los que el contrato recibi en public_values
//!
//! Public values committidos (verificables on-chain sin revelar la firma):
//!   [0..32]  keccak256(pubkey_bytes)   — hash de la clave publica
//!   [32..64] keccak256(message_bytes)  — hash del mensaje firmado
//!
//! La firma NUNCA sale del zkVM — es el witness privado.

#![no_std]
#![no_main]
sp1_zkvm::entrypoint!(main);

extern crate alloc;
use alloc::vec::Vec;

use libcrux_ml_dsa::ml_dsa_44::{self, MLDSA44SigningKey, MLDSA44VerificationKey};

/// Longitudes fijas de ML-DSA-44 (FIPS 204 Tabla 1)
const PUBKEY_LEN: usize  = 1312;
const SIG_LEN:    usize  = 2420;

pub fn main() {
    // ─── 1. Leer inputs privados del zkVM stdin ────────────────────────────
    // Orden: pubkey_bytes, message_bytes, signature_bytes
    let pubkey_bytes: Vec<u8>    = sp1_zkvm::io::read_vec();
    let message:      Vec<u8>    = sp1_zkvm::io::read_vec();
    let sig_bytes:    Vec<u8>    = sp1_zkvm::io::read_vec();

    // ─── 2. Validar longitudes (falla rapido, no crashea de forma opaca) ───
    assert!(
        pubkey_bytes.len() == PUBKEY_LEN,
        "pubkey must be {} bytes, got {}",
        PUBKEY_LEN,
        pubkey_bytes.len()
    );
    assert!(
        sig_bytes.len() == SIG_LEN,
        "signature must be {} bytes, got {}",
        SIG_LEN,
        sig_bytes.len()
    );

    // ─── 3. Parsear pubkey ─────────────────────────────────────────────────
    // libcrux-ml-dsa >= 0.0.8: MLDSA44VerificationKey::try_from(&[u8; 1312])
    let pubkey_arr: &[u8; PUBKEY_LEN] = pubkey_bytes
        .as_slice()
        .try_into()
        .expect("pubkey slice to array");

    let pubkey = MLDSA44VerificationKey::from(pubkey_arr);

    // ─── 4. Parsear signature ──────────────────────────────────────────────
    let sig_arr: &[u8; SIG_LEN] = sig_bytes
        .as_slice()
        .try_into()
        .expect("signature slice to array");

    // ─── 5. Verificar firma ML-DSA-44 ──────────────────────────────────────
    // Context = b"" segun FIPS 204 Section 5.3 para aplicaciones genericas
    let context: &[u8] = b"QRYPTA-V1";

    let result = ml_dsa_44::verify(&pubkey, &message, context, sig_arr);

    // Si falla: panic → SP1 no genera proof → gateway on-chain rechaza
    result.expect("ML-DSA-44 signature verification FAILED — proof not generated");

    // ─── 6. Commit de public values ────────────────────────────────────────
    // Estos valores son lo que el verifier on-chain puede ver y verificar.
    // Commiteamos los hashes para no exponer pubkey/mensaje completos en calldata.
    // El contrato compara estos hashes contra los esperados.
    //
    // Encoding: cada campo como 32 bytes (keccak256), concatenados.
    // Total public_values = 64 bytes.

    // keccak256 de pubkey — identificador de la clave sin exponer la clave
    let pubkey_hash = keccak256(&pubkey_bytes);
    // keccak256 de message — compromiso del mensaje firmado
    let message_hash = keccak256(&message);

    sp1_zkvm::io::commit_slice(&pubkey_hash);
    sp1_zkvm::io::commit_slice(&message_hash);
}

/// keccak256 portable sin_std para usar dentro del zkVM
/// SP1 tiene el precompile de keccak256 acelerado por hardware
fn keccak256(data: &[u8]) -> [u8; 32] {
    // SP1 expone sha3/keccak via el precompile syscall
    // Usamos tiny-keccak en modo no_std
    // Nota: SP1 optimiza esto automaticamente al precompile de keccak256
    use sp1_zkvm::lib::keccak256 as sp1_keccak;
    sp1_keccak(data)
}
