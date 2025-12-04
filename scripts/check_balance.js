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

const account = '0xfe3b557e8fb62b89f4916b721be55ceb828dbd73';

async function checkBalance() {
    try {
        const balance = await web3.eth.getBalance(account);
        console.log(`Balance of ${account}: ${web3.utils.fromWei(balance, 'ether')} ETH`);

        const blockNumber = await web3.eth.getBlockNumber();
        console.log(`Current Block Number: ${blockNumber}`);
    } catch (error) {
        console.error('Error:', error);
    }
}

checkBalance();
