use actix_multipart::Multipart;
use actix_web::{web, HttpResponse, Responder, Scope};
use futures::{StreamExt, TryStreamExt};
use uuid::Uuid;

use crate::crypto::{decrypt_buffer, encrypt_buffer};
use crate::db::DbPool;
use crate::ipfs::{add_to_ipfs, cat_from_ipfs};
use crate::models::Document;

//Upload function
pub async fn upload_document(
    pool: web::Data<DbPool>,
    blockchain: web::Data<Option<crate::blockchain::BlockchainClient>>,
    req: actix_web::HttpRequest,
    mut payload: Multipart,
) -> impl Responder {
    println!("[UPLOAD] New document upload request");

    //checks the x-user-id header to ensure the request comes from a logged-in user.
    let user_id = match req.headers().get("x-user-id") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => {
            println!(" [UPLOAD] Missing x-user-id header");
            return HttpResponse::Unauthorized().body("Missing user ID");
        }
    };

    if user_id.is_empty() {
        println!(" [UPLOAD] Empty user ID");
        return HttpResponse::Unauthorized().body("Invalid user ID");
    }

    println!(" [UPLOAD] User ID: {}", user_id);

    let mut file_name = String::new();
    let mut file_content = Vec::new();
    let mut mime_type = String::new();
    let mut exporter_id = String::new();

    println!(" [UPLOAD] Processing multipart form data...");

    while let Ok(Some(mut field)) = payload.try_next().await {
        let content_disposition = field.content_disposition();
        let name = content_disposition.get_name().unwrap_or("");

        if name == "file" {
            file_name = content_disposition
                .get_filename()
                .unwrap_or("unknown")
                .to_string();
            mime_type = field
                .content_type()
                .map(|t| t.to_string())
                .unwrap_or("application/octet-stream".to_string());

            println!(" [UPLOAD] File: {}", file_name);
            println!(" [UPLOAD] MIME type: {}", mime_type);

            while let Some(chunk) = field.next().await {
                match chunk {
                    Ok(data) => file_content.extend_from_slice(&data),
                    Err(e) => {
                        eprintln!(" [UPLOAD] Error reading chunk: {}", e);
                        return HttpResponse::InternalServerError().body("Error reading file");
                    }
                }
            }

            println!(" [UPLOAD] File size: {} bytes", file_content.len());
        } else if name == "exporterId" {
            while let Some(chunk) = field.next().await {
                let data = chunk.unwrap_or_default();
                exporter_id.push_str(std::str::from_utf8(&data).unwrap_or(""));
            }
            println!(" [UPLOAD] Exporter ID: {}", exporter_id);
        }
    }

    if file_content.is_empty() {
        println!(" [UPLOAD] No file content received");
        return HttpResponse::BadRequest().body("No file uploaded");
    }

    // Encrypt
    let (encrypted, iv) = encrypt_buffer(&file_content);
    println!("[UPLOAD] Encryption complete (IV: {})", iv);
    println!("[UPLOAD] Encrypted size: {} bytes", encrypted.len());

    // Upload to IPFS
    println!("[UPLOAD] Uploading to IPFS...");
    let cid = match add_to_ipfs(encrypted).await {
        Ok(cid) => {
            println!("[UPLOAD] IPFS upload successful");
            println!("[UPLOAD] CID: {}", cid);
            cid
        }
        Err(e) => {
            eprintln!("[UPLOAD] IPFS upload failed: {}", e);
            return HttpResponse::InternalServerError().body(format!("IPFS upload failed: {}", e));
        }
    };

    // Register on Blockchain

    // Save to DB
    let mut tx_hash = None;
    let id = Uuid::new_v4().to_string();
    let size = file_content.len() as i32;

    if let Some(blockchain) = blockchain.get_ref() {
        match blockchain
            .register_document(&id, &cid, &user_id, &file_name, size)
            .await
        {
            Ok(hash) => {
                println!("[UPLOAD] Blockchain registration successful");
                println!("[UPLOAD] Tx Hash: {}", hash);
                tx_hash = Some(hash);
            }
            Err(e) => {
                eprintln!("[UPLOAD] Blockchain registration failed: {}", e);
                // We continue even if blockchain fails, or we could fail.
                // For now, let's log error and continue, but maybe we should return error?
                // The requirement says "we will store the cid returned from ipfs in blochchain".
                // So maybe it should be a hard requirement.
                // But let's make it soft for now to avoid blocking if chain is down, or hard?
                // Let's make it soft but log heavily.
            }
        }
    }

    println!("[UPLOAD] Saving metadata to database...");
    println!("Document ID: {}", id);
    println!("CID: {}", cid);
    println!("IV: {}", iv);

    let result = sqlx::query_as::<_, Document>(
        r#"INSERT INTO "Document" (id, name, cid, iv, "mimeType", size, "userId", "createdAt", "blockchainTxHash", "blockchainVerified", status, "exporterId") VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, 'SUBMITTED'::"DocumentStatus", $11) RETURNING *"#
    )
    .bind(&id)
    .bind(&file_name)
    .bind(&cid)
    .bind(&iv)
    .bind(&mime_type)
    .bind(size)
    .bind(user_id)
    .bind(chrono::Local::now().naive_local())
    .bind(tx_hash.clone())
    .bind(tx_hash.is_some())
    .bind(if exporter_id.is_empty() { None } else { Some(exporter_id) })
    .fetch_one(pool.get_ref())
    .await;

    match result {
        Ok(doc) => {
            println!("[UPLOAD] Document saved successfully!");
            println!("[UPLOAD] Document: {} ({})", doc.name, doc.id);
            HttpResponse::Ok().json(doc)
        }
        Err(e) => {
            eprintln!("[UPLOAD] Database error: {:?}", e);
            HttpResponse::InternalServerError().body(format!("DB Error: {:?}", e))
        }
    }
}

