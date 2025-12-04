# Smart Document Exchange - Letter of Credit Platform

## Executive Summary

The **Smart Document Exchange** is a blockchain-powered platform designed to digitize and streamline the **Letter of Credit (L/C) approval workflow** in international trade. It provides a secure, transparent, and auditable system for managing trade documents between importers, exporters, and their respective banks.

## Business Context

### What is a Letter of Credit?

A Letter of Credit is a financial instrument used in international trade where a bank guarantees payment to an exporter on behalf of an importer, provided the exporter meets specific conditions (usually document submission). It reduces risk for both parties in cross-border transactions.

### Traditional L/C Challenges

1. **Paper-based processes** - Slow, error-prone, and expensive
2. **Lack of transparency** - Difficult to track document status
3. **Document fraud** - Risk of tampered or forged documents
4. **Multiple intermediaries** - Banks, shipping companies, customs
5. **Long processing times** - Can take weeks for document verification

### How This Platform Solves These Problems

✅ **Digital document management** - Upload, store, and share documents electronically  
✅ **Blockchain verification** - Immutable proof of document authenticity  
✅ **Encrypted storage** - AES-256 encryption with decentralized IPFS storage  
✅ **Role-based workflow** - Automated approval process with clear responsibilities  
✅ **Audit trail** - Complete history of all document actions on the blockchain  
✅ **Real-time status** - Instant visibility into document approval status

---

## System Architecture

### High-Level Overview

```mermaid
graph TB
    subgraph "Frontend Layer"
        UI[Next.js Web Application<br/>Port 3000]
    end
    
    subgraph "Backend Layer"
        API[Rust/Actix-web API<br/>Port 8080]
    end
    
    subgraph "Data Layer"
        DB[(PostgreSQL Database<br/>Port 5433)]
        IPFS[IPFS Storage<br/>Ports 5002, 8081]
        BC[Hyperledger Besu<br/>Blockchain<br/>Port 8545]
    end
    
    UI -->|API Calls| API
    API -->|User & Document Metadata| DB
    API -->|Encrypted Files| IPFS
    API -->|Document Registry| BC
    
    style UI fill:#4CAF50
    style API fill:#2196F3
    style DB fill:#FF9800
    style IPFS fill:#9C27B0
    style BC fill:#F44336
```

### Technology Stack

| Component | Technology | Purpose |
|-----------|-----------|---------|
| **Frontend** | Next.js 16 (React 19) | Modern web UI with server-side rendering |
| **Backend** | Rust + Actix-web | High-performance, type-safe API server |
| **Database** | PostgreSQL 15 | Relational data storage for users & metadata |
| **File Storage** | IPFS (Kubo) | Decentralized, content-addressed storage |
| **Blockchain** | Hyperledger Besu | Private Ethereum blockchain for immutability |
| **Smart Contract** | Solidity 0.8 | Document registry and verification |
| **Encryption** | AES-256-CBC | End-to-end file encryption |
| **Authentication** | JWT + Iron Session | Secure user sessions |

---

## User Roles & Permissions

The platform supports **four distinct roles** in the L/C workflow:

### 1. 🏢 **Importer** (Buyer)
- **Uploads** trade documents (invoices, packing lists, etc.)
- **Views** all documents and their status
- **Initiates** the L/C process by submitting documents

### 2. 🏦 **Importer Bank** (Issuing Bank)
- **Reviews** documents submitted by the importer
- **Validates** document authenticity and completeness
- **Marks** documents as "REVIEWED" after verification
- Cannot approve/reject (only review)

### 3. 🚢 **Exporter** (Seller)
- **Views** all documents
- **Monitors** approval status
- Receives payment once documents are approved

### 4. 🏦 **Exporter Bank** (Advising/Confirming Bank)
- **Approves** or **Rejects** reviewed documents
- **Final authority** in the L/C workflow
- **Triggers** payment release upon approval

---

## Document Workflow

### State Machine

Documents progress through a strict state machine with role-based transitions:

