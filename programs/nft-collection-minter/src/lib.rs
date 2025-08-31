use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{mint_to, Mint, MintTo, Token, TokenAccount},
};
use mpl_token_metadata::{
    instructions::{
        CreateMasterEditionV3CpiBuilder, CreateMetadataAccountV3CpiBuilder,
        SetAndVerifyCollectionCpiBuilder,
    },
    types::{CollectionDetails, Creator, DataV2, PrintSupply},
    ID as TOKEN_METADATA_ID,
};

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod nft_collection_minter {
    use super::*;

    pub fn create_collection(
        ctx: Context<CreateCollection>,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        // Mint 1 token to the collection owner
        mint_to(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.token_account.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
            ),
            1,
        )?;

        // Create metadata account
        let creators = vec![Creator {
            address: ctx.accounts.payer.key(),
            verified: false,
            share: 100,
        }];

        CreateMetadataAccountV3CpiBuilder::new(&ctx.accounts.token_metadata_program)
            .metadata(&ctx.accounts.metadata)
            .mint(&ctx.accounts.mint)
            .mint_authority(&ctx.accounts.mint_authority)
            .payer(&ctx.accounts.payer)
            .update_authority(&ctx.accounts.payer, true)
            .system_program(&ctx.accounts.system_program)
            .data(DataV2 {
                name,
                symbol,
                uri,
                seller_fee_basis_points: 500, // 5%
                creators: Some(creators),
                collection: None,
                uses: None,
            })
            .is_mutable(true)
            .collection_details(Some(CollectionDetails::V1 { size: 0 }))
            .invoke()?;

        // Create master edition
        CreateMasterEditionV3CpiBuilder::new(&ctx.accounts.token_metadata_program)
            .edition(&ctx.accounts.master_edition)
            .mint(&ctx.accounts.mint)
            .mint_authority(&ctx.accounts.mint_authority)
            .payer(&ctx.accounts.payer)
            .metadata(&ctx.accounts.metadata)
            .system_program(&ctx.accounts.system_program)
            .token_program(&ctx.accounts.token_program)
            .max_supply(Some(PrintSupply::Zero))
            .invoke()?;

        Ok(())
    }

    pub fn mint_nft(
        ctx: Context<MintNFT>,
        name: String,
        symbol: String,
        uri: String,
    ) -> Result<()> {
        // Mint 1 token to the NFT owner
        mint_to(
            CpiContext::new(
                ctx.accounts.token_program.to_account_info(),
                MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.token_account.to_account_info(),
                    authority: ctx.accounts.mint_authority.to_account_info(),
                },
            ),
            1,
        )?;

        // Create metadata account
        let creators = vec![Creator {
            address: ctx.accounts.payer.key(),
            verified: false,
            share: 100,
        }];

        CreateMetadataAccountV3CpiBuilder::new(&ctx.accounts.token_metadata_program)
            .metadata(&ctx.accounts.metadata)
            .mint(&ctx.accounts.mint)
            .mint_authority(&ctx.accounts.mint_authority)
            .payer(&ctx.accounts.payer)
            .update_authority(&ctx.accounts.payer, true)
            .system_program(&ctx.accounts.system_program)
            .data(DataV2 {
                name,
                symbol,
                uri,
                seller_fee_basis_points: 500, // 5%
                creators: Some(creators),
                collection: Some(mpl_token_metadata::types::Collection {
                    verified: false,
                    key: ctx.accounts.collection_mint.key(),
                }),
                uses: None,
            })
            .is_mutable(true)
            .collection_details(None)
            .invoke()?;

        // Create master edition
        CreateMasterEditionV3CpiBuilder::new(&ctx.accounts.token_metadata_program)
            .edition(&ctx.accounts.master_edition)
            .mint(&ctx.accounts.mint)
            .mint_authority(&ctx.accounts.mint_authority)
            .payer(&ctx.accounts.payer)
            .metadata(&ctx.accounts.metadata)
            .system_program(&ctx.accounts.system_program)
            .token_program(&ctx.accounts.token_program)
            .max_supply(Some(PrintSupply::Zero))
            .invoke()?;

        // Verify collection
        SetAndVerifyCollectionCpiBuilder::new(&ctx.accounts.token_metadata_program)
            .metadata(&ctx.accounts.metadata)
            .collection_authority(&ctx.accounts.payer)
            .payer(&ctx.accounts.payer)
            .update_authority(&ctx.accounts.payer)
            .collection_mint(&ctx.accounts.collection_mint)
            .collection_metadata(&ctx.accounts.collection_metadata)
            .collection_master_edition(&ctx.accounts.collection_master_edition)
            .invoke()?;

        Ok(())
    }
}

#[derive(Accounts)]
pub struct CreateCollection<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        mint::decimals = 0,
        mint::authority = mint_authority,
    )]
    pub mint: Account<'info, Mint>,

    /// CHECK: This is not dangerous because we don't read or write from this account
    pub mint_authority: AccountInfo<'info>,

    /// CHECK: We're about to create this with Metaplex
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,

    /// CHECK: We're about to create this with Metaplex
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,

    #[account(
        init,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = payer,
    )]
    pub token_account: Account<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// CHECK: This is the token metadata program
    #[account(address = TOKEN_METADATA_ID)]
    pub token_metadata_program: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct MintNFT<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        mint::decimals = 0,
        mint::authority = mint_authority,
    )]
    pub mint: Account<'info, Mint>,

    /// CHECK: This is not dangerous because we don't read or write from this account
    pub mint_authority: AccountInfo<'info>,

    /// CHECK: We're about to create this with Metaplex
    #[account(mut)]
    pub metadata: UncheckedAccount<'info>,

    /// CHECK: We're about to create this with Metaplex
    #[account(mut)]
    pub master_edition: UncheckedAccount<'info>,

    #[account(
        init,
        payer = payer,
        associated_token::mint = mint,
        associated_token::authority = payer,
    )]
    pub token_account: Account<'info, TokenAccount>,

    pub collection_mint: Account<'info, Mint>,
    /// CHECK: We're reading this account's data
    pub collection_metadata: UncheckedAccount<'info>,
    /// CHECK: We're reading this account's data
    pub collection_master_edition: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    /// CHECK: This is the token metadata program
    #[account(address = TOKEN_METADATA_ID)]
    pub token_metadata_program: UncheckedAccount<'info>,
}