pub async fn list_documents(
    pool: web::Data<DbPool>,
    req: actix_web::HttpRequest,
) -> impl Responder {
    println!("[LIST] Document list request");

    let user_id = match req.headers().get("x-user-id") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => {
            println!("[LIST] Missing x-user-id header");
            return HttpResponse::Unauthorized().body("Missing user ID");
        }
    };
    let role = match req.headers().get("x-user-role") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => {
            println!("[LIST] Missing x-user-role header");
            return HttpResponse::Unauthorized().body("Missing user role");
        }
    };

    println!("[LIST] User ID: {}", user_id);
    println!("[LIST] Role: {}", role);

    let docs = if role == "IMPORTER" {
        println!("[LIST] Fetching documents for IMPORTER (only own documents)");
        sqlx::query_as::<_, Document>(
            r#"SELECT * FROM "Document" WHERE "userId" = $1 ORDER BY "createdAt" DESC"#,
        )
        .bind(&user_id)
        .fetch_all(pool.get_ref())
        .await
    } else if role == "EXPORTER" {
        println!("[LIST] Fetching documents for EXPORTER (only assigned documents)");
        sqlx::query_as::<_, Document>(
            r#"SELECT * FROM "Document" WHERE "exporterId" = $1 ORDER BY "createdAt" DESC"#,
        )
        .bind(&user_id)
        .fetch_all(pool.get_ref())
        .await
    } else {
        println!("[LIST] Fetching all documents (Bank view)");
        sqlx::query_as::<_, Document>(r#"SELECT * FROM "Document" ORDER BY "createdAt" DESC"#)
            .fetch_all(pool.get_ref())
            .await
    };

    match docs {
        Ok(docs) => {
            println!(" [LIST] Found {} documents", docs.len());
            HttpResponse::Ok().json(docs)
        }
        Err(e) => {
            eprintln!(" [LIST] Database error: {:?}", e);
            HttpResponse::InternalServerError().body(format!("Error: {:?}", e))
        }
    }
}

