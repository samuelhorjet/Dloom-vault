// tests/dloom_vault.ts

import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { DloomVault } from "../target/types/dloom_vault";
import { assert } from "chai";
import * as fs from 'fs';
import {
  getOrCreateAssociatedTokenAccount,
  createMint,
  mintTo,
  TOKEN_PROGRAM_ID,
  TOKEN_2022_PROGRAM_ID,
  getAccount,
  getAssociatedTokenAddressSync,
} from "@solana/spl-token";
import { BN } from "bn.js";

describe("dloom_vault", () => {
  // --- Provider and Program Setup ---
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.DloomVault as Program<DloomVault>;

  // --- Wallet Keypairs ---
  const loadKeypair = (path: string) => anchor.web3.Keypair.fromSecretKey(Buffer.from(JSON.parse(fs.readFileSync(path, 'utf-8'))));
  
  const userWallet = loadKeypair('/home/samuelhorjet/solana-wallets/user-wallet.json');
  const user2Wallet = loadKeypair('/home/samuelhorjet/solana-wallets/user2-wallet.json');
  const recoveryWallet = loadKeypair('/home/samuelhorjet/solana-wallets/recovery-wallet.json');
  const unauthorizedWallet = loadKeypair('/home/samuelhorjet/solana-wallets/unauthorized-wallet.json');

  // --- PDA Finder ---
  const findVaultPda = (userPubkey: anchor.web3.PublicKey) => {
    return anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("vault"), userPubkey.toBuffer()],
      program.programId
    )[0];
  };

  // --- Test State Variables ---
  let splMint: anchor.web3.PublicKey = null;
  let token2022Mint: anchor.web3.PublicKey = null;
  let userSplAta: anchor.web3.PublicKey = null;
  let userToken2022Ata: anchor.web3.PublicKey = null;
  
  const MINT_DECIMALS = 6;
  const MINT_AMOUNT = new BN(1000 * 10 ** MINT_DECIMALS);

  before(async () => {
    console.log(`\n-- Test Wallets --`);
    console.log(`      👤 User Wallet: ${userWallet.publicKey.toBase58()}`);
    console.log(`      👤 User 2 Wallet: ${user2Wallet.publicKey.toBase58()}`);
    console.log(`      🚑 Recovery Wallet: ${recoveryWallet.publicKey.toBase58()}`);
    console.log(`       unauthorized wallet: ${unauthorizedWallet.publicKey.toBase58()}`);

    const setupToken = async (tokenProgramId: anchor.web3.PublicKey) => {
      const mint = await createMint(provider.connection, userWallet, userWallet.publicKey, null, MINT_DECIMALS, undefined, {}, tokenProgramId);
      const userAta = await getOrCreateAssociatedTokenAccount(provider.connection, userWallet, mint, userWallet.publicKey, false, undefined, undefined, tokenProgramId);
      await mintTo(provider.connection, userWallet, mint, userAta.address, userWallet, BigInt(MINT_AMOUNT.toString()), [], undefined, tokenProgramId);
      return { mint, userAta: userAta.address };
    };

    const splResult = await setupToken(TOKEN_PROGRAM_ID);
    splMint = splResult.mint;
    userSplAta = splResult.userAta;
    console.log(`\n-- SPL Token Setup --`);
    console.log(`      🪙 SPL Mint: ${splMint.toBase58()}`);
    console.log(`      🧑 User SPL ATA: ${userSplAta.toBase58()}`);

    const token2022Result = await setupToken(TOKEN_2022_PROGRAM_ID);
    token2022Mint = token2022Result.mint;
    userToken2022Ata = token2022Result.userAta;
    console.log(`\n-- Token-2022 Setup --`);
    console.log(`      🪙 Token-2022 Mint: ${token2022Mint.toBase58()}`);
    console.log(`      🧑 User Token-2022 ATA: ${userToken2022Ata.toBase58()}`);
    console.log(`-- End Setup --\n`);
  });

  describe("Vault Core Functionality", () => {
    const vaultPda = findVaultPda(userWallet.publicKey);

    it("Initializes a vault with a recovery wallet", async () => {
      try {
        await program.methods
          .initialize(recoveryWallet.publicKey)
          .accountsPartial({ user: userWallet.publicKey, vault: vaultPda })
          .signers([userWallet])
          .rpc();
        console.log("      ✅ Vault initialized for the first time.");
      } catch (error) {
        if (error.logs?.some(log => log.includes("already in use"))) {
          console.log("      ✅ Vault already exists, skipping initialization.");
        } else { throw error; }
      }
      const vaultAccount = await program.account.vault.fetch(vaultPda);
      assert.ok(vaultAccount.user.equals(userWallet.publicKey));
      assert.ok(vaultAccount.recoveryWallet.equals(recoveryWallet.publicKey));
    });
    
    it("Deposits SPL tokens", async () => {
      const depositAmount = new BN(100 * 10 ** MINT_DECIMALS);
      const vaultSplAta = getAssociatedTokenAddressSync(splMint, vaultPda, true, TOKEN_PROGRAM_ID);

      await program.methods
        .deposit(depositAmount)
        .accountsPartial({ user: userWallet.publicKey, vault: vaultPda, userTokenAccount: userSplAta, vaultTokenAccount: vaultSplAta, mint: splMint, tokenProgram: TOKEN_PROGRAM_ID })
        .signers([userWallet])
        .rpc();
      const vaultBalance = await getAccount(provider.connection, vaultSplAta);
      assert.equal(vaultBalance.amount.toString(), depositAmount.toString());
    });

    it("Withdraws SPL tokens to the primary wallet", async () => {
        const withdrawAmount = new BN(20 * 10 ** MINT_DECIMALS);
        const vaultSplAta = getAssociatedTokenAddressSync(splMint, vaultPda, true, TOKEN_PROGRAM_ID);
        const userBalanceBefore = await getAccount(provider.connection, userSplAta);

        await program.methods
            .withdraw(withdrawAmount)
            .accountsPartial({ user: userWallet.publicKey, vault: vaultPda, userTokenAccount: userSplAta, vaultTokenAccount: vaultSplAta, mint: splMint, tokenProgram: TOKEN_PROGRAM_ID })
            .signers([userWallet])
            .rpc();
        const userBalanceAfter = await getAccount(provider.connection, userSplAta);
        const expectedBalance = BigInt(userBalanceBefore.amount.toString()) + BigInt(withdrawAmount.toString());
        assert.equal(userBalanceAfter.amount.toString(), expectedBalance.toString());
    });
    
    it("Withdraws SPL tokens to the recovery wallet", async () => {
        const withdrawAmount = new BN(30 * 10 ** MINT_DECIMALS);
        const vaultSplAta = getAssociatedTokenAddressSync(splMint, vaultPda, true, TOKEN_PROGRAM_ID);
        const recoveryAta = await getOrCreateAssociatedTokenAccount(provider.connection, userWallet, splMint, recoveryWallet.publicKey);

        await program.methods
            .withdraw(withdrawAmount)
            .accountsPartial({ user: userWallet.publicKey, vault: vaultPda, userTokenAccount: recoveryAta.address, vaultTokenAccount: vaultSplAta, mint: splMint, tokenProgram: TOKEN_PROGRAM_ID })
            .signers([userWallet])
            .rpc();
        const recoveryAtaBalance = await getAccount(provider.connection, recoveryAta.address);
        assert.equal(recoveryAtaBalance.amount.toString(), withdrawAmount.toString());
    });
  });

  describe("Token-2022 Compatibility", () => {
    const vaultPda = findVaultPda(userWallet.publicKey);

    it("Deposits Token-2022 tokens", async () => {
        const depositAmount = new BN(200 * 10 ** MINT_DECIMALS);
        const vaultToken2022Ata = getAssociatedTokenAddressSync(token2022Mint, vaultPda, true, TOKEN_2022_PROGRAM_ID);
        await program.methods
            .deposit(depositAmount)
            .accountsPartial({ user: userWallet.publicKey, vault: vaultPda, userTokenAccount: userToken2022Ata, vaultTokenAccount: vaultToken2022Ata, mint: token2022Mint, tokenProgram: TOKEN_2022_PROGRAM_ID })
            .signers([userWallet])
            .rpc();
        const vaultBalance = await getAccount(provider.connection, vaultToken2022Ata, undefined, TOKEN_2022_PROGRAM_ID);
        assert.equal(vaultBalance.amount.toString(), depositAmount.toString());
    });

    it("Withdraws Token-2022 tokens", async () => {
        const withdrawAmount = new BN(50 * 10 ** MINT_DECIMALS);
        const vaultToken2022Ata = getAssociatedTokenAddressSync(token2022Mint, vaultPda, true, TOKEN_2022_PROGRAM_ID);
        const userBalanceBefore = await getAccount(provider.connection, userToken2022Ata, undefined, TOKEN_2022_PROGRAM_ID);
        await program.methods
            .withdraw(withdrawAmount)
            .accountsPartial({ user: userWallet.publicKey, vault: vaultPda, userTokenAccount: userToken2022Ata, vaultTokenAccount: vaultToken2022Ata, mint: token2022Mint, tokenProgram: TOKEN_2022_PROGRAM_ID })
            .signers([userWallet])
            .rpc();
        const userBalanceAfter = await getAccount(provider.connection, userToken2022Ata, undefined, TOKEN_2022_PROGRAM_ID);
        const expectedBalance = BigInt(userBalanceBefore.amount.toString()) + BigInt(withdrawAmount.toString());
        assert.equal(userBalanceAfter.amount.toString(), expectedBalance.toString());
    });
  });

  describe("Security and Transfer Checks", () => {
    const fromVaultPda = findVaultPda(userWallet.publicKey);

    it("Prevents withdrawal to an unauthorized wallet", async () => {
      const withdrawAmount = new BN(10 * 10 ** MINT_DECIMALS);
      const vaultSplAta = getAssociatedTokenAddressSync(splMint, fromVaultPda, true, TOKEN_PROGRAM_ID);
      const unauthorizedAta = await getOrCreateAssociatedTokenAccount(provider.connection, userWallet, splMint, unauthorizedWallet.publicKey);
      
      try {
        await program.methods
          .withdraw(withdrawAmount)
          .accountsPartial({ user: userWallet.publicKey, vault: fromVaultPda, userTokenAccount: unauthorizedAta.address, vaultTokenAccount: vaultSplAta, mint: splMint, tokenProgram: TOKEN_PROGRAM_ID })
          .signers([userWallet])
          .rpc();
        assert.fail("Withdrawal to unauthorized wallet should have failed");
      } catch (error) {
        assert.equal(error.error.errorCode.code, "UnauthorizedWithdrawalDestination");
        console.log("      ✅ Successfully prevented withdrawal to unauthorized wallet.");
      }
    });

    it("Initializes a second vault and transfers tokens to it", async () => {
      const toVaultPda = findVaultPda(user2Wallet.publicKey);
      await program.methods
        .initialize(null)
        .accountsPartial({ user: user2Wallet.publicKey, vault: toVaultPda })
        .signers([user2Wallet])
        .rpc();
      console.log(`      ✅ Initialized vault for User 2: ${toVaultPda.toBase58()}`);

      const transferAmount = new BN(10 * 10 ** MINT_DECIMALS);
      const fromVaultSplAta = getAssociatedTokenAddressSync(splMint, fromVaultPda, true);
      const toVaultSplAta = getAssociatedTokenAddressSync(splMint, toVaultPda, true);
      
      // THIS TEST IS NOW ENABLED
      await program.methods
        .transferBetweenVaults(transferAmount)
        .accountsPartial({
          user: userWallet.publicKey, // The owner of the 'from' vault must sign
          fromVault: fromVaultPda,
          toVault: toVaultPda,
          fromVaultTokenAccount: fromVaultSplAta,
          toVaultTokenAccount: toVaultSplAta,
          mint: splMint,
          tokenProgram: TOKEN_PROGRAM_ID,
        })
        .signers([userWallet])
        .rpc();

      const toVaultBalance = await getAccount(provider.connection, toVaultSplAta);
      assert.equal(toVaultBalance.amount.toString(), transferAmount.toString());
      console.log("      ✅ Successfully transferred tokens between vaults.");
    });
  });
});