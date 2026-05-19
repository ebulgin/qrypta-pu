// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

/// @title ISP1Verifier
/// @notice Interface for SP1 verifier contracts (from succinctlabs/sp1-contracts).
/// @dev   Implementation address per chain published by Succinct Labs.
///        Source: https://github.com/succinctlabs/sp1-contracts
interface ISP1Verifier {
    /// @notice Verifies a SP1 zero-knowledge proof.
    /// @param programVKey Verification key of the program (32 bytes).
    /// @param publicValues Values committed by the program via sp1_zkvm::io::commit.
    /// @param proofBytes The SP1 proof bytes.
    /// @dev Reverts if the proof is invalid. View function (gas-free if called off-chain).
    function verifyProof(
        bytes32 programVKey,
        bytes calldata publicValues,
        bytes calldata proofBytes
    ) external view;
}
