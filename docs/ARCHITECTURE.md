# Arquitectura Qrypta PQC v1

## Decision: SP1 zkVM vs Binius custom

| Criterio | Binius custom (v0) | SP1 zkVM (v1) |
|---|---|---|
| Codigo de cripto a escribir | ~5,000 lineas Solidity + Rust nuevas | ~200 lineas (programa zkVM) |
| Operaciones GF(2^128) | Implementadas a mano, con bugs | No hace falta — SP1 abstrae |
| NTT de Dilithium | Implementar como constraints | SP1 NTT Gadget nativo |
| Trace SHAKE256 | Implementar como constraints | SP1 ejecuta SHAKE256 normal en RISC-V |
| Auditabilidad | Codigo nuevo no auditado | SP1 ya auditado por Succinct + comunidad |
| Tamano proof | 33-50 KB con bugs | 260 bytes (caso publicado) |
| Tiempo de generacion | Desconocido (nunca produjo un proof real) | ~22 segundos (caso publicado) |
| Tiempo a MVP funcional | 4-6 meses con equipo ZK senior | 1-2 semanas con SP1 SDK |
| Coste de auditoria externa | $80-200K (codigo cripto nuevo) | $30-80K (logica de aplicacion, no cripto) |

## Flujo end-to-end

```
1. Cliente firma con ML-DSA-44 (libcrux-ml-dsa o fips204) off-chain.
   Output: signature (~2420 bytes para ML-DSA-44).

2. Cliente envia (pubkey, message, signature) a nuestro HTTP API.

3. HTTP API (prover/src/main.rs):
   - Construye SP1Stdin con esos 3 valores.
   - Llama sp1_sdk::ProverClient::prove() pasando el SP1 program.

4. SP1 program (sp1-program/src/main.rs):
   - Lee (pubkey, message, signature) del Stdin.
   - Llama ml_dsa::verify(pubkey, message, signature).
   - Si pasa, commit los public values: (pubkey_hash, message_hash).
   - Si falla, panic (proof no se genera).

5. SP1 prover devuelve un SP1Proof (~260 bytes en compressed mode,
   o ~1-3 KB en EVM-friendly mode).

6. Cliente envia el proof a EVM (Sepolia primero, mainnet despues):
   QryptaPQCGateway.verify(proof, publicValues)
     -> ISP1Verifier(sp1Verifier).verifyProof(programVKey, publicValues, proof)
     -> revert si invalido, return true si valido.

7. dApp consumer puede ahora confiar que esa pubkey firmo ese mensaje,
   con seguridad post-cuantica (ML-DSA-44, NIST FIPS 204).
```

## Donde vive cada cosa

```
qrypta-zk-v1/
├── README.md                       # Plan honesto, sin overclaims
├── contracts/
│   ├── QryptaPQCGateway.sol        # Wrapper de ISP1Verifier
│   └── interfaces/ISP1Verifier.sol # Interface oficial Succinct (tomar de github.com/succinctlabs/sp1-contracts)
├── prover/
│   ├── Cargo.toml                  # Workspace: prover + sp1-program
│   ├── src/
│   │   └── main.rs                 # HTTP API Axum
│   └── sp1-program/
│       ├── Cargo.toml              # no_std, target zkVM
│       └── src/
│           └── main.rs             # Programa que SP1 ejecuta
├── scripts/
│   └── deploy.js                   # Hardhat deploy a Sepolia
├── test/
│   ├── E2E.test.js                 # Firma real -> proof -> verify on-chain
│   └── README.md                   # Como correr tests reales (NO trivias de XOR)
└── docs/
    ├── ARCHITECTURE.md             # Este archivo
    └── AUDIT-READY-CHECKLIST.md    # Que entregar al auditor cuando este listo
```

## Trade-offs concientes

**Lo que perdemos vs v0 (Binius custom):**

- Diferenciacion tecnica: "primer Binius en EVM" deja de ser nuestro pitch.
- Dependencia de Succinct Labs (third party). Mitigacion: SP1 es open source
  Apache-2.0, podemos forkearlo si Succinct desaparece.

**Lo que ganamos:**

- Tiempo a mercado: semanas vs meses.
- Riesgo cripto: orden de magnitud menor (no escribimos cripto nueva).
- Costo de audit: orden de magnitud menor.
- Composabilidad: cualquier programa Rust se puede probar (no solo ML-DSA).
- Posicionamiento EIP-8051: cuando el precompile se acepte, somos el primer
  gateway que ya funcionaba y migra suavemente.

## Migracion futura a EIP-8051 precompile

Si EIP-8051 (Dubois & Masson) se acepta como precompile nativo en mainnet:

1. `QryptaPQCGateway` agrega una funcion `verifyNative` que llama al
   precompile en address `0x...` (TBD por el EIP).
2. Frontend / SDK detecta si la chain tiene el precompile activo.
3. Si si: usa `verifyNative` (gas <100K).
4. Si no: usa `verifyViaSP1` (gas ~300-500K para verificar proof SP1).
5. Eventualmente se deprecan el SP1 path en chains que tengan el precompile.

Diseno del Gateway debe soportar este dual-path desde el dia 1.
