# Security Policy – EqualMint Protocol

This document describes the security model, assumptions, and design principles of the EqualMint protocol.

EqualMint is designed as a **coordination and verification protocol**, not a financial or peer-to-peer transaction system. Security is achieved through **minimal on-chain logic**, **explicit trust boundaries**, and **open-source transparency**.

---

## Security Goals

The primary security goals of EqualMint are:

- Deterministic and verifiable milestone state transitions
- Minimal on-chain attack surface
- No custody of funds
- No peer-to-peer (P2P) transactions
- Clear separation of on-chain and off-chain responsibilities
- Auditable coordination guarantees

---

## Non-Financial Design

EqualMint is **not a payment protocol**.

- No escrow or settlement logic
- No user-to-user (P2P) transfers
- No custody of assets
- No rewards, yield, or incentive mechanisms

By design, the protocol avoids common financial attack vectors present in DeFi systems.

---

## Token Usage Constraints (Mintyn)

Mintyn is a Solana-based utility token used **exclusively at the protocol layer**.

- Tokens are used only for milestone verification signaling
- Token transfers are **program-controlled**
- Tokens move only between EqualMint-owned program accounts
- Users never initiate or receive token transfers
- Tokens do not represent payments or incentives

Mintyn is not exposed as a user-facing asset.

---

## On-Chain Security Assumptions

EqualMint relies on Solana's guarantees:

- Deterministic program execution
- Account ownership and isolation
- Atomic transaction processing
- Finality of confirmed transactions

Solana programs are assumed to execute exactly as deployed, with no hidden state.

---

## Program Design Principles

EqualMint Solana programs follow these principles:

- Minimal instruction surface
- Explicit account validation
- Deterministic state transitions
- Idempotent milestone finalization
- No privileged backdoors or emergency controls

All critical state transitions are recorded on-chain and publicly auditable.

---

## Permission & Access Control

- Only authorized instructions may modify protocol state
- Program Derived Accounts (PDAs) enforce ownership boundaries
- Users cannot bypass protocol rules with custom instructions
- Token-related instructions are not exposed to end users

---

## Off-Chain Trust Model

Off-chain components (UI, APIs, indexers, validation workflows) are treated as **untrusted**.

- Off-chain systems may propose state changes
- Only on-chain logic finalizes milestone outcomes
- On-chain state is the single source of truth

Off-chain failures cannot compromise protocol correctness.

---

## Adversarial Assumptions

The protocol assumes:

- Adversarial behavior at the application layer
- Incomplete or malicious off-chain inputs
- Transaction reordering or delays

The protocol remains correct under these conditions.

---

## Failure & Abuse Prevention

EqualMint mitigates abuse through:

- Explicit milestone lifecycle constraints
- Prevention of double-finalization
- Rejection of invalid or inconsistent state transitions
- Minimal on-chain computation to reduce denial-of-service risk

---

## Upgrade & Governance Assumptions

- Program upgrades, if enabled, follow transparent versioning
- All upgrades are publicly documented
- State migrations are explicit and auditable
- No undisclosed administrative controls exist

---

## Audits & Review

- Core code is fully open source
- External review and community audits are encouraged
- Security issues can be independently reproduced
- Formal audits may be conducted as the protocol matures

---

## Reporting Security Issues

Please report security issues responsibly:

- Do not disclose issues publicly before coordination
- Contact maintainers or open a private issue
- Provide reproducible steps and relevant context

---

## Design Rationale

By avoiding custody, payments, and P2P transfers, EqualMint:

- Eliminates common DeFi attack vectors
- Reduces regulatory and compliance risk
- Improves safety for non-crypto users
- Focuses Solana usage on coordination, not financial exposure

This model aligns with Solana Foundation's emphasis on **practical, low-risk, developer-first infrastructure**.

---

## Disclaimer

EqualMint is provided on an **as-is** basis.

Users and integrators should perform their own review and risk assessment before deployment or integration.