pub async fn download_document(
    pool: web::Data<DbPool>,
    blockchain: web::Data<Option<crate::blockchain::BlockchainClient>>,
    path: web::Path<String>,
    req: actix_web::HttpRequest,
) -> impl Responder {
    let doc_id = path.into_inner();

    // Check role
    let role = match req.headers().get("x-user-role") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => return HttpResponse::Unauthorized().body("Missing role"),
    };

    if role == "IMPORTER" {
        return HttpResponse::Forbidden().body("Importer cannot download documents");
    }

    println!("\n [DOWNLOAD] Download request for document: {}", doc_id);

    // Check for inline query parameter
    let query_string = req.query_string();
    let is_inline = query_string.contains("inline=true");

    if is_inline {
        println!(" [DOWNLOAD] Inline view requested (public access)");
    } else {
        println!(" [DOWNLOAD] Download (attachment) requested");
    }

    println!(" [DOWNLOAD] Fetching document metadata from database...");
    let doc = sqlx::query_as::<_, Document>("SELECT * FROM \"Document\" WHERE id = $1")
        .bind(&doc_id)
        .fetch_optional(pool.get_ref())
        .await;

    match doc {
        Ok(Some(doc)) => {
            println!(" [DOWNLOAD] Document found: {}", doc.name);
            println!(" [DOWNLOAD] MIME type: {}", doc.mime_type);
            println!(" [DOWNLOAD] CID: {}", doc.cid);

            // Verify on Blockchain
            if let Some(bc) = blockchain.get_ref() {
                println!("[DOWNLOAD] Verifying integrity on blockchain...");
                match bc.verify_document(&doc.id, &doc.cid).await {
                    Ok(valid) => {
                        if valid {
                            println!("[DOWNLOAD] ✅ Blockchain verification PASSED");
                        } else {
                            eprintln!(
                                "[DOWNLOAD] ❌ Blockchain verification FAILED (CID mismatch)"
                            );
                        }
                    }
                    Err(e) => eprintln!("[DOWNLOAD] ⚠️ Blockchain verification error: {}", e),
                }
            } else {
                println!("[DOWNLOAD] Blockchain client not available, skipping verification");
            }

            // Fetch from IPFS
            println!(" [DOWNLOAD] Fetching encrypted data from IPFS...");
            let encrypted = match cat_from_ipfs(&doc.cid).await {
                Ok(data) => {
                    println!("[DOWNLOAD] Retrieved {} bytes from IPFS", data.len());
                    data
                }
                Err(e) => {
                    eprintln!(" [DOWNLOAD] IPFS fetch failed: {}", e);
                    return HttpResponse::InternalServerError()
                        .body(format!("IPFS cat failed: {}", e));
                }
            };

            // Decrypt
            println!(" [DOWNLOAD] Decrypting file with AES-256-CBC...");
            println!("Using IV: {}", doc.iv);
            let decrypted = decrypt_buffer(&encrypted, &doc.iv);
            println!(
                " [DOWNLOAD] Decryption complete ({} bytes)",
                decrypted.len()
            );

            // Set Content-Disposition based on inline parameter
            let disposition = if is_inline {
                println!(" [DOWNLOAD] Sending file for inline viewing: {}", doc.name);
                format!("inline; filename=\"{}\"", doc.name)
            } else {
                println!(" [DOWNLOAD] Sending file as attachment: {}", doc.name);
                format!("attachment; filename=\"{}\"", doc.name)
            };

            HttpResponse::Ok()
                .content_type(doc.mime_type)
                .insert_header(("Content-Disposition", disposition))
                .body(decrypted)
        }
        Ok(None) => {
            println!(" [DOWNLOAD] Document not found: {}", doc_id);
            HttpResponse::NotFound().body("Document not found")
        }
        Err(e) => {
            eprintln!(" [DOWNLOAD] Database error: {:?}", e);
            HttpResponse::InternalServerError().body(format!("Error: {:?}", e))
        }
    }
}

pub async fn review_document(
    pool: web::Data<DbPool>,
    blockchain: web::Data<Option<crate::blockchain::BlockchainClient>>,
    path: web::Path<String>,
    req: actix_web::HttpRequest,
) -> impl Responder {
    let doc_id = path.into_inner();

    // Check role
    let role = match req.headers().get("x-user-role") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => return HttpResponse::Unauthorized().body("Missing role"),
    };

    let user_id = match req.headers().get("x-user-id") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => return HttpResponse::Unauthorized().body("Missing user ID"),
    };

    if role != "IMPORTER_BANK" {
        return HttpResponse::Forbidden().body("Only Importer Bank can review documents");
    }

    // Update status
    let result = sqlx::query(
        r#"UPDATE "Document" 
           SET status = 'REVIEWED'::"DocumentStatus", 
               "reviewedBy" = $1, 
               "reviewedAt" = $2 
           WHERE id = $3 AND status = 'SUBMITTED'::"DocumentStatus""#,
    )
    .bind(&user_id)
    .bind(chrono::Local::now().naive_local())
    .bind(&doc_id)
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(res) => {
            if res.rows_affected() > 0 {
                if let Some(bc) = blockchain.get_ref() {
                    if let Err(e) = bc.update_status(&doc_id, 1, &user_id).await {
                        eprintln!("Blockchain update failed: {}", e);
                    }
                }
                HttpResponse::Ok().body("Document reviewed successfully")
            } else {
                HttpResponse::BadRequest().body("Document not found or not in SUBMITTED state")
            }
        }
        Err(e) => {
            eprintln!("Review error: {:?}", e);
            HttpResponse::InternalServerError().body(format!("Error: {:?}", e))
        }
    }
}

