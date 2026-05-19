use sp1_sdk::{ProverClient, Prover, HashableKey};
const ELF: &[u8] = include_bytes!("../../../program/elf/riscv32im-succinct-zkvm-elf");

fn main() {
    let prover = ProverClient::builder().mock().build();
    let (_, vk) = prover.setup(ELF);
    // bytes32() = String hex "0x..." del vKey para Solidity bytes32
    // bytes32_raw() = [u8; 32] raw
    let vkey_hex = vk.bytes32();
    let vkey_raw = vk.bytes32_raw();
    println!("VKEY:{}", vkey_hex);
    println!("VKEY_RAW:0x{}", hex::encode(vkey_raw));
}
