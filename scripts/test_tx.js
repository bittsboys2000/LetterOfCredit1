const Web3 = require('web3');

const rpcUrl = process.env.BESU_RPC_URL || 'http://besu-node:8545';
console.log(`Connecting to ${rpcUrl}`);

const provider = new Web3.providers.HttpProvider(rpcUrl, {
    headers: [
        {
            name: 'Host',
            value: 'localhost'
        }
    ]
});

const web3 = new Web3(provider);

const privateKey = '0x8f2a55949038a9610f50fb23b5883af3b4ecb3c3bb792cbcefbd1542c691be68';
const accountObj = web3.eth.accounts.privateKeyToAccount(privateKey);
const account = accountObj.address;

console.log('Derived Account Address:', account);

async function sendTx() {
    try {
        const balance = await web3.eth.getBalance(account);
        console.log(`Balance: ${web3.utils.fromWei(balance, 'ether')} ETH`);

        const tx = {
            from: account,
            to: account,
            value: '0',
            gas: 21000,
            gasPrice: '1000', // Hardcoded low gas price
            chainId: 1337
        };

        console.log('Sending transaction...', tx);

        const signedTx = await web3.eth.accounts.signTransaction(tx, privateKey);
        const receipt = await web3.eth.sendSignedTransaction(signedTx.rawTransaction);

        console.log('Transaction successful:', receipt.transactionHash);
    } catch (error) {
        console.error('Transaction failed:', error);
    }
}

sendTx();
