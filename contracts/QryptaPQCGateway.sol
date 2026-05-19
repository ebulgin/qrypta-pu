// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import { ISP1Verifier } from "./interfaces/ISP1Verifier.sol";

/// @title QryptaPQCGateway
/// @notice Post-quantum signature verification gateway for ML-DSA-44 using SP1 zkVM.
/// @dev   Unlike the v0 fake gateway, this contract REALLY calls the SP1 verifier
///        and reverts if the proof is invalid.
contract QryptaPQCGateway {
    /// @notice SP1 verifier contract (deployed by Succinct Labs per chain).
    /// @dev    Sepolia / Mainnet addresses: see https://docs.succinct.xyz/onchain-verification/contract-addresses.html
    ISP1Verifier public immutable sp1Verifier;

    /// @notice Verification key of the Qrypta SP1 program. Set at deploy, frozen.
    /// @dev    Cambiar este vkey rompe verificaciones existentes — NUNCA hacerlo mutable.
    bytes32 public immutable qryptaProgramVKey;

    /// @notice Address allowed to pause the gateway in emergencies.
    /// @dev    En produccion debe ser un multisig (Safe / 3-of-5), nunca un EOA.
    address public owner;

    /// @notice Pause flag for emergency stop.
    bool public paused;

    event ProofAccepted(address indexed caller, bytes32 indexed pubkeyHash, bytes32 indexed messageHash);
    event Paused(bool isPaused);
    event OwnerChanged(address indexed previousOwner, address indexed newOwner);

    error NotOwner();
    error IsPaused();
    error ZeroAddress();
    error ZeroVKey();
    error MalformedPublicValues();

    modifier onlyOwner() {
        if (msg.sender != owner) revert NotOwner();
        _;
    }

    modifier whenNotPaused() {
        if (paused) revert IsPaused();
        _;
    }

    constructor(address _sp1Verifier, bytes32 _qryptaProgramVKey, address _owner) {
        if (_sp1Verifier == address(0)) revert ZeroAddress();
        if (_qryptaProgramVKey == bytes32(0)) revert ZeroVKey();
        if (_owner == address(0)) revert ZeroAddress();
        sp1Verifier = ISP1Verifier(_sp1Verifier);
        qryptaProgramVKey = _qryptaProgramVKey;
        owner = _owner;
    }

    /// @notice Verifies a ML-DSA-44 signature via SP1 proof.
    /// @param publicValues Raw concatenation: pubkeyHash[0..32] || messageHash[32..64].
    ///                     Committed by SP1 program via two `commit_slice` calls.
    /// @param proofBytes   SP1 proof bytes.
    /// @return pubkeyHash  keccak256 of the verified pubkey (already computed inside zkVM).
    /// @return messageHash keccak256 of the verified message (already computed inside zkVM).
    /// @dev Reverts via sp1Verifier.verifyProof if the proof is invalid.
    ///      The caller can therefore trust that (pubkeyHash, messageHash) corresponds
    ///      to a valid ML-DSA-44 signature, with post-quantum security.
    ///
    /// @dev IMPORTANT: REPLAY PROTECTION IS NOT PROVIDED BY THIS GATEWAY.
    ///      The same valid (publicValues, proofBytes) pair can be submitted multiple times
    ///      and will always succeed. This is by design — the gateway is a PURE VERIFIER.
    ///      If your dApp needs one-shot authorization (mint, transfer, unlock), embed a
    ///      nonce, chainId, and/or timestamp in the signed message, and track used nonces
    ///      in YOUR contract. Layer composition: verifier ≠ authorizer.
    ///      See: https://github.com/qrypta/pqc-gateway for integration patterns.
    function verify(
        bytes calldata publicValues,
        bytes calldata proofBytes
    ) external whenNotPaused returns (bytes32 pubkeyHash, bytes32 messageHash) {
        // 1. Verify the SP1 proof. Reverts here if invalid — no fake path.
        sp1Verifier.verifyProof(qryptaProgramVKey, publicValues, proofBytes);

        // 2. Decode public values. SP1 program commits two `bytes32` (hashes) via
        //    `commit_slice(&pubkey_hash)` + `commit_slice(&message_hash)`, producing
        //    a 64-byte raw concatenation. No abi.decode needed — direct slice cast.
        (pubkeyHash, messageHash) = _decodePublicValues(publicValues);

        emit ProofAccepted(msg.sender, pubkeyHash, messageHash);
    }

    /// @dev Decode the 64-byte public values committed by the SP1 program.
    ///      Layout: [0..32] = keccak256(pubkey), [32..64] = keccak256(message).
    ///      MUST stay in sync with program/src/main.rs sp1_zkvm::io::commit_slice calls.
    function _decodePublicValues(bytes calldata publicValues)
        internal
        pure
        returns (bytes32 pubkeyHash, bytes32 messageHash)
    {
        if (publicValues.length != 64) revert MalformedPublicValues();
        pubkeyHash = bytes32(publicValues[0:32]);
        messageHash = bytes32(publicValues[32:64]);
    }

    /// @notice Pauses verifications. EMERGENCY ONLY. In prod should require timelock.
    function setPaused(bool _paused) external onlyOwner {
        paused = _paused;
        emit Paused(_paused);
    }

    /// @notice Transfers ownership. Owner debe ser multisig en prod.
    function transferOwnership(address newOwner) external onlyOwner {
        if (newOwner == address(0)) revert ZeroAddress();
        emit OwnerChanged(owner, newOwner);
        owner = newOwner;
    }

    /// @notice Version string for off-chain identification.
    function version() external pure returns (string memory) {
        return "QryptaPQCGateway/v1.0.1 | SP1 zkVM | ML-DSA-44 (FIPS 204)";
    }
}

