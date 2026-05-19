// deploy-gateway.mjs — Deploy QryptaPQCGateway a BNB Chain (BSC)
// Uso: node scripts/deploy-gateway.mjs
//
// Requiere en .env:
//   DEPLOY_PRIVATE_KEY=0x...
//   QRYPTA_VKEY=0x001281b66579350440a0349eb5add614fcb57818cb5678a4ac17f49e420d6e03

import { ethers } from "ethers";
import { readFileSync, writeFileSync } from "fs";

// ─── Config BNB Chain ─────────────────────────────────────────────────────────
// SP1 Verifier Gateway Groth16 en BNB Chain (Chain ID 56)
// Fuente: https://github.com/succinctlabs/sp1-contracts/blob/main/contracts/deployments/56.json
const SP1_VERIFIER_BNB   = "0x940467b232cAD6A44FF36F2FBBe98CBd6509EFf2";  // Groth16 gateway
const SP1_VERIFIER_PLONK = "0xfff6601146031815a84890aCBf0d926609a40249"; // Plonk gateway (alternativa)

// vKey generado del ELF 32-bit compilado con SP1 v5.2.4
const VKEY = process.env.QRYPTA_VKEY || "0x001281b66579350440a0349eb5add614fcb57818cb5678a4ac17f49e420d6e03";

// BNB Chain RPC (publico y confiable)
const RPC   = "https://bsc-dataseed1.binance.org/";
const PK    = process.env.DEPLOY_PRIVATE_KEY;
// ⚠️  NUNCA hardcodear private keys. Usar siempre variable de entorno:
//    $env:DEPLOY_PRIVATE_KEY = "0x..." (PowerShell)
//    export DEPLOY_PRIVATE_KEY="0x..." (bash)

// Usar Groth16 gateway (mas barato en gas que Plonk)
const SP1_VERIFIER = SP1_VERIFIER_BNB;

// ─── Cargar artifact compilado ────────────────────────────────────────────────
const artifact = JSON.parse(readFileSync("artifacts/contracts/QryptaPQCGateway.sol/QryptaPQCGateway.json", "utf8"));
const ABI      = artifact.abi;
const BYTECODE = artifact.bytecode;

// ─── Deploy ───────────────────────────────────────────────────────────────────
async function main() {
  if (!PK) {
    console.error("ERROR: DEPLOY_PRIVATE_KEY no configurada");
    console.error("  PowerShell: $env:DEPLOY_PRIVATE_KEY = '0x<tu_pk_aqui>'");
    process.exit(1);
  }

  const provider = new ethers.JsonRpcProvider(RPC);
  const wallet   = new ethers.Wallet(PK, provider);

  const network = await provider.getNetwork();
  const balance = await provider.getBalance(wallet.address);

  console.log("=== QRYPTA PQC GATEWAY — DEPLOY BNB CHAIN ===");
  console.log(`Network:  BNB Chain (chainId: ${network.chainId})`);
  console.log(`Deployer: ${wallet.address}`);
  console.log(`Balance:  ${ethers.formatEther(balance)} BNB`);
  console.log(`VKey:     ${VKEY}`);
  console.log(`SP1 Ver (Groth16): ${SP1_VERIFIER}`);
  console.log("");

  if (balance === 0n) {
    console.error("ERROR: Wallet sin BNB. Necesitas ~0.01 BNB para el gas.");
    process.exit(1);
  }

  console.log("Desplegando contrato...");
  const factory = new ethers.ContractFactory(ABI, BYTECODE, wallet);
  const gateway = await factory.deploy(
    SP1_VERIFIER,
    VKEY,
    wallet.address,
    { gasLimit: 800_000 }
  );

  console.log(`Tx hash: ${gateway.deploymentTransaction().hash}`);
  console.log("Esperando confirmacion...");
  await gateway.waitForDeployment();

  const address = await gateway.getAddress();

  // Post-deploy verification
  const version = await gateway.version();
  const vkOnChain = await gateway.qryptaProgramVKey();
  const paused = await gateway.paused();

  console.log("");
  console.log("=== DEPLOY EXITOSO ===");
  console.log(`Contrato: ${address}`);
  console.log(`BscScan:  https://bscscan.com/address/${address}`);
  console.log(`Version:  ${version}`);
  console.log(`vKey on-chain: ${vkOnChain}`);
  console.log(`Paused: ${paused}`);
  console.log("");

  const info = {
    network: "bsc",
    chainId: network.chainId.toString(),
    address,
    txHash: gateway.deploymentTransaction().hash,
    sp1Verifier: SP1_VERIFIER,
    qryptaVKey: VKEY,
    vKeyOnChain: vkOnChain,
    owner: wallet.address,
    deployedAt: new Date().toISOString(),
    bscscan: `https://bscscan.com/address/${address}`
  };

  writeFileSync("deploy-info.json", JSON.stringify(info, null, 2));
  console.log("Deploy info → deploy-info.json");
  console.log("");
  console.log("Proximos pasos:");
  console.log("  1. Verificar contrato en BscScan");
  console.log("  2. Generar proof Groth16 real: SP1_PROVER=network cargo test");
  console.log("  3. Llamar gateway.verify(publicValues, proofBytes) desde tu dApp");
}

main().catch(e => {
  console.error("Deploy FAILED:", e.message);
  process.exit(1);
});
