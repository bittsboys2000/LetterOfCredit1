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

async function checkChainId() {
    try {
        const chainId = await web3.eth.getChainId();
        console.log(`Chain ID: ${chainId}`);
    } catch (error) {
        console.error('Error:', error);
    }
}

checkChainId();
