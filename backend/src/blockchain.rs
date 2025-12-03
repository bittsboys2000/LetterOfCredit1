use std::env;
use std::str::FromStr;
use std::time::Duration;
use web3::contract::{Contract, Options};
use web3::types::{Address, U256};
use web3::transports::Http;
use web3::Web3;
use secp256k1::SecretKey;

#[derive(Clone)]
pub struct BlockchainClient {
    contract: Contract<Http>,
    account: Address,
    private_key: SecretKey,
}

impl BlockchainClient {
    pub async fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let rpc_url = env::var("BESU_RPC_URL").unwrap_or_else(|_| "http://localhost:8545".to_string());
        let transport = Http::new(&rpc_url)?;
        let web3 = Web3::new(transport);

        // Wait for node to be ready
        let mut retries = 5;
        while retries > 0 {
            match web3.eth().block_number().await {
                Ok(_) => break,
                Err(_) => {
                    println!("Waiting for blockchain node...");
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    retries -= 1;
                }
            }
        }

        if retries == 0 {
            return Err("Blockchain node not available".into());
        }

        let contract_address_str = env::var("CONTRACT_ADDRESS")
            .map_err(|_| "CONTRACT_ADDRESS not set")?;
        let contract_address = Address::from_str(&contract_address_str)?;

        // Load ABI
        let abi_json = include_str!("abi.json");
        let contract = Contract::from_json(web3.eth(), contract_address, abi_json.as_bytes())?;

        // In a real app, we'd load this securely. For dev, we can use a hardcoded key or env var
        // This is the private key for the dev account (coinbase) in Besu dev mode
        // 0xfe3b557e8fb62b89f4916b721be55ceb828dbd73
        // Private key: 8f2a55949038a9610f50fb23b5883af3b4ecb3c3bb792cbcefbd1542c691be68
        let private_key_str = env::var("BLOCKCHAIN_PRIVATE_KEY")
            .unwrap_or_else(|_| "8f2a55949038a9610f50fb23b5883af3b4ecb3c3bb792cbcefbd1542c691be68".to_string());
        
        let private_key = SecretKey::from_str(&private_key_str)?;
        let account = Address::from_str("0xfe3b557e8fb62b89f4916b721be55ceb828dbd73")?;

        Ok(Self {
            contract,
            account,
            private_key,
        })
    }

    pub async fn register_document(
        &self,
        doc_id: &str,
        cid: &str,
        user_id: &str,
        file_name: &str,
        file_size: i32,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // Estimate gas
        let gas_estimate = self.contract.estimate_gas(
            "registerDocument",
            (
                doc_id.to_string(),
                cid.to_string(),
                user_id.to_string(),
                file_name.to_string(),
                U256::from(file_size),
            ),
            self.account,
            Options::default(),
        ).await.unwrap_or(U256::from(300000)); // Fallback gas

        // Send transaction
        // Note: In a production environment with a real wallet, we would sign the transaction here.
        // For this dev setup, we're using the unlocked node account or signing if needed.
        // Since we have the private key, let's sign it properly.

        let tx = self.contract.signed_call(
            "registerDocument",
            (
                doc_id.to_string(),
                cid.to_string(),
                user_id.to_string(),
                file_name.to_string(),
                U256::from(file_size),
            ),
            Options {
                gas: Some(gas_estimate),
                ..Default::default()
            },
            &self.private_key,
        ).await?;

        Ok(format!("{:?}", tx))
    }

    #[allow(dead_code)]
    pub async fn verify_document(
        &self,
        doc_id: &str,
        cid: &str,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let result: bool = self.contract.query(
            "verifyCID",
            (doc_id.to_string(), cid.to_string()),
            self.account,
            Options::default(),
            None,
        ).await?;

        Ok(result)
    }
    pub async fn update_status(
        &self,
        doc_id: &str,
        status: u8,
        user_id: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        // Estimate gas
        let gas_estimate = self.contract.estimate_gas(
            "updateStatus",
            (
                doc_id.to_string(),
                status,
                user_id.to_string(),
            ),
            self.account,
            Options::default(),
        ).await.unwrap_or(U256::from(300000));

        let tx = self.contract.signed_call(
            "updateStatus",
            (
                doc_id.to_string(),
                status,
                user_id.to_string(),
            ),
            Options {
                gas: Some(gas_estimate),
                ..Default::default()
            },
            &self.private_key,
        ).await?;

        Ok(format!("{:?}", tx))
    }
}
