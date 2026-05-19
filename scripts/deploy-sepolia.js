// deploy-sepolia.js — Deploy QryptaPQCGateway a Ethereum Sepolia
//
// Prerequisitos:
//   1. ELF generado en program/elf/
//   2. Proof generado con SP1_PROVER=network (da el vKey real)
//   3. npm install ethers
//
// SP1 Verifier en Sepolia (Succinct Labs, auditado por Veridise):
//   https://docs.succinct.xyz/onchain-verification/contract-addresses.html
//   Sepolia: 0x3B6041173B80E77f038f3F2C0f9744f04837185E

const { ethers } = require("ethers");
const fs = require("fs");

// ─── Configuracion ────────────────────────────────────────────────────────────

// SP1 Verifier deployado por Succinct en Sepolia
const SP1_VERIFIER_SEPOLIA = "0x3B6041173B80E77f038f3F2C0f9744f04837185E";

// Obtener el vKey despues de generar el primer proof real:
//   const (pk, vk) = client.setup(ELF);
//   println!("vKey: 0x{}", hex::encode(vk.bytes32()));
// REEMPLAZAR CON EL VKEY REAL ANTES DE DEPLOY:
const QRYPTA_VKEY = process.env.QRYPTA_VKEY || "0x" + "0".repeat(64); // placeholder

// RPC Sepolia (usa Alchemy del vault)
const RPC_URL = `https://eth-sepolia.g.alchemy.com/v2/MHNfdpVp35gLN6-63Myjk7t7C9sTTYaa`;

// Private key del Director (usar una wallet de deploy, no la principal)
const PRIVATE_KEY = process.env.DEPLOY_PRIVATE_KEY;

// ─── ABI del gateway ─────────────────────────────────────────────────────────

const GATEWAY_ABI = [
  "constructor(address _sp1Verifier, bytes32 _qryptaProgramVKey, address _owner)",
  "function verify(bytes calldata publicValues, bytes calldata proofBytes) external returns (bytes32, bytes32)",
  "function version() external pure returns (string memory)",
  "function paused() external view returns (bool)",
  "function qryptaProgramVKey() external view returns (bytes32)",
  "event ProofAccepted(address indexed caller, bytes32 indexed pubkeyHash, bytes32 indexed messageHash)"
];

// Bytecode se obtiene compilando el contrato con hardhat/foundry
// Por ahora placeholder — reemplazar con el bytecode compilado
const GATEWAY_BYTECODE = process.env.GATEWAY_BYTECODE || "0x";

// ─── Deploy ───────────────────────────────────────────────────────────────────

async function main() {
  if (!PRIVATE_KEY) {
    console.error("ERROR: Set DEPLOY_PRIVATE_KEY env var");
    process.exit(1);
  }
  if (QRYPTA_VKEY === "0x" + "0".repeat(64)) {
    console.error("ERROR: Set QRYPTA_VKEY env var con el vKey real del SP1 program");
    console.error("Generar con: cargo run --bin qrypta-prover -- --print-vkey");
    process.exit(1);
  }

  const provider = new ethers.JsonRpcProvider(RPC_URL);
  const wallet   = new ethers.Wallet(PRIVATE_KEY, provider);
  
  const network = await provider.getNetwork();
  const balance = await provider.getBalance(wallet.address);
  
  console.log(`Network: ${network.name} (chainId: ${network.chainId})`);
  console.log(`Deployer: ${wallet.address}`);
  console.log(`Balance: ${ethers.formatEther(balance)} ETH`);
  
  if (balance === 0n) {
    console.error("ERROR: No ETH en la wallet de deploy");
    console.error("Fondear via faucet: https://sepoliafaucet.com/");
    process.exit(1);
  }
  
  console.log("\nDesplegando QryptaPQCGateway...");
  console.log(`  SP1Verifier: ${SP1_VERIFIER_SEPOLIA}`);
  console.log(`  VKey:        ${QRYPTA_VKEY}`);
  console.log(`  Owner:       ${wallet.address}`);
  
  const factory = new ethers.ContractFactory(GATEWAY_ABI, GATEWAY_BYTECODE, wallet);
  const gateway = await factory.deploy(
    SP1_VERIFIER_SEPOLIA,
    QRYPTA_VKEY,
    wallet.address
  );
  
  await gateway.waitForDeployment();
  const address = await gateway.getAddress();
  
  console.log(`\n✅ QryptaPQCGateway desplegado en: ${address}`);
  console.log(`   Sepolia Etherscan: https://sepolia.etherscan.io/address/${address}`);
  
  // Verificar que funciona
  const version = await gateway.version();
  const vkey = await gateway.qryptaProgramVKey();
  
  console.log(`\nVerificacion post-deploy:`);
  console.log(`  version: ${version}`);
  console.log(`  vKey en contrato: ${vkey}`);
  console.log(`  paused: ${await gateway.paused()}`);
  
  // Guardar info del deploy
  const deployInfo = {
    network: "sepolia",
    chainId: network.chainId.toString(),
    address,
    sp1Verifier: SP1_VERIFIER_SEPOLIA,
    qryptaVKey: QRYPTA_VKEY,
    owner: wallet.address,
    deployedAt: new Date().toISOString(),
    etherscan: `https://sepolia.etherscan.io/address/${address}`
  };
  
  fs.writeFileSync("deploy-info.json", JSON.stringify(deployInfo, null, 2));
  console.log("\nDeploy info guardado en: deploy-info.json");
}

main().catch(e => {
  console.error("Deploy FAILED:", e.message);
  process.exit(1);
});
