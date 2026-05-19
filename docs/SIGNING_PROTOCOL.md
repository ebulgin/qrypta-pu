# Qrypta Signing Protocol

> Define el formato EXACTO con que el cliente debe firmar para que el verifier
> on-chain acepte el proof. Si el cliente firma con otro contexto / encoding,
> el ML-DSA verify dentro del zkVM falla y el proof NO se genera.

## Algoritmo

ML-DSA-44 (NIST FIPS 204) — variante Level 2 (128-bit post-quantum security).

## Parametros fijos (NO modificar sin rebuild de programVKey)

| Parametro | Valor | Razon |
|---|---|---|
| Variante | `ml_dsa_44` | Level 2 NIST. Balance security/size. |
| Context  | `b"QRYPTA-V1"` (9 bytes ASCII) | **Domain separation**. Evita replay de firmas hechas para otros sistemas que usen el mismo keypair con context = b"". |
| Pubkey size | 1312 bytes | FIPS 204 Tabla 1 |
| Signature size | 2420 bytes | FIPS 204 Tabla 1 |

## Como firmar (cliente off-chain)

### Rust (libcrux-ml-dsa >= 0.0.8)

```rust
use libcrux_ml_dsa::ml_dsa_44;

let (verification_key, signing_key) = ml_dsa_44::generate_key_pair(seed);
let context: &[u8] = b"QRYPTA-V1";
let signature = ml_dsa_44::sign(&signing_key, message, context, randomness)
    .expect("signing failed");
```

### Otros lenguajes (Python, TS, etc.)

Cualquier libreria FIPS 204 conformant. La unica condicion: pasar el context
EXACTAMENTE como los 9 bytes ASCII `Q-R-Y-P-T-A---V-1` (sin null terminator,
sin BOM, sin padding).

Si la libreria no soporta context customizado, NO es FIPS 204 compliant y no
funcionara — usar otra.

## Flujo end-to-end

```
[Cliente]
  1. Generar keypair ML-DSA-44 (libcrux).
  2. Sign(signing_key, message, context = "QRYPTA-V1") → signature (2420 bytes).
  3. POST {pubkey_hex, message_hex, signature_hex} a Qrypta prover HTTP API.

[Prover (off-chain)]
  4. Build SP1Stdin con (pubkey, message, signature).
  5. SP1 ejecuta program/src/main.rs que llama ml_dsa_44::verify con
     context = "QRYPTA-V1" hardcoded.
  6. Si verify pasa: commit hashes y SP1 genera proof.
  7. Si verify falla: panic, SP1 no genera proof, cliente recibe error.

[Cliente]
  8. Recibe proof + publicValues (64 bytes = pubkey_hash || message_hash).
  9. Llama QryptaPQCGateway.verify(publicValues, proof) en EVM.

[Gateway (on-chain)]
  10. ISP1Verifier.verifyProof revierte si invalido.
  11. Decode publicValues como (bytes32, bytes32) — ya son los hashes.
  12. Emit ProofAccepted, return (pubkeyHash, messageHash).
```

## Que el cliente NO debe hacer

- ❌ Firmar con `context = b""` o cualquier otro contexto. **Verify fallara.**
- ❌ Enviar signature mas o menos de 2420 bytes — el program asserta.
- ❌ Enviar pubkey mas o menos de 1312 bytes — el program asserta.
- ❌ Confiar en publicValues sin verificar el proof (publicValues solo son
     trustworthy si el proof verifico).

## Cambios futuros

Si en el futuro cambia el context (ej. `"QRYPTA-V2"` para una nueva version
del programa), el programVKey cambia, hay que redeployar el Gateway con el
nuevo vkey, y los clientes deben firmar con el nuevo context para que
las firmas viejas NO sean verificables por el Gateway nuevo (separacion
de versiones).
