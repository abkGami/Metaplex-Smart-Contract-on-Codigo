import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { NftCollectionMinter } from "../target/types/nft_collection_minter";
import { PublicKey, SystemProgram, SYSVAR_RENT_PUBKEY } from "@solana/web3.js";
import { TOKEN_PROGRAM_ID, ASSOCIATED_TOKEN_PROGRAM_ID, getAssociatedTokenAddress } from "@solana/spl-token";
import { expect } from "chai";
import { describe } from 'mocha';

const TOKEN_METADATA_PROGRAM_ID = new PublicKey("metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s");

describe("nft-collection-minter", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.NftCollectionMinter as Program<NftCollectionMinter>;
  const wallet = provider.wallet as anchor.Wallet;

  // Collection details
  const collectionName = "My NFT Collection";
  const collectionSymbol = "MNC";
  const collectionUri = "https://example.com/collection.json";

  // NFT details
  const nftName = "My NFT #1";
  const nftSymbol = "MN1";
  const nftUri = "https://example.com/nft1.json";

  let collectionMintKeypair: anchor.web3.Keypair;
  let collectionMint: PublicKey;
  let collectionMetadata: PublicKey;
  let collectionMasterEdition: PublicKey;
  let collectionTokenAccount: PublicKey;
  let mintAuthority: PublicKey;

  let nftMintKeypair: anchor.web3.Keypair;
  let nftMint: PublicKey;
  let nftMetadata: PublicKey;
  let nftMasterEdition: PublicKey;
  let nftTokenAccount: PublicKey;

  before(async () => {
    // Generate keypairs
    collectionMintKeypair = anchor.web3.Keypair.generate();
    collectionMint = collectionMintKeypair.publicKey;
    nftMintKeypair = anchor.web3.Keypair.generate();
    nftMint = nftMintKeypair.publicKey;

    // Derive mint authority PDA
    [mintAuthority] = PublicKey.findProgramAddressSync(
      [Buffer.from("mint_authority")],
      program.programId
    );

    // Derive collection metadata PDA
    [collectionMetadata] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        TOKEN_METADATA_PROGRAM_ID.toBuffer(),
        collectionMint.toBuffer(),
      ],
      TOKEN_METADATA_PROGRAM_ID
    );

    // Derive collection master edition PDA
    [collectionMasterEdition] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        TOKEN_METADATA_PROGRAM_ID.toBuffer(),
        collectionMint.toBuffer(),
        Buffer.from("edition"),
      ],
      TOKEN_METADATA_PROGRAM_ID
    );

    // Derive NFT metadata PDA
    [nftMetadata] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        TOKEN_METADATA_PROGRAM_ID.toBuffer(),
        nftMint.toBuffer(),
      ],
      TOKEN_METADATA_PROGRAM_ID
    );

    // Derive NFT master edition PDA
    [nftMasterEdition] = PublicKey.findProgramAddressSync(
      [
        Buffer.from("metadata"),
        TOKEN_METADATA_PROGRAM_ID.toBuffer(),
        nftMint.toBuffer(),
        Buffer.from("edition"),
      ],
      TOKEN_METADATA_PROGRAM_ID
    );

    // Get associated token accounts
    collectionTokenAccount = await getAssociatedTokenAddress(
      collectionMint,
      wallet.publicKey
    );

    nftTokenAccount = await getAssociatedTokenAddress(
      nftMint,
      wallet.publicKey
    );
  });

  it("Creates a collection NFT", async () => {
    const tx = await program.methods
      .createCollection(collectionName, collectionSymbol, collectionUri)
      .accounts({
        payer: wallet.publicKey,
        mint: collectionMint,
        mintAuthority: mintAuthority,
        metadata: collectionMetadata,
        masterEdition: collectionMasterEdition,
        tokenAccount: collectionTokenAccount,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID,
      })
      .signers([collectionMintKeypair])
      .rpc();

    console.log("Collection creation transaction signature", tx);

    // Verify the token account has 1 token
    const tokenAccountInfo = await provider.connection.getTokenAccountBalance(
      collectionTokenAccount
    );
    expect(tokenAccountInfo.value.uiAmount).to.equal(1);
  });

  it("Mints an NFT and verifies it as part of the collection", async () => {
    const tx = await program.methods
      .mintNft(nftName, nftSymbol, nftUri)
      .accounts({
        payer: wallet.publicKey,
        mint: nftMint,
        mintAuthority: mintAuthority,
        metadata: nftMetadata,
        masterEdition: nftMasterEdition,
        tokenAccount: nftTokenAccount,
        collectionMint: collectionMint,
        collectionMetadata: collectionMetadata,
        collectionMasterEdition: collectionMasterEdition,
        systemProgram: SystemProgram.programId,
        tokenProgram: TOKEN_PROGRAM_ID,
        associatedTokenProgram: ASSOCIATED_TOKEN_PROGRAM_ID,
        tokenMetadataProgram: TOKEN_METADATA_PROGRAM_ID,
      })
      .signers([nftMintKeypair])
      .rpc();

    console.log("NFT minting transaction signature", tx);

    // Verify the token account has 1 token
    const tokenAccountInfo = await provider.connection.getTokenAccountBalance(
      nftTokenAccount
    );
    expect(tokenAccountInfo.value.uiAmount).to.equal(1);
  });
});