```mermaid
stateDiagram-v2
    [*] --> SUBMITTED: Importer uploads document
    
    SUBMITTED --> REVIEWED: Importer Bank reviews
    REVIEWED --> APPROVED: Exporter Bank approves
    REVIEWED --> REJECTED: Exporter Bank rejects
    
    APPROVED --> [*]: Payment released
    REJECTED --> [*]: L/C cancelled
    
    note right of SUBMITTED
        Initial state
        Document encrypted & stored
        Blockchain registration
    end note
    
    note right of REVIEWED
        Importer Bank verified
        Document authenticity confirmed
    end note
    
    note right of APPROVED
        Final approval
        Payment can be released
        Trade completed
    end note
```

### Detailed Workflow Steps

#### Step 1: Document Upload (Importer)

1. **User Action**: Importer logs in and uploads a document (PDF, image, etc.)
2. **Backend Processing**:
   - Receives multipart file upload
   - Generates unique document ID (UUID)
   - **Encrypts** file using AES-256-CBC with random IV
   - **Uploads** encrypted file to IPFS → receives CID (Content Identifier)
   - **Registers** document on blockchain smart contract
   - **Saves** metadata to PostgreSQL database
3. **Result**: Document status = `SUBMITTED`

**Database Record:**
```json
{
  "id": "uuid-v4",
  "name": "commercial_invoice.pdf",
  "cid": "QmXyz...",  // IPFS content identifier
  "iv": "hex-encoded-initialization-vector",
  "mimeType": "application/pdf",
  "size": 524288,
  "userId": "importer-id",
  "status": "SUBMITTED",
  "blockchainTxHash": "0xabc...",
  "blockchainVerified": true
}
```

**Blockchain Record:**
```solidity
DocumentRecord {
    cid: "QmXyz...",
    documentId: "uuid-v4",
    userId: "importer-id",
    timestamp: 1733258400,
    fileName: "commercial_invoice.pdf",
    fileSize: 524288,
    status: SUBMITTED,
    reviewedBy: "",
    approvedBy: ""
}
```

#### Step 2: Document Review (Importer Bank)

1. **User Action**: Importer Bank clicks "Review" on a submitted document
2. **Backend Processing**:
   - Validates user role = `IMPORTER_BANK`
   - Validates document status = `SUBMITTED`
   - Updates database: `status = REVIEWED`, `reviewedBy = user_id`, `reviewedAt = now()`
   - Updates blockchain smart contract status
3. **Result**: Document status = `REVIEWED`

#### Step 3: Document Approval/Rejection (Exporter Bank)

1. **User Action**: Exporter Bank clicks "Approve" or "Reject"
2. **Backend Processing**:
   - Validates user role = `EXPORTER_BANK`
   - Validates document status = `REVIEWED`
   - Updates database: `status = APPROVED/REJECTED`, `approvedBy = user_id`, `approvedAt = now()`
   - Updates blockchain smart contract status
3. **Result**: Document status = `APPROVED` or `REJECTED`

#### Step 4: Document Download (All Roles)

1. **User Action**: Any authenticated user clicks "Download" or "View"
2. **Backend Processing**:
   - Fetches document metadata from database
   - Retrieves encrypted file from IPFS using CID
   - **Decrypts** file using stored IV
   - Returns decrypted file to user
3. **Result**: User receives original file

---

## Security Features

### 🔐 1. End-to-End Encryption

**Algorithm**: AES-256-CBC (Advanced Encryption Standard, 256-bit key, Cipher Block Chaining mode)

**Process**:
```
Original File → AES-256-CBC Encryption → Encrypted File → IPFS
                     ↓
              Random IV (Initialization Vector)
                     ↓
              Stored in Database
```

**Decryption**:
```
IPFS → Encrypted File → AES-256-CBC Decryption (using IV) → Original File
```

**Key Points**:
- Each file gets a unique random IV
- Encryption happens **before** IPFS upload
- Even if IPFS is compromised, files remain encrypted
- Only authorized users with database access can decrypt

### 🔗 2. Blockchain Immutability