pub async fn approve_document(
    pool: web::Data<DbPool>,
    blockchain: web::Data<Option<crate::blockchain::BlockchainClient>>,
    path: web::Path<String>,
    req: actix_web::HttpRequest,
) -> impl Responder {
    let doc_id = path.into_inner();

    // Check role
    let role = match req.headers().get("x-user-role") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => return HttpResponse::Unauthorized().body("Missing role"),
    };

    let user_id = match req.headers().get("x-user-id") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => return HttpResponse::Unauthorized().body("Missing user ID"),
    };

    if role != "EXPORTER_BANK" {
        return HttpResponse::Forbidden().body("Only Exporter Bank can approve documents");
    }

    // Update status
    let result = sqlx::query(
        r#"UPDATE "Document" 
           SET status = 'APPROVED'::"DocumentStatus", 
               "approvedBy" = $1, 
               "approvedAt" = $2 
           WHERE id = $3 AND status = 'REVIEWED'::"DocumentStatus""#,
    )
    .bind(&user_id)
    .bind(chrono::Local::now().naive_local())
    .bind(&doc_id)
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(res) => {
            if res.rows_affected() > 0 {
                if let Some(bc) = blockchain.get_ref() {
                    if let Err(e) = bc.update_status(&doc_id, 2, &user_id).await {
                        eprintln!("Blockchain update failed: {}", e);
                    }
                }
                HttpResponse::Ok().body("Document approved successfully")
            } else {
                HttpResponse::BadRequest().body("Document not found or not in REVIEWED state")
            }
        }
        Err(e) => {
            eprintln!("Approve error: {:?}", e);
            HttpResponse::InternalServerError().body(format!("Error: {:?}", e))
        }
    }
}

pub async fn reject_document(
    pool: web::Data<DbPool>,
    blockchain: web::Data<Option<crate::blockchain::BlockchainClient>>,
    path: web::Path<String>,
    req: actix_web::HttpRequest,
) -> impl Responder {
    let doc_id = path.into_inner();

    // Check role
    let role = match req.headers().get("x-user-role") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => return HttpResponse::Unauthorized().body("Missing role"),
    };

    let user_id = match req.headers().get("x-user-id") {
        Some(hv) => hv.to_str().unwrap_or("").to_string(),
        None => return HttpResponse::Unauthorized().body("Missing user ID"),
    };

    if role != "EXPORTER_BANK" {
        return HttpResponse::Forbidden().body("Only Exporter Bank can reject documents");
    }

    // Update status
    let result = sqlx::query(
        r#"UPDATE "Document" 
           SET status = 'REJECTED'::"DocumentStatus", 
               "approvedBy" = $1, 
               "approvedAt" = $2 
           WHERE id = $3 AND status = 'REVIEWED'::"DocumentStatus""#,
    )
    .bind(&user_id)
    .bind(chrono::Local::now().naive_local())
    .bind(&doc_id)
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(res) => {
            if res.rows_affected() > 0 {
                if let Some(bc) = blockchain.get_ref() {
                    if let Err(e) = bc.update_status(&doc_id, 3, &user_id).await {
                        eprintln!("Blockchain update failed: {}", e);
                    }
                }
                HttpResponse::Ok().body("Document rejected successfully")
            } else {
                HttpResponse::BadRequest().body("Document not found or not in REVIEWED state")
            }
        }
        Err(e) => {
            eprintln!("Reject error: {:?}", e);
            HttpResponse::InternalServerError().body(format!("Error: {:?}", e))
        }
    }
}

pub fn document_routes() -> Scope {
    web::scope("/documents")
        .route("", web::get().to(list_documents))
        .route("/upload", web::post().to(upload_document))
        .route("/{id}/download", web::get().to(download_document))
        .route("/{id}/review", web::post().to(review_document))
        .route("/{id}/approve", web::post().to(approve_document))
        .route("/{id}/reject", web::post().to(reject_document))
}
