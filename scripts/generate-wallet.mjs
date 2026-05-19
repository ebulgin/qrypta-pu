// generate-wallet.mjs — genera wallet Ethereum para deploy
import { ethers } from "ethers";

const wallet = ethers.Wallet.createRandom();
console.log("=== QRYPTA DEPLOY WALLET ===");
console.log(`Address:     ${wallet.address}`);
console.log(`Private Key: ${wallet.privateKey}`);
console.log(`Mnemonic:    ${wallet.mnemonic.phrase}`);
console.log("");
console.log("Fondear con Sepolia ETH:");
console.log(`  https://sepoliafaucet.com/ → ${wallet.address}`);
console.log(`  https://faucets.chain.link/sepolia → ${wallet.address}`);
console.log(`  https://www.alchemy.com/faucets/ethereum-sepolia → ${wallet.address}`);
