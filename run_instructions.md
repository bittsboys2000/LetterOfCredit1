# Running the Letter of Credit Platform

Follow these steps to start all components of the application.

## 1. Start Infrastructure (Database, IPFS, Blockchain)
Run this command from the root directory (`c:\FINAL BITS\LetterOfCredit1`):

```powershell
docker-compose up -d
```

## 2. Start Backend Service
Open a new terminal, navigate to the backend directory, and run:

```powershell
cd backend
cargo run
```
*Wait for "Blockchain client initialized successfully" before proceeding.*

## 3. Start Frontend Application
Open another terminal (root directory) and run the frontend in a Docker container:

```powershell
docker run --rm -v "c:\FINAL BITS\LetterOfCredit1:/app" -w /app -p 3000:3000 --network letterofcredit1_app-network node:20 /bin/bash -c "npm run dev"
```

## Access the Application
Open your browser and navigate to: [http://localhost:3000](http://localhost:3000)

## Stopping Services
To stop everything, run:

```powershell
# Stop Docker containers
docker-compose down

# Find and stop the frontend container
docker ps --filter "publish=3000"
docker stop <container_id>

# Stop the backend by pressing Ctrl+C in its terminal
```
