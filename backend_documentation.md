# Backend Service Documentation

This document provides a detailed explanation of the backend architecture and the Rust source files located in `backend/src`.

## Overview

The backend is a high-performance REST API built with **Rust** using the **Actix-web** framework. It serves as the core orchestrator for the Letter of Credit Platform, managing:
- User Authentication & Role Management
- Document Encryption & Storage (IPFS)
- Blockchain Registration (Hyperledger Besu)
- Database Persistence (PostgreSQL)

## File Structure & Explanation

### 1. `main.rs`
**Purpose:** The entry point of the application.
- **Server Initialization:** Sets up the HTTP server using `HttpServer::new`.
- **Middleware:** Configures CORS (`Cors::permissive()`) to allow frontend communication.
- **State Management:** Initializes the database pool (`db::init_db`) and blockchain client, passing them as application state (`app_data`).
- **Routing:** Registers all API routes under `/api`, including auth and document routes.
- **Startup Logic:** Runs schema initialization (`schema::init_schema`) to ensure the database is ready.

### 2. `auth.rs`
**Purpose:** Handles user authentication and management.
- **Registration:** `register` function hashes passwords using `bcrypt` and creates new users.
- **Login:** `login` function verifies credentials and returns user details.
- **User Routes:**
    - `get_customers`: Fetches generic customers (unused in current flow).
    - `get_exporters`: Fetches users with the `EXPORTER` role to populate the selection dropdown for Importers.
- **Structs:** Defines `RegisterRequest`, `LoginRequest`, and `UserResponse` for API payloads.

### 3. `blockchain.rs`
**Purpose:** Manages interaction with the Hyperledger Besu blockchain.
- **Client:** `BlockchainClient` struct holds the connection to the Besu node and the smart contract instance.
- **Smart Contract:** Uses `web3` crate to interact with the `LCRegistry` contract.
- **Functions:**
    - `register_document`: Calls the `registerDocument` function on the smart contract to store the document hash and metadata on-chain.
    - `update_status`: Calls `updateStatus` to record state changes (Review/Approve/Reject) on the blockchain.
- **Transaction Signing:** Uses a private key (configured via env vars) to sign transactions.

### 4. `crypto.rs`
**Purpose:** Handles encryption and decryption of documents.
- **Algorithm:** Uses **AES-256-CBC** (Advanced Encryption Standard).
- **Encryption:** `encrypt_buffer` generates a random IV (Initialization Vector), encrypts the file content, and returns the ciphertext and IV.
- **Decryption:** `decrypt_buffer` takes the encrypted data and the stored IV to reconstruct the original file.
- **Security:** Ensures that files stored on IPFS are unreadable without the key and IV stored in the private database.

### 5. `db.rs`
**Purpose:** Manages the database connection.
- **Pool:** Creates a `PgPool` (PostgreSQL connection pool) using `sqlx`.
- **Configuration:** Reads `DATABASE_URL` from environment variables and sets connection limits.

### 6. `documents.rs`
**Purpose:** The core business logic for document management.
- **Upload (`upload_document`):**
    - Receives multipart form data (file + `exporterId`).
    - Encrypts the file using `crypto.rs`.
    - Uploads encrypted data to IPFS using `ipfs.rs`.
    - Registers the document on the blockchain.
    - Saves metadata (CID, IV, Exporter ID, etc.) to PostgreSQL.
- **List (`list_documents`):**
    - Returns documents based on visibility rules:
        - **Importers:** See only their own documents.
        - **Exporters:** See only documents assigned to them.
        - **Banks:** See all documents.
- **Download (`download_document`):**
    - Fetches encrypted data from IPFS.
    - Decrypts it using the stored IV.
    - Returns the file to the user (blocked for Importers).
- **Workflow Actions:**
    - `review_document`: Updates status to `REVIEWED` (Importer Bank only).
    - `approve_document`: Updates status to `APPROVED` (Exporter Bank only).
    - `reject_document`: Updates status to `REJECTED` (Exporter Bank only).

### 7. `ipfs.rs`
**Purpose:** Handles interaction with the IPFS node.
- **Add:** `add_to_ipfs` sends raw bytes (encrypted) to the IPFS node via HTTP API (`/api/v0/add`).
- **Cat:** `cat_from_ipfs` retrieves the content of a file given its CID (`/api/v0/cat`).

### 8. `models.rs`
**Purpose:** Defines data structures that map to database tables.
- **Enums:** `Role` (IMPORTER, EXPORTER, etc.) and `DocumentStatus` (SUBMITTED, APPROVED, etc.).
- **Structs:**
    - `User`: Maps to the `"User"` table.
    - `Document`: Maps to the `"Document"` table, including fields like `cid`, `iv`, `exporterId`, and blockchain metadata.

### 9. `schema.rs`
**Purpose:** Database schema management.
- **Initialization:** `init_schema` runs on startup.
- **Tables & Types:** Creates types (`Role`, `DocumentStatus`) and tables (`User`, `Document`) if they don't exist.
- **Seeding:** Automatically inserts default users (Importer Bank, Exporter Bank) if they don't exist.
- **Migrations:** Handles schema updates (e.g., adding `exporterId` column).

## Architecture Summary

1.  **Request Flow:** Client -> Nginx/Frontend -> Backend (`main.rs`) -> Route Handler (`documents.rs`).
2.  **Data Flow (Upload):**
    - File -> Encrypt (`crypto.rs`) -> IPFS (`ipfs.rs`).
    - Metadata -> PostgreSQL (`db.rs`).
    - Hash -> Blockchain (`blockchain.rs`).
3.  **Security:**
    - Files are encrypted at rest (IPFS).
    - Metadata is secured in PostgreSQL.
    - Integrity is verified via Blockchain.
    - Access is controlled via Role-based checks (`auth.rs` logic in handlers).
