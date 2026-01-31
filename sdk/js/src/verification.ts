import { PublicKey } from "@solana/web3.js";
import { EqualMintClient } from "./client";

export async function fetchVerification(
  client: EqualMintClient,
  verificationPda: string
) {
  const account = await client.connection.getAccountInfo(
    new PublicKey(verificationPda)
  );

  return account;
}
