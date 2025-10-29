#[allow(warnings)]
mod bindings;

use bindings::Guest;
use borsh::BorshDeserialize;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

struct Component;

#[derive(BorshDeserialize, Debug)]
struct AccountRecord {
    pub pubkey: [u8; 32],
    pub lamports: u64,
    pub owner: [u8; 32],
    pub data: Vec<u8>,
    pub executable: bool,
    pub rent_epoch: u64,
}

#[derive(BorshDeserialize, Debug)]
struct SplitWalletAccount {
    pub discriminator: [u8; 8],
    pub authority: [u8; 32],
    pub balance: u64,
    pub split_percentage: u16,
    pub recipient: [u8; 32],
}

// Event structures to parse the incoming event
#[derive(Deserialize)]
struct EventWrapper {
    AccountUpdate: Option<AccountUpdateEvent>,
}

#[derive(Deserialize)]
struct AccountUpdateEvent {
    pubkey: String,
    data: Vec<u8>,
    slot: u64,
    source: String,
}

#[derive(Deserialize)]
struct WorkerInput {
    db_path: String,
    account_index: usize,
}

#[derive(Serialize)]
struct WorkerOutput {
    status: String,
    account_info: Option<AccountInfo>,
    parsed_data: Option<ParsedWallet>,
    error: Option<String>,
}

#[derive(Serialize)]
struct AccountInfo {
    pubkey: String,
    lamports: u64,
    owner: String,
    data_len: usize,
    executable: bool,
}

#[derive(Serialize)]
struct ParsedWallet {
    authority: String,
    balance: u64,
    split_percentage: f64,
    recipient: String,
}

impl Guest for Component {
    fn run(args: String) -> String {
        match process_account(&args) {
            Ok(output) => serde_json::to_string(&output).unwrap_or_else(|_| "{}".to_string()),
            Err(e) => {
                let error_output = WorkerOutput {
                    status: "error".to_string(),
                    account_info: None,
                    parsed_data: None,
                    error: Some(e),
                };
                serde_json::to_string(&error_output).unwrap_or_else(|_| "{}".to_string())
            }
        }
    }
}

// This function now handles Event parsing
fn process_account(args: &str) -> Result<WorkerOutput, String> {
    // Try to parse as Event first
    let input: WorkerInput = if let Ok(event_wrapper) = serde_json::from_str::<EventWrapper>(args) {
        // Extract data from AccountUpdate event
        if let Some(account_update) = event_wrapper.AccountUpdate {
            let data_str = String::from_utf8(account_update.data)
                .map_err(|e| format!("Invalid UTF-8 in event data: {}", e))?;
            serde_json::from_str(&data_str)
                .map_err(|e| format!("Invalid JSON in event data: {}", e))?
        } else {
            return Err("No AccountUpdate in event".to_string());
        }
    } else {
        // Fallback: parse directly as WorkerInput
        serde_json::from_str(args)
            .map_err(|e| format!("Invalid input JSON: {}", e))?
    };
    
    // Read account from binary database
    let account = read_account_from_db(&input.db_path, input.account_index)
        .map_err(|e| format!("Failed to read account: {}", e))?;
    
    // Create account info
    let account_info = AccountInfo {
        pubkey: bs58::encode(&account.pubkey).into_string(),
        lamports: account.lamports,
        owner: bs58::encode(&account.owner).into_string(),
        data_len: account.data.len(),
        executable: account.executable,
    };
    
    // Try to parse as SplitWallet
    let parsed_data = if account.data.len() >= 8 {
        match SplitWalletAccount::try_from_slice(&account.data) {
            Ok(wallet) => Some(ParsedWallet {
                authority: bs58::encode(&wallet.authority).into_string(),
                balance: wallet.balance,
                split_percentage: wallet.split_percentage as f64 / 100.0,
                recipient: bs58::encode(&wallet.recipient).into_string(),
            }),
            Err(_) => None,
        }
    } else {
        None
    };
    
    Ok(WorkerOutput {
        status: "success".to_string(),
        account_info: Some(account_info),
        parsed_data,
        error: None,
    })
}

fn read_account_from_db(path: &str, index: usize) -> Result<AccountRecord, String> {
    let mut file = File::open(path)
        .map_err(|e| format!("Failed to open database: {}", e))?;
    
    // Read number of accounts
    let mut count_buf = [0u8; 4];
    file.read_exact(&mut count_buf)
        .map_err(|e| format!("Failed to read count: {}", e))?;
    let count = u32::from_le_bytes(count_buf) as usize;
    
    if index >= count {
        return Err(format!("Index {} out of bounds (total: {})", index, count));
    }
    
    // Skip to the desired account
    for i in 0..=index {
        let mut len_buf = [0u8; 4];
        file.read_exact(&mut len_buf)
            .map_err(|e| format!("Failed to read length: {}", e))?;
        let len = u32::from_le_bytes(len_buf) as usize;
        
        if i == index {
            // Read this account
            let mut data = vec![0u8; len];
            file.read_exact(&mut data)
                .map_err(|e| format!("Failed to read account data: {}", e))?;
            
            return AccountRecord::try_from_slice(&data)
                .map_err(|e| format!("Failed to deserialize account: {}", e));
        } else {
            // Skip this account
            file.seek(SeekFrom::Current(len as i64))
                .map_err(|e| format!("Failed to seek: {}", e))?;
        }
    }
    
    Err("Unreachable".to_string())
}

bindings::export!(Component with_types_in bindings);