use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use std::io::{self, Write};
use std::str::FromStr;

fn main() -> anyhow::Result<()> {
    let client = RpcClient::new("https://api.devnet.solana.com");

    let mut input = String::new();

    print!("Enter Solana Wallet Address: ");
    io::stdout().flush()?;

    io::stdin().read_line(&mut input)?;

    let address_str = input.trim();

    match Pubkey::from_str(address_str) {
        Ok(pubkey) => {
            let balance = client.get_balance(&pubkey)?;
            println!("Balance: {} SOL", balance as f64 / 1_000_000_000.0);
        }
        Err(_) => println!("Error: Invalid Public Key format!"),
    }

    Ok(())
}