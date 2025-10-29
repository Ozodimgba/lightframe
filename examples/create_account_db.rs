use borsh::{BorshDeserialize, BorshSerialize};
use std::fs::File;
use std::io::Write;

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct AccountRecord {
    pub pubkey: [u8; 32],
    pub lamports: u64,
    pub owner: [u8; 32],
    pub data: Vec<u8>,
    pub executable: bool,
    pub rent_epoch: u64,
}

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct SplitWalletAccount {
    pub discriminator: [u8; 8],
    pub authority: [u8; 32],
    pub balance: u64,
    pub split_percentage: u16,
    pub recipient: [u8; 32],
}

fn main() -> std::io::Result<()> {
    println!("Creating mock account database...");

    let mut accounts = Vec::new();

    // Account 1: SplitWallet account
    let split_wallet = SplitWalletAccount {
        discriminator: [0xd5, 0xfa, 0x7a, 0xf3, 0xbe, 0xdb, 0xad, 0x3a], // Mock discriminator
        authority: [1u8; 32],
        balance: 1_000_000_000,
        split_percentage: 5000, // 50%
        recipient: [2u8; 32],
    };

    let wallet_data = borsh::to_vec(&split_wallet).unwrap();

    accounts.push(AccountRecord {
        pubkey: [0xaa; 32],
        lamports: 2_000_000,
        owner: [0x11; 32],
        data: wallet_data,
        executable: false,
        rent_epoch: 361,
    });

    // Account 2: Another wallet
    let split_wallet2 = SplitWalletAccount {
        discriminator: [0xd5, 0xfa, 0x7a, 0xf3, 0xbe, 0xdb, 0xad, 0x3a],
        authority: [3u8; 32],
        balance: 500_000_000,
        split_percentage: 2500,
        recipient: [4u8; 32],
    };

    accounts.push(AccountRecord {
        pubkey: [0xbb; 32],
        lamports: 2_000_000,
        owner: [0x11; 32],
        data: borsh::to_vec(&split_wallet2).unwrap(),
        executable: false,
        rent_epoch: 361,
    });

    // Account 3: System account (no data)
    accounts.push(AccountRecord {
        pubkey: [0xcc; 32],
        lamports: 10_000_000,
        owner: [0; 32], // System program
        data: vec![],
        executable: false,
        rent_epoch: 361,
    });

    // Write to binary file
    let mut file = File::create("test-data/accounts.db")?;

    // Write number of accounts
    file.write_all(&(accounts.len() as u32).to_le_bytes())?;

    // Write each account
    for account in &accounts {
        let serialized = borsh::to_vec(account).unwrap();
        // Write length prefix
        file.write_all(&(serialized.len() as u32).to_le_bytes())?;
        // Write account data
        file.write_all(&serialized)?;
    }

    println!("Created accounts.db with {} accounts", accounts.len());

    // Print summary
    for (i, account) in accounts.iter().enumerate() {
        println!("Account {}:", i + 1);
        println!(
            "Pubkey: {:?}",
            bs58::encode(&account.pubkey[..8]).into_string()
        );
        println!("Lamports: {}", account.lamports);
        println!("Data size: {} bytes", account.data.len());
    }

    Ok(())
}
