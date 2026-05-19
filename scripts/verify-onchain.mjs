// verify-onchain.mjs — Llama gateway.verify() en BNB Chain con el proof Groth16 real
// Uso: node scripts/verify-onchain.mjs
import { ethers } from "ethers";
import fs from "fs";
import { fileURLToPath } from "url";
import path from "path";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.resolve(__dirname, "..");

// === CONFIG ===
const BSC_RPC  = "https://bsc-dataseed1.binance.org";
const GATEWAY  = "0x_YOUR_GATEWAY_ADDRESS";
const PK       = process.env.DEPLOY_PRIVATE_KEY;

if (!PK) {
    console.error("❌ DEPLOY_PRIVATE_KEY no definida.");
    console.error("   PowerShell: $env:DEPLOY_PRIVATE_KEY = '0x...'");
    console.error("   bash:       export DEPLOY_PRIVATE_KEY='0x...'");
    process.exit(1);
}

// === LOAD PROOF ===
const proofPath = path.join(ROOT, "groth16_proof.json");
if (!fs.existsSync(proofPath)) {
    console.error("❌ groth16_proof.json no encontrado en", proofPath);
    console.error("   Primero bájalo del VPS:");
    console.error("   scp -pw 'XXX' user@your-vps:/path/to/groth16_proof.json " + proofPath);
    process.exit(1);
}

const proof = JSON.parse(fs.readFileSync(proofPath, "utf8"));
console.log("📄 Proof cargado:");
console.log("   pubkeyHash:", proof.pubkeyHash);
console.log("   msgHash:   ", proof.msgHash);
console.log("   vKey:      ", proof.vKey);
console.log("   proof bytes:", proof.proofBytes.length / 2 - 1, "bytes");

// === ABI mínimo del gateway ===
const ABI = [
    "function verify(bytes calldata publicValues, bytes calldata proofBytes) external returns (bytes32 pubkeyHash, bytes32 messageHash)",
    "function owner() external view returns (address)",
    "function qryptaProgramVKey() external view returns (bytes32)",
    "function paused() external view returns (bool)",
    "event ProofAccepted(address indexed caller, bytes32 indexed pubkeyHash, bytes32 indexed messageHash)"
];

async function main() {
    const provider = new ethers.JsonRpcProvider(BSC_RPC);
    const wallet   = new ethers.Wallet(PK, provider);
    const gateway  = new ethers.Contract(GATEWAY, ABI, wallet);

    // Verificar setup
    const network = await provider.getNetwork();
    console.log(`\n🔗 Red: ${network.name} (chainId: ${network.chainId})`);
    console.log(`👤 Wallet: ${wallet.address}`);

    const balance = await provider.getBalance(wallet.address);
    console.log(`💰 Balance: ${ethers.formatEther(balance)} BNB`);

    const onChainVKey = await gateway.qryptaProgramVKey();
    console.log(`🔑 vKey on-chain: ${onChainVKey}`);
    console.log(`🔑 vKey del proof: ${proof.vKey}`);

    if (onChainVKey.toLowerCase() !== proof.vKey.toLowerCase()) {
        console.error("❌ vKey MISMATCH — el proof fue generado con un ELF diferente al registrado on-chain");
        process.exit(1);
    }
    console.log("✅ vKey MATCH");

    // === VERIFICAR (view call — NO gasta gas) ===
    console.log("\n🔄 Llamando gateway.verify()...");
    try {
        const result = await gateway.verify(proof.publicValues, proof.proofBytes);
        console.log("\n========================================");
        console.log("🏆 VERIFICACIÓN ON-CHAIN EXITOSA");
        console.log("========================================");
        console.log("   pubkeyHash:", result.pubkeyHash);
        console.log("   messageHash:", result.messageHash);
        console.log("   Contrato:", GATEWAY);
        console.log("   Red: BNB Chain Mainnet");
        console.log("========================================");

        // Guardar resultado
        const resultFile = path.join(ROOT, "verification-result.json");
        fs.writeFileSync(resultFile, JSON.stringify({
            verified: true,
            pubkeyHash: result.pubkeyHash,
            messageHash: result.messageHash,
            contract: GATEWAY,
            network: "bsc",
            chainId: Number(network.chainId),
            timestamp: new Date().toISOString(),
            proofFile: "groth16_proof.json"
        }, null, 2));
        console.log(`\n📁 Resultado guardado: ${resultFile}`);

    } catch (err) {
        console.error("\n❌ VERIFICACIÓN FALLÓ:");
        console.error("   Reason:", err.reason || err.message);
        if (err.data) console.error("   Data:", err.data);
        process.exit(1);
    }
}

main().catch(err => {
    console.error("Fatal:", err);
    process.exit(1);
});


