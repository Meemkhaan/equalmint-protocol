# EqualMint Protocol – Architecture

This document describes the technical architecture of the EqualMint protocol and its design rationale.

EqualMint is built as a **coordination and verification protocol**, not a financial or peer-to-peer transaction system. The architecture intentionally minimizes on-chain logic and uses Solana only where decentralization provides clear value.

---

## Design Principles

EqualMint follows these core principles:

- **Non-P2P, non-payment design**
- **Protocol-level token usage only**
- **Minimal on-chain attack surface**
- **Clear separation of on-chain and off-chain responsibilities**
- **Developer-first, open-source infrastructure**
- **Public-good orientation**

---

## High-Level Architecture

EqualMint consists of three main layers:

1. **Solana On-Chain Programs**
2. **Off-Chain Coordination Layer**
3. **Developer Tooling & Integrations**

Solana acts as the **source of truth for milestone state**, while off-chain systems handle computation, UX, and coordination.

---

## On-Chain Layer (Solana Programs)

The on-chain layer is responsible only for **coordination state and verification finality**.

### Responsibilities
- Register milestone records
- Enforce deterministic milestone lifecycle transitions
- Finalize milestone verification
- Emit auditable on-chain events

### Explicit Non-Responsibilities
- No payments
- No escrow
- No user-to-user (P2P) transfers
- No custody of funds
- No reward distribution

### Core Accounts
- **MilestoneAccount (PDA)** – stores milestone state and lifecycle
- **VerificationAccount (PDA)** – records verification outcomes
- **ProtocolTokenVault (PDA)** – internal token signaling only

On-chain programs are intentionally small and deterministic to reduce risk and cost.

---

## Milestone Lifecycle

Each milestone follows a strict lifecycle:

1. **Registered**
2. **UnderReview**
3. **Verified**
4. **Finalized**

Rules:
- States cannot be skipped
- Finalization is idempotent
- Invalid transitions are rejected at the program level
- All transitions are recorded on-chain

---

## Token Usage Model (Mintyn)

Mintyn is a **Solana-based utility token** used **only at the protocol level**.

### Constraints
- Tokens are transferred only between EqualMint program-controlled accounts
- No user wallets receive or send tokens
- Tokens do not represent payments, rewards, or incentives
- Token transfers act as **verifiable on-chain signals**, not value exchange

This design ensures the protocol remains **non-financial and low risk**.

---

## Off-Chain Layer

Off-chain components are used for coordination and usability but are treated as **untrusted inputs**.

### Responsibilities
- Milestone proposal workflows
- Verification coordination logic
- Indexing and analytics
- User interfaces

### Trust Model
- Off-chain systems may propose state changes
- Only on-chain logic finalizes outcomes
- On-chain state is the single source of truth

Off-chain failures cannot compromise protocol correctness.

---

## Developer Tooling Layer

EqualMint is designed as **developer-first infrastructure**.

### Tooling Includes
- Open-source SDKs (JavaScript / Python)
- Public APIs for milestone interaction
- Reference implementations and examples
- Clear documentation and onboarding guides

Developers can integrate EqualMint into:
- DAOs
- Grant programs
- Startup tooling
- Ecosystem coordination platforms

---

## Security & Risk Minimization

Security is achieved through:
- Minimal on-chain logic
- No financial primitives
- Explicit trust boundaries
- Deterministic program execution
- Open-source transparency

See `security/SECURITY.md` for full security assumptions.

---

## Upgrade & Maintenance Strategy

- Protocol changes follow semantic versioning
- Upgrades are documented and auditable
- No hidden administrative controls
- Long-term maintenance prioritized over rapid iteration

---

## Architectural Rationale

By separating coordination from payments and restricting token usage to protocol signaling, EqualMint:
- Avoids common DeFi attack vectors
- Reduces regulatory and compliance complexity
- Improves adoption by non-crypto-native users
- Aligns with Solana Foundation's public-goods vision

---

## Summary

EqualMint's architecture prioritizes **safety, clarity, and composability**.  
Solana is used deliberately as a **coordination and verification layer**, enabling transparent, auditable milestone workflows without introducing unnecessary financial risk.
