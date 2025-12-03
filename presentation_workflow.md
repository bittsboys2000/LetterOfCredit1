# Secure Docs Exchange - System Architecture & Workflow

## 1. System Overview
**Secure Docs Exchange** is a secure document management platform designed for financial institutions to share sensitive documents with customers. It features end-to-end encryption, decentralized storage (IPFS), and role-based access control.

### Technology Stack
- **Frontend**: Next.js 15 (App Router), Tailwind CSS, Lucide React
- **Backend**: Rust (Actix Web), Tokio (Async Runtime)
- **Database**: PostgreSQL (Metadata storage)
- **Storage**: IPFS (InterPlanetary File System) for encrypted file blobs
- **Security**: AES-256-CBC Encryption, Iron Session Authentication

---

## 2. Core Workflows

### A. Authentication & Access Control
The system implements a strict Role-Based Access Control (RBAC) model.
- **Bank Users**: Can upload documents and view all system files.
- **Customer Users**: Can only view documents specifically shared with them.

**Flow:**
1. User logs in via Next.js frontend.
2. Session is managed via `iron-session` (encrypted cookies).
3. API requests to the backend include `x-user-id` and `x-user-role` headers for authorization.

### B. Secure Document Upload (Bank Only)
This workflow ensures files are never stored in plain text.

```mermaid
sequenceDiagram
    participant U as Bank User
    participant FE as Frontend (Next.js)
    participant BE as Backend (Rust)
    participant DB as Database (PostgreSQL)
    participant IPFS as IPFS Node

    U->>FE: Selects File & Customer
    FE->>BE: POST /api/documents/upload (Multipart)
    Note over BE: Generate IV & Encrypt (AES-256)
    BE->>IPFS: Upload Encrypted Blob
    IPFS-->>BE: Return CID
    BE->>DB: Insert Metadata (ID, CID, IV, Owner)
    DB-->>BE: Success
    BE-->>FE: Return Document Object
    FE-->>U: Show Success Message
```

1. **Initiation**: Bank user selects a file and a target Customer.
2. **Transmission**: File is sent to Rust backend via Multipart Stream.
3. **Encryption**:
   - Backend generates a unique Initialization Vector (IV).
   - File content is encrypted using **AES-256-CBC**.
4. **Storage**:
   - Encrypted blob is uploaded to **IPFS**, returning a Content Identifier (CID).
5. **Metadata Persistence**:
   - Database stores: `Document ID`, `CID`, `IV`, `MIME Type`, `Owner ID`, `Customer ID`.
   - *Note: The actual file content is never stored in the database.*

### C. Document Retrieval & Decryption
Allows authorized users to view documents securely.

```mermaid
sequenceDiagram
    participant U as User (Bank/Customer)
    participant FE as Frontend
    participant BE as Backend
    participant DB as Database
    participant IPFS as IPFS Node

    U->>FE: Click Download/View
    FE->>BE: GET /api/documents/{id}/download
    BE->>DB: Fetch Metadata (CID, IV)
    DB-->>BE: Return Metadata
    BE->>BE: Verify Access Rights
    BE->>IPFS: Fetch Encrypted Blob (CID)
    IPFS-->>BE: Return Encrypted Data
    BE->>BE: Decrypt (AES-256) using IV
    BE-->>FE: Stream Decrypted File
    FE-->>U: Prompt Download / Display
```

1. **Request**: User requests a document download.
2. **Verification**: Backend checks if the user is the owner (Bank) or the intended recipient (Customer).
3. **Retrieval**:
   - Backend fetches the *encrypted* blob from IPFS using the CID.
4. **Decryption**:
   - System retrieves the unique **IV** from the database.
   - Content is decrypted in-memory using the stored key.
5. **Delivery**: Decrypted file is streamed to the client (Browser).

---

## 3. Database Schema
The application uses a relational model to track ownership and encryption keys.

```mermaid
erDiagram
    User ||--o{ Document : "uploads"
    User ||--o{ Document : "receives"
    
    User {
        string id PK
        string email
        string role "BANK | CUSTOMER"
    }

    Document {
        string id PK
        string cid "IPFS Hash"
        string iv "Encryption IV"
        string userId FK "Uploader"
        string customerId FK "Recipient"
    }
```

## 4. Security Features
- **Zero-Knowledge Storage**: The storage provider (IPFS) only holds encrypted data. Without the database (holding IVs and ownership mapping), the files are unreadable.
- **Immutable History**: IPFS CIDs are immutable; any change to a file results in a new CID.
- **Session Security**: HttpOnly, Secure cookies prevent XSS attacks from hijacking sessions.
