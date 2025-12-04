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

const backendAccount = '0xa19750F1A46A0D7A494Fda5b801BE2457deC5585';

async function fundAccount() {
    try {
        const accounts = await web3.eth.getAccounts();
        console.log('Available accounts:', accounts);

        if (accounts.length === 0) {
            console.error('No accounts found on the node.');
            return;
        }

        const minerAccount = accounts[0];
        const minerBalance = await web3.eth.getBalance(minerAccount);
        console.log(`Miner Account: ${minerAccount}`);
        console.log(`Miner Balance: ${web3.utils.fromWei(minerBalance, 'ether')} ETH`);

        const tx = {
            from: minerAccount,
            to: backendAccount,
            value: web3.utils.toWei('10', 'ether'),
            gas: 21000,
            gasPrice: '0' // Try 0 gas price like deploy script
        };

        console.log('Sending 10 ETH to backend account...');

        const receipt = await web3.eth.sendTransaction(tx);

        console.log('Transfer successful:', receipt.transactionHash);

        const newBalance = await web3.eth.getBalance(backendAccount);
        console.log(`Backend Account Balance: ${web3.utils.fromWei(newBalance, 'ether')} ETH`);
    } catch (error) {
        console.error('Transfer failed:', error);
    }
}

fundAccount();
