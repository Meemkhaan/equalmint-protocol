# EqualMint Protocol

Open-source, Solana-based milestone verification and coordination protocol.  
A public-good developer tooling layer for non-P2P, non-payment collaboration.

---

## Overview

EqualMint is an **open-source coordination protocol** that enables startups, contributors, DAOs, and ecosystem programs to define, verify, and track work milestones in a transparent and auditable way.

The protocol is intentionally designed to be **application-first and "less crypto"**:
- No peer-to-peer (P2P) transactions  
- No payments or escrow logic  
- No user-to-user token transfers  

Solana is used strictly where decentralization adds value: **verification, immutability, and auditability**.

---

## Why Solana

EqualMint leverages Solana for:
- Deterministic program execution  
- High-throughput milestone state updates  
- Low-cost, auditable coordination records  
- Strong developer ecosystem and tooling  

The protocol avoids unnecessary on-chain complexity and keeps Solana usage **minimal, explicit, and verifiable**.

---

## Non-P2P & Non-Payment Design

EqualMint is **not** a marketplace, payment system, or financial protocol.

- ❌ No contributor-to-startup payments  
- ❌ No wallet-to-wallet transfers  
- ❌ No escrow or settlement logic  
- ❌ No user-initiated token transfers  

All interactions occur at the **application layer**, while Solana programs act as a **coordination and verification layer only**.

This design:
- Reduces regulatory risk  
- Improves usability for non-crypto users  
- Minimizes attack surface  
- Aligns with public-good infrastructure goals  

---

## Mintyn Token Usage (Protocol-Level Only)

Mintyn is a **Solana-based utility token** used **exclusively at the protocol layer**.

### Token Characteristics
- Used only for milestone verification signaling  
- Transfers occur **only between EqualMint program accounts**  
- No balances are transferred between user wallets  
- No financial or incentive semantics  

### Purpose
- Record milestone lifecycle transitions  
- Finalize verification states  
- Provide immutable, auditable coordination signals  

Mintyn is **not** a payment token and is **not exposed as a user-facing asset**.

---

## Architecture Overview

EqualMint follows a **modular, composable architecture**:

- **Solana Programs**
  - Register milestones
  - Enforce deterministic state transitions
  - Finalize verification outcomes

- **Off-Chain Components**
  - Validation workflows
  - Indexing and analytics
  - User interfaces

On-chain state is the **source of truth**.  
Off-chain components are treated as **untrusted inputs**.

See `docs/ARCHITECTURE.md` for details.

---

## Developer Tooling

EqualMint is built as **developer-first infrastructure**.

### Tooling Includes
- Open-source SDKs (JavaScript / Python)
- Public APIs for milestone interaction
- Reference integrations and examples
- Clear documentation and onboarding guides

Developers can:
- Integrate EqualMint into DAOs or grant platforms
- Build custom workflows on top of the protocol
- Fork or extend the system freely

---

## Open Source & Public Goods

EqualMint is maintained as a **public-good project**.

- Core protocol is fully open source  
- Permissive license (MIT / Apache 2.0)  
- No vendor lock-in  
- Designed for reuse across the Solana ecosystem  

Community contributions are encouraged.

---

## Security Model

Security is based on **minimalism and explicit trust boundaries**.

- No custody of funds  
- No P2P transfers  
- No financial settlement logic  
- Program-controlled state transitions only  

Solana programs enforce:
- Account ownership and permissions
- Idempotent milestone finalization
- Non-P2P transaction constraints

See `security/SECURITY.md` for full security assumptions.

---

## Repository Structure

```
programs/     # Solana programs
sdk/          # Developer SDKs
api/          # Optional indexing layer
docs/         # Documentation
examples/     # Reference integrations
security/     # Security assumptions & threat model
```

---

## Roadmap

- Core protocol stabilization  
- SDK and API expansion  
- Pilot integrations  
- Documentation and ecosystem onboarding  

See `ROADMAP.md`.

---

## License

MIT License.

---

## Maintainers

EqualMint is maintained as long-term, open-source public infrastructure.

Website: https://www.equalmint.com
