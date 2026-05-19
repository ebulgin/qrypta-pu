# Qrypta PQC Gateway

> **Post-quantum signature verification on EVM chains using SP1 zkVM + ML-DSA-44 (FIPS 204)**

## What is this

Qrypta PQC Gateway verifies ML-DSA-44 (NIST FIPS 204, lattice-based post-quantum) digital signatures on-chain via zero-knowledge proofs. The system generates a compact Groth16 proof (260 bytes) that any EVM smart contract can verify.

### Architecture

```
ML-DSA-44 Signature → SP1 zkVM verification → Groth16 proof (260B) → EVM on-chain verify
```

The gateway is a **pure verifier** — it confirms that a post-quantum signature is valid without revealing the private key or the raw signature. The public key and message are committed as Keccak-256 hashes.

## Stack

| Layer | Technology | Version | Audit |
|---|---|---|---|
| **PQC Signature** | ML-DSA-44 (FIPS 204, lattice-based) | libcrux-ml-dsa 0.0.8 | NCC Group / Cryspen ✅ |
| **ZK Engine** | SP1 zkVM (RISC-V 32-bit) | v5.2.4 (Succinct Labs) | Veridise ✅ |
| **Proof System** | Groth16 (pairing-based SNARK) | — | Academic standard ✅ |
| **Blockchain** | EVM (tested on BNB Chain) | Solidity 0.8.20 | Internal audit ✅ |
| **Internal Hash** | Keccak-256 (tiny-keccak) | — | Ethereum standard ✅ |

## Project Structure

```
contracts/
  QryptaPQCGateway.sol          # Main gateway contract
  interfaces/ISP1Verifier.sol   # SP1 verifier interface
program/
  src/main.rs                   # zkVM program (RISC-V) — verifies ML-DSA-44
prover/
  src/                          # SP1 prover host
  tests/test_e2e.rs             # End-to-end test (mock + real Groth16)
scripts/
  deploy-gateway.mjs            # Deploy to EVM chain
  verify-onchain.mjs            # Verify proof on-chain
docs/
  ARCHITECTURE.md               # Technical architecture
  SIGNING_PROTOCOL.md           # Signing protocol spec
  AUDIT-READY-CHECKLIST.md      # Pre-audit checklist
```

## Quick Start

### Prerequisites

- [Rust](https://rustup.rs/) (stable)
- [SP1 toolchain](https://docs.succinct.xyz/getting-started/install.html): `curl -L https://sp1.succinct.xyz | bash && sp1up`
- [Node.js](https://nodejs.org/) >= 18
- Linux recommended (SP1 requires Linux or WSL2)

### 1. Build the zkVM program

```bash
cd program
cargo prove build
```

This produces the ELF binary at `program/elf/riscv32im-succinct-zkvm-elf` and prints the vKey.

### 2. Run E2E test (mock mode)

```bash
cd prover
SP1_PROVER=mock cargo test test_e2e -- --nocapture
```

### 3. Generate real Groth16 proof (CPU, ~40 min, needs ~14 GB RAM)

```bash
cd prover
cargo test test_groth16_real --release -- --nocapture
```

### 4. Deploy contract

```bash
cp .env.example .env
# Edit .env with your private key and vKey
npm install
npx hardhat compile
node scripts/deploy-gateway.mjs
```

### 5. Verify on-chain

```bash
node scripts/verify-onchain.mjs
```

## How it works

1. **Off-chain**: Generate ML-DSA-44 keypair (1,312 B pubkey) and sign a message (2,420 B signature)
2. **Off-chain**: SP1 zkVM executes signature verification inside an isolated RISC-V environment
3. **Off-chain**: SP1 generates a 260-byte Groth16 proof + 64 bytes of public values
4. **On-chain**: `gateway.verify(publicValues, proofBytes)` validates the proof via Succinct's SP1VerifierGroth16
5. **On-chain**: If valid, emits `ProofAccepted(caller, pubkeyHash, messageHash)`

### What's public? What's private?

| Data | Visibility |
|---|---|
| Private key | 🔒 Never leaves the signer |
| Signature (2,420 B) | 🔒 Witness inside zkVM — never on-chain |
| Public key | Committed as `keccak256(pubkey)` |
| Message | Committed as `keccak256(message)` |

> **Note**: If the message space is small, an observer could pre-image the hash. For messages with sufficient entropy, the hash is one-way.

## Security

### Replay Protection

This gateway is a **pure verifier** — it does NOT maintain a nullifier set. The same valid proof can be submitted multiple times. This is by design.

If your dApp needs one-shot authorization (mint, transfer, unlock):
- Embed a nonce, chainId, and/or timestamp in the signed message
- Track used nonces in YOUR contract
- Layer composition: verifier ≠ authorizer

### Audit Status

Internal audit completed (0 Critical, 0 High). See `docs/AUDIT-READY-CHECKLIST.md`.

## References

- [NIST FIPS 204 — ML-DSA](https://csrc.nist.gov/pubs/fips/204/final)
- [SP1 Documentation](https://docs.succinct.xyz/)
- [libcrux-ml-dsa](https://github.com/cryspen/libcrux)
- [SP1 NTT Gadget for Dilithium](https://medium.com/@phillyj1026/building-a-zero-knowledge-verifier-for-dilithium-signatures-ntt-gadget-implementation-in-sp1-6c50ab262836)
- [EIP-8051 — ML-DSA precompile](https://eips.ethereum.org/EIPS/eip-8051)

## License

MIT