**Smart Contract**: `DocumentRegistry.sol` deployed on Hyperledger Besu

**What's Stored on Blockchain**:
- Document ID
- IPFS CID (content hash)
- User ID (uploader)
- Timestamp
- File metadata (name, size)
- Status transitions (SUBMITTED → REVIEWED → APPROVED/REJECTED)
- Reviewer and approver IDs

**Benefits**:
- **Tamper-proof**: Once written, cannot be altered
- **Audit trail**: Complete history of all status changes
- **Verification**: Anyone can verify document authenticity using CID
- **Transparency**: All parties can see document lifecycle

**Smart Contract Functions**:
```solidity
registerDocument(docId, cid, userId, fileName, fileSize)
updateStatus(docId, newStatus, userId)
getDocument(docId) → returns full record
verifyCID(docId, cid) → returns true/false
```

### 🔑 3. Authentication & Authorization

**Authentication**: JWT (JSON Web Tokens) + Iron Session
- Users log in with email/password
- Backend verifies credentials (bcrypt password hashing)
- Issues JWT token stored in secure HTTP-only cookie
- Token contains: `userId`, `email`, `role`, `name`

**Authorization**: Role-Based Access Control (RBAC)
- Middleware extracts user role from JWT
- Each endpoint checks role permissions
- Example: Only `IMPORTER_BANK` can review, only `EXPORTER_BANK` can approve

### 🌐 4. IPFS Content Addressing

**Why IPFS?**
- **Decentralized**: No single point of failure
- **Content-addressed**: Files identified by cryptographic hash (CID)
- **Immutable**: Changing file content changes CID
- **Verifiable**: CID stored on blockchain proves file integrity

**CID Example**: `QmXoypizjW3WknFiJnKLwHCnL72vedxjQkDDP1mXWo6uco`

---

## API Endpoints

### Authentication

| Method | Endpoint | Description | Access |
|--------|----------|-------------|--------|
| POST | `/api/auth/register` | Create new user account | Public |
| POST | `/api/auth/login` | Login and get JWT token | Public |
| POST | `/api/auth/logout` | Logout and clear session | Authenticated |
| GET | `/api/auth/me` | Get current user info | Authenticated |

### Documents

| Method | Endpoint | Description | Access |
|--------|----------|-------------|--------|
| GET | `/api/documents` | List all documents | All authenticated users |
| POST | `/api/documents/upload` | Upload new document | Importer |
| GET | `/api/documents/{id}/download` | Download/view document | All authenticated users |
| POST | `/api/documents/{id}/review` | Mark as reviewed | Importer Bank only |
| POST | `/api/documents/{id}/approve` | Approve document | Exporter Bank only |
| POST | `/api/documents/{id}/reject` | Reject document | Exporter Bank only |

### Users

| Method | Endpoint | Description | Access |
|--------|----------|-------------|--------|
| GET | `/api/users/customers` | List all customers | All authenticated users |

---

## Database Schema

### User Table
```sql
CREATE TYPE "Role" AS ENUM ('IMPORTER', 'IMPORTER_BANK', 'EXPORTER', 'EXPORTER_BANK');

CREATE TABLE "User" (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT UNIQUE NOT NULL,
    password TEXT NOT NULL,  -- bcrypt hashed
    role "Role" NOT NULL,
    "createdAt" TIMESTAMP NOT NULL
);
```

### Document Table
```sql
CREATE TYPE "DocumentStatus" AS ENUM ('SUBMITTED', 'REVIEWED', 'APPROVED', 'REJECTED');

CREATE TABLE "Document" (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    cid TEXT NOT NULL,  -- IPFS content identifier
    iv TEXT NOT NULL,   -- AES encryption IV
    "mimeType" TEXT NOT NULL,
    size INTEGER NOT NULL,
    "userId" TEXT NOT NULL REFERENCES "User"(id),
    "createdAt" TIMESTAMP NOT NULL,
    "blockchainTxHash" TEXT,
    "blockchainVerified" BOOLEAN DEFAULT FALSE,
    status "DocumentStatus" DEFAULT 'SUBMITTED',
    "reviewedBy" TEXT,
    "reviewedAt" TIMESTAMP,
    "approvedBy" TEXT,
    "approvedAt" TIMESTAMP
);
```

