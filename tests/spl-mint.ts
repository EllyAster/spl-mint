import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SplMint } from "../target/types/spl_mint";

describe("spl-mint", () => {
  // Configure the client to use the local cluster.
  anchor.setProvider(anchor.AnchorProvider.env());

  const program = anchor.workspace.splMint as Program<SplMint>;

  it("Is initialized!", async () => {
    // Add your test here.
    const tx = await program.methods.createMint().rpc();
    console.log("Your transaction signature", tx);
  });
});
