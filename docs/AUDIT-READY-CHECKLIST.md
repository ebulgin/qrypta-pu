# Audit-Ready Checklist — Qrypta PQC v1

> Esta lista define el "minimum bar" antes de enviar el sistema a una
> auditoria externa pagada. Hasta no cumplir el 100%, NO mandar a audit.

## Bloque 1 — Funcionalidad real (NO marketing)

- [ ] El programa SP1 verifica una firma ML-DSA-44 REAL generada con
      `libcrux-ml-dsa` o `fips204` (no demo witness sintetico).
- [ ] El prover HTTP genera un proof real sobre esa firma en menos de 60
      segundos.
- [ ] El proof se serializa correctamente para EVM (`SP1_PLONK` o `SP1_GROTH16` mode).
- [ ] El `QryptaPQCGateway.verifyProof` llama efectivamente a
      `ISP1Verifier.verifyProof` (NO simula, NO devuelve siempre true).
- [ ] Tests unitarios cubren cada funcion del Gateway con calls reales al
      verifier (no JS XOR placebo).
- [ ] Tests E2E corren: generar pubkey/firma libcrux -> proof SP1 -> verify
      on Sepolia con tx real -> recibir `true`.

## Bloque 2 — Honestidad documental

- [ ] README sin claims de "funcional" hasta cumplir Bloque 1 entero.
- [ ] No hay badges falsos ("Tests N/N passing" debe reflejar tests reales).
- [ ] El gas reportado proviene de mediciones reales en Sepolia, no
      estimaciones del comentario del codigo.
- [ ] El proof size reportado se mide despues de generar un proof real con
      `proof.bytes().len()`.

## Bloque 3 — Seguridad de la integracion

- [ ] La pubkey ML-DSA se commit en `public_values` del SP1 program (no se
      pasa como hint trustfully).
- [ ] El hash del mensaje se commit en `public_values`.
- [ ] El Gateway verifica `programVKey` contra una constante hardcoded (no
      acepta cualquier programa).
- [ ] El registry de pubkeys del v0 se elimina o re-disena (era un fake
      verifier). Si se mantiene, debe servir solo de allowlist, no de
      sustituto del verifier.
- [ ] No hay `owner-only` que pueda saltar el verifier (no backdoor).
- [ ] Reentrancy guard en `verify` (aunque el verifier es pure).
- [ ] Pausable de emergencia con timelock (no inmediato).

## Bloque 4 — Operacional

- [ ] El prover Rust compila en release con `--release` sin warnings.
- [ ] El programa SP1 compila para target zkVM (`riscv32im-succinct-zkvm-elf`).
- [ ] CI corre tests E2E en cada commit (o al menos en cada PR).
- [ ] Logs en HTTP API no leakean secretos (pubkey OK, signature OK, NUNCA
      private key — pero el prover no deberia recibir private key, solo la firma).
- [ ] Telemetria minima: `total_proofs_generated`, `total_proofs_verified`,
      `errors_by_type`.

## Bloque 5 — Auditoras candidatas

Cuando Bloque 1-4 cumplido, pedir presupuesto a (orden ascendente de costo):

1. **Hacken** — $20-50K, experiencia EVM, menos experiencia zkVM.
2. **Halborn** — $30-80K, buena en EVM, han tocado ZK.
3. **Zellic** — $40-100K, fuertes en ZK/zkVM.
4. **OpenZeppelin** — $50-150K, gold standard EVM, ZK experience media.
5. **Trail of Bits** — $80-200K, top en cripto/ZK. Si presupuesto lo permite.

Para Qrypta v1 recomendado: **Zellic** o **Halborn** (mejor relacion
costo/expertise en zkVM-based systems).

## Bloque 6 — Pre-mainnet (despues de audit)

- [ ] Fix de TODOS los findings High/Critical del auditor.
- [ ] Fix o documentacion explicita de Medium findings.
- [ ] Re-audit verifying-only (~30% del costo) si hay cambios mayores.
- [ ] Bug bounty pre-mainnet (Immunefi, $10-50K seed pool).
- [ ] Deploy a Sepolia por minimo 30 dias con uso real (test) antes de
      mainnet.
- [ ] Multi-sig (3-of-5) para `owner` del Gateway, no EOA.
- [ ] Plan de incident response documentado.

## Anti-checklist (cosas que NO HACER NUNCA)

- ❌ Decir "auditado" antes de tener el reporte firmado.
- ❌ Distribuir un ZIP con README declarando "funcional" si Bloque 1 no
     esta cumplido.
- ❌ Subir el proof a un servicio de pastebin (`pastebin.com`, `gist`) — el
     proof contiene public values que pueden no ser publicos en el contexto.
- ❌ Compartir el `programVKey` antes de freezarlo y deployarlo (cambiar el
     vkey post-deploy rompe verificaciones existentes).
- ❌ Negociar audit price diciendo "es Binius custom" cuando es SP1 wrapper
     — auditores cobran segun complejidad real.