---

## Deployment Architecture

### Current Setup (Development)

```
┌─────────────────────────────────────────────────────────────┐
│                        Host Machine                         │
│                                                             │
│  ┌──────────────────┐                                      │
│  │  Rust Backend    │                                      │
│  │  Port: 8080      │                                      │
│  └──────────────────┘                                      │
│                                                             │
│  ┌─────────────────────────────────────────────────────┐  │
│  │              Docker Containers                       │  │
│  │                                                      │  │
│  │  ┌──────────────┐  ┌──────────────┐  ┌───────────┐ │  │
│  │  │  Next.js     │  │  PostgreSQL  │  │   IPFS    │ │  │
│  │  │  Port: 3000  │  │  Port: 5433  │  │ 5002,8081 │ │  │
│  │  └──────────────┘  └──────────────┘  └───────────┘ │  │
│  │                                                      │  │
│  │  ┌──────────────┐                                   │  │
│  │  │  Besu Node   │                                   │  │
│  │  │  Port: 8545  │                                   │  │
│  │  └──────────────┘                                   │  │
│  └─────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────┘
```

**Network Configuration**:
- Frontend container uses `host.docker.internal:8080` to reach backend
- All Docker containers on `letterofcredit1_app-network` bridge network
- Services communicate via container names (e.g., `besu-node`, `secure-doc-postgres`)

---

## Key Features Summary

### ✨ For Importers
- Upload trade documents securely
- Track document status in real-time
- View complete audit history
- Download documents anytime

### ✨ For Importer Banks
- Review submitted documents
- Verify document authenticity via blockchain
- Mark documents as reviewed
- Maintain compliance records

### ✨ For Exporters
- Monitor L/C approval status
- Access approved documents
- Receive payment confirmation
- Track transaction history

### ✨ For Exporter Banks
- Final approval authority
- Approve or reject reviewed documents
- Trigger payment release
- Complete audit trail

---

## Smart Contract Details

**Contract Address**: `0x9a8c15a0383F69Bd2265Fbfc8c5112401EC7FAdD`  
**Blockchain**: Hyperledger Besu (Private Ethereum)  
**Consensus**: Dev mode (instant finality)

**Key Events**:
```solidity
event DocumentRegistered(
    string indexed documentId,
    string cid,
    string userId,
    uint256 timestamp
);

event DocumentStatusUpdated(
    string indexed documentId,
    DocumentStatus status,
    string updatedBy,
    uint256 timestamp
);
```

**Status Enum**:
```solidity
enum DocumentStatus {
    SUBMITTED,   // 0
    REVIEWED,    // 1
    APPROVED,    // 2
    REJECTED     // 3
}
```

---

## Future Enhancements

### Planned Features
- 📧 Email notifications for status changes
- 📊 Analytics dashboard for banks
- 🔍 Advanced search and filtering
- 📱 Mobile application
- 🌍 Multi-language support
- 💱 Integration with payment gateways
- 🤖 AI-powered document verification
- 📜 Digital signatures (PKI)

### Scalability Improvements
- IPFS cluster for redundancy
- Read replicas for PostgreSQL
- Redis caching layer
- Microservices architecture
- Kubernetes deployment

---

## Conclusion

The **Smart Document Exchange** platform revolutionizes the Letter of Credit process by combining:

1. **Modern Web Technologies** - Fast, responsive UI
2. **Blockchain Immutability** - Tamper-proof audit trail
3. **Decentralized Storage** - IPFS for reliability
4. **Enterprise Security** - AES-256 encryption
5. **Role-Based Workflow** - Clear responsibilities
6. **Real-Time Transparency** - Instant status updates

This creates a **secure, efficient, and transparent** system for international trade finance, reducing processing time from weeks to hours while maintaining the highest security standards.
