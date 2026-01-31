import { PublicKey } from "@solana/web3.js";
import { EqualMintClient } from "./client";

export async function fetchMilestone(
  client: EqualMintClient,
  milestonePda: string
) {
  const account = await client.connection.getAccountInfo(
    new PublicKey(milestonePda)
  );

  return account;
}
