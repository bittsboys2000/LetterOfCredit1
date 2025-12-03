use reqwest::Client;
use std::env;


//upload file to ipfs
pub async fn add_to_ipfs(data: Vec<u8>) -> Result<String, Box<dyn std::error::Error>> {
    let ipfs_url = env::var("IPFS_API_URL").unwrap_or_else(|_| "http://localhost:5001".to_string());
    let url = format!("{}/api/v0/add", ipfs_url);

    let client = Client::new();
    let part = reqwest::multipart::Part::bytes(data).file_name("file");
    let form = reqwest::multipart::Form::new().part("file", part);

    let res = client.post(&url)
        .multipart(form)
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(format!("IPFS add failed: {}", res.status()).into());
    }

    let json: serde_json::Value = res.json().await?;
    let hash = json["Hash"].as_str().ok_or("No Hash in response")?;

    Ok(hash.to_string())
}


//retrieve from  ipfs
pub async fn cat_from_ipfs(cid: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let ipfs_url = env::var("IPFS_API_URL").unwrap_or_else(|_| "http://localhost:5001".to_string());
    let url = format!("{}/api/v0/cat?arg={}", ipfs_url, cid);

    let client = Client::new();
    let res = client.post(&url).send().await?;

    if !res.status().is_success() {
        return Err(format!("IPFS cat failed: {}", res.status()).into());
    }

    let bytes = res.bytes().await?;
    Ok(bytes.to_vec())
}
