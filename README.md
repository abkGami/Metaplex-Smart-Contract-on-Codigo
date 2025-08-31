# NFT Collection Minter

A Solana smart contract built with Anchor and Metaplex mpl-core for creating NFT collections and minting NFTs that are verified as part of a collection.

## Features

- Create NFT collections with metadata
- Mint NFTs with metadata
- Verify NFTs as part of a collection

## Prerequisites

- Solana CLI
- Anchor Framework (v0.31.1)
- Node.js and Yarn

## Installation

```bash
git clone https://github.com/yourusername/nft-collection-minter.git
cd nft-collection-minter
yarn install
```

## Build

```bash
anchor build
```

## Test

```bash
anchor test
```

## Smart Contract Structure

### Instructions

1. `create_collection`: Creates a new NFT collection with metadata and a master edition
2. `mint_nft`: Mints a new NFT and verifies it as part of a collection

### Accounts

- `CreateCollection`: Account structure for creating a collection NFT
- `MintNFT`: Account structure for minting an NFT and verifying it as part of a collection

## License

MIT