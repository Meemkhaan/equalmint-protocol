import { Connection, PublicKey } from "@solana/web3.js";

export class EqualMintClient {
  readonly connection: Connection;
  readonly programId: PublicKey;

  constructor(connection: Connection, programId: string) {
    this.connection = connection;
    this.programId = new PublicKey(programId);
  }
}
