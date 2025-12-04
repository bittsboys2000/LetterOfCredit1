# Letter of Credit Platform - System Architecture & Workflow

## 1. System Overview
**Letter of Credit Platform** is a secure document management system for international trade, facilitating secure document exchange between Importers, Exporters, and their respective Banks.

### Technology Stack
- **Frontend**: Next.js 15 (App Router), Tailwind CSS, Lucide React
- **Backend**: Rust (Actix Web), Tokio (Async Runtime)
- **Database**: PostgreSQL (Metadata storage)
- **Storage**: IPFS (InterPlanetary File System) for encrypted file blobs
- **Blockchain**: Hyperledger Besu (Private Ethereum Network) for audit trails
- **Security**: AES-256-CBC Encryption, Iron Session Authentication

---

## 2. Core Workflows

### A. Authentication & Access Control
The system implements strict Role-Based Access Control (RBAC).

**Roles:**
- **IMPORTER**: Uploads documents, selects Exporter. Can only view own uploads.
- **EXPORTER**: Views and downloads documents assigned to them.
- **IMPORTER_BANK**: Reviews documents from Importers.
- **EXPORTER_BANK**: Approves or Rejects documents.

**Default Bank Users (Seeded):**
- **Importer Bank**: `Importerbank@sbi.in` (State bank of India)
- **Exporter Bank**: `Exporterbank@worldbank.in` (World Bank)

### B. Secure Document Upload (Importer Only)
1. **Initiation**: Importer logs in and selects a file.
2. **Exporter Selection**: Importer **MUST** select a registered Exporter from the dropdown.
3. **Encryption & Storage**:
   - Backend generates IV and encrypts file (AES-256).
   - Encrypted blob uploaded to IPFS (returns CID).
   - Hash registered on Blockchain.
   - Metadata (including `exporterId`) stored in PostgreSQL.

### C. Document Visibility & Retrieval
- **Importers**: View only documents they uploaded.
- **Exporters**: View only documents where they are the selected `exporterId`.
- **Banks**: View all documents for processing.

**Download Restriction:**
- **Importers** are **restricted** from downloading documents (View Only).
- **Exporters** and **Banks** can download decrypted files.

---

## 3. Database Schema

```mermaid
erDiagram
    User ||--o{ Document : "uploads"
    User ||--o{ Document : "assigned_to"
    
    User {
        string id PK
        string email
        string role "IMPORTER | EXPORTER | BANKS"
    }

    Document {
        string id PK
        string cid "IPFS Hash"
        string iv "Encryption IV"
        string userId FK "Uploader (Importer)"
        string exporterId FK "Assigned Exporter"
        string status "SUBMITTED | REVIEWED | APPROVED"
    }
```

## 4. Blockchain Integration
- **Network**: Hyperledger Besu (IBFT 2.0 PoA).
- **Smart Contract**: `LCRegistry` records document hashes and status updates.
- **Audit Trail**: Every upload and status change is immutable on-chain.
