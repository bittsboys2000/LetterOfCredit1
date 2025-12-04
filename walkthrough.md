# Registration Error Fixed

## Problem Summary

The registration endpoint was returning a **500 Internal Server Error** with the message:
```
POST http://localhost:3000/api/auth/register 500 (Internal Server Error)
```

## Root Cause

The Next.js frontend was running inside a Docker container, but all API routes and the Next.js rewrite configuration were trying to connect to `localhost:8080` to reach the Rust backend. From inside a Docker container, `localhost` refers to the container itself, not the host machine where the backend was running.

**Error in logs:**
```
Error: connect ECONNREFUSED 127.0.0.1:8080
```

## Solution

Updated all references from `localhost:8080` to `host.docker.internal:8080` to allow the Docker container to reach the host machine's backend service.

### Files Modified

#### 1. [next.config.ts](file:///c:/FINAL%20BITS/LetterOfCredit1/next.config.ts)
Changed the rewrite destination:
```diff
-        destination: 'http://localhost:8080/api/:path*',
+        destination: 'http://host.docker.internal:8080/api/:path*',
```

#### 2. [app/api/auth/register/route.ts](file:///c:/FINAL%20BITS/LetterOfCredit1/app/api/auth/register/route.ts)
```diff
-    const res = await fetch('http://localhost:8080/api/auth/register', {
+    const res = await fetch('http://host.docker.internal:8080/api/auth/register', {
```

#### 3. [app/api/auth/login/route.ts](file:///c:/FINAL%20BITS/LetterOfCredit1/app/api/auth/login/route.ts)
```diff
-    const res = await fetch('http://localhost:8080/api/auth/login', {
+    const res = await fetch('http://host.docker.internal:8080/api/auth/login', {
```

#### 4. [app/api/users/customers/route.ts](file:///c:/FINAL%20BITS/LetterOfCredit1/app/api/users/customers/route.ts)
```diff
-    const res = await fetch('http://localhost:8080/api/users/customers');
+    const res = await fetch('http://host.docker.internal:8080/api/users/customers');
```

## Verification

### Successful Registration Test

Tested registration with the following data:
- **Name:** John Doe
- **Email:** john@example.com
- **Password:** password123
- **Role:** Importer

**Result:** ✅ Success! User was redirected to login page with message "Registration successful! Please log in."

![Registration Success](file:///C:/Users/USER/.gemini/antigravity/brain/d3749d2a-bb77-4666-9123-b17af9b52d12/registration_final_attempt_1764787838886.png)

### Backend Logs Confirmation

The backend successfully received and processed the registration request:
```
[REGISTER PROXY] Forwarding to backend: {
  name: 'John Doe',
  email: 'john@example.com',
  password: 'password123',
  role: 'IMPORTER'
}
```

## Additional Notes

### Upload Functionality

The same fix applies to all API endpoints, including document uploads. The upload endpoint will now be able to reach the backend at `host.docker.internal:8080`.

### Why `host.docker.internal`?

- `host.docker.internal` is a special DNS name that Docker provides to containers
- It resolves to the host machine's IP address
- This allows containers to access services running on the host
- It works on Windows, macOS, and Linux (Docker 20.10+)

## Current System Status

All services are running correctly:

| Service | Status | Location |
|---------|--------|----------|
| Frontend (Next.js) | ✅ Running | Docker container, port 3000 |
| Backend (Rust/Actix) | ✅ Running | Host machine, port 8080 |
| PostgreSQL | ✅ Running | Docker container, port 5433 |
| IPFS | ✅ Running | Docker container, ports 5002, 8081 |
| Besu Blockchain | ✅ Running | Docker container, port 8545 |
| Smart Contract | ✅ Deployed | `0x9a8c15a0383F69Bd2265Fbfc8c5112401EC7FAdD` |


## Additional Fixes

### 1. Upload Failure (500 Error)

**Problem:** File uploads were failing with a 500 Internal Server Error.
**Root Cause:** The backend panicked with `Invalid key or IV length`. The `ENCRYPTION_KEY` in `.env` was a 64-character hex string, but the Rust code expected a 32-byte key (32 characters).
**Solution:** Updated `backend/.env` with a valid 32-character encryption key.

### 2. Application Renaming

**Problem:** The application was titled "Smart Document Exchange" instead of "Letter of Credit Platform".
**Solution:** Updated the following files to reflect the new name:
- `app/layout.tsx` (Metadata title)
- `app/page.tsx` (Main header)
- `app/login/page.tsx` (Login subtitle)
- `app/register/page.tsx` (Register subtitle)

**Verification:**
- Browser screenshots confirm the title change.
- Backend logs confirm successful startup without encryption errors.

![Homepage Title](file:///C:/Users/USER/.gemini/antigravity/brain/d3749d2a-bb77-4666-9123-b17af9b52d12/homepage_final_1764789569582.png)


### 3. Data Persistence

**Problem:** User data and documents were lost every time the backend restarted.
**Root Cause:** `backend/src/schema.rs` contained `DROP TABLE` statements that executed on every startup.
**Solution:** Modified `init_schema` to use `CREATE TABLE IF NOT EXISTS` and handle existing types gracefully. Data now persists across restarts.

### 4. Remove Download for Importer

**Problem:** Importers should not be able to download documents.
**Solution:**
- **Frontend:** Updated `components/DocumentList.tsx` to hide the "Download" button for users with `IMPORTER` role.
- **Backend:** Updated `backend/src/documents.rs` to return `403 Forbidden` if an Importer attempts to access the download endpoint.

### 5. Bank Defaults and Exporter Selection

**Default Users:**
- **Importer Bank:** `Importerbank@sbi.in` / `password123` (Name: State bank of India)
- **Exporter Bank:** `Exporterbank@worldbank.in` / `passwordpassword` (Name: World Bank)
- These users are seeded automatically on startup.
- Registration for Bank roles is disabled.

**Exporter Selection:**
- Importers must select an Exporter from a dropdown when uploading a document.
- This links the document to the specific Exporter.

### 6. Visibility Rules

- **Importers:** Can only see documents they uploaded.
- **Exporters:** Can only see documents assigned to them (via the selection above).
- **Banks:** Can see all documents (for review/approval workflow).

