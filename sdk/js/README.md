# EqualMint JavaScript SDK

The EqualMint JavaScript SDK provides developer-friendly access to the EqualMint Solana protocol.

This SDK is designed for **coordination and verification workflows**, not payments or financial interactions.

---

## Design Principles

- Read-only by default
- No wallet or signer required
- No token transfers
- No P2P transactions
- Protocol interaction only

---

## Installation

```bash
npm install @equalmint/sdk
```

---

## Usage

```ts
import { Connection } from "@solana/web3.js";
import { EqualMintClient, fetchMilestone } from "@equalmint/sdk";

const connection = new Connection("https://api.devnet.solana.com");
const client = new EqualMintClient(
  connection,
  "EqMint1111111111111111111111111111111111"
);

const milestone = await fetchMilestone(client, "<MILESTONE_PDA>");
```

---

## What This SDK Does NOT Do

- ❌ Payments
- ❌ Wallet interactions
- ❌ Token transfers
- ❌ Escrow
- ❌ User-to-user transactions

---

## Intended Users

- Developers
- DAOs
- Grant programs
- Ecosystem tooling builders

---

## License

MIT
