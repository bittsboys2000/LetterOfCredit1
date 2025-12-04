const Web3 = require('web3');
const fs = require('fs');
const path = require('path');
const solc = require('solc');

// Connect to Besu node
const rpcUrl = process.env.BESU_RPC_URL || 'http://127.0.0.1:8545';
const provider = new Web3.providers.HttpProvider(rpcUrl, {
    headers: [
        {
            name: 'Host',
            value: 'localhost'
        }
    ]
});
const web3 = new Web3(provider);

// Contract source
const contractPath = path.resolve(__dirname, '../smart-contracts/DocumentRegistry.sol');
const source = fs.readFileSync(contractPath, 'utf8');

// Compile contract
const input = {
    language: 'Solidity',
    sources: {
        'DocumentRegistry.sol': {
            content: source,
        },
    },
    settings: {
        evmVersion: 'istanbul',
        outputSelection: {
            '*': {
                '*': ['*'],
            },
        },
    },
};

console.log('Compiling contract...');
const output = JSON.parse(solc.compile(JSON.stringify(input)));
const contractFile = output.contracts['DocumentRegistry.sol']['DocumentRegistry'];
const bytecode = contractFile.evm.bytecode.object;
const abi = contractFile.abi;

// Save ABI for backend use
const abiPath = path.resolve(__dirname, '../backend/src/abi.json');
fs.writeFileSync(abiPath, JSON.stringify(abi, null, 2));
console.log(`ABI saved to ${abiPath}`);

// Deploy contract
const deploy = async () => {
    try {
        // Use hardcoded private key for Besu dev account
        const privateKey = '0x8f2a55949038a9610f50fb23b5883af3b4ecb3c3bb792cbcefbd1542c691be68';
        const account = web3.eth.accounts.privateKeyToAccount(privateKey);
        web3.eth.accounts.wallet.add(account);

        console.log(`Deploying from account: ${account.address}`);

        const balance = await web3.eth.getBalance(account.address);
        console.log(`Account balance: ${web3.utils.fromWei(balance, 'ether')} ETH`);

        const contract = new web3.eth.Contract(abi);

        // Deploy using raw transaction to bypass Contract abstraction issues
        console.log(`Bytecode length: ${bytecode.length}`);

        const tx = {
            from: account.address,
            data: '0x' + bytecode, // Ensure 0x prefix
            gas: '3000000',
            gasPrice: '0',
        };

        console.log('Sending deployment transaction...');
        const receipt = await web3.eth.sendTransaction(tx);

        console.log(`Contract deployed at: ${receipt.contractAddress}`);

        // Update .env file with contract address
        const envPath = path.resolve(__dirname, '../backend/.env');
        let envContent = fs.existsSync(envPath) ? fs.readFileSync(envPath, 'utf8') : '';

        if (envContent.includes('CONTRACT_ADDRESS=')) {
            envContent = envContent.replace(/CONTRACT_ADDRESS=.*/, `CONTRACT_ADDRESS=${receipt.contractAddress}`);
        } else {
            envContent += `\nCONTRACT_ADDRESS=${receipt.contractAddress}`;
        }

        fs.writeFileSync(envPath, envContent);
        console.log('Updated .env with contract address');

    } catch (error) {
        console.error('Deployment failed:', JSON.stringify(error, Object.getOwnPropertyNames(error)));
    }
};

deploy();
