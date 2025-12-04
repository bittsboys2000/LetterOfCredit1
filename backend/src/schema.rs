use bcrypt::{hash, DEFAULT_COST};
use sqlx::postgres::PgPool;

pub async fn init_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
    // Create Role type if not exists
    let create_role_type = r#"
    DO $$ BEGIN
        CREATE TYPE "Role" AS ENUM ('IMPORTER', 'IMPORTER_BANK', 'EXPORTER', 'EXPORTER_BANK');
    EXCEPTION
        WHEN duplicate_object THEN null;
    END $$;
    "#;

    sqlx::query(create_role_type).execute(pool).await?;

    // Create DocumentStatus type if not exists
    let create_status_type = r#"
    DO $$ BEGIN
        CREATE TYPE "DocumentStatus" AS ENUM ('SUBMITTED', 'REVIEWED', 'APPROVED', 'REJECTED');
    EXCEPTION
        WHEN duplicate_object THEN null;
    END $$;
    "#;

    sqlx::query(create_status_type).execute(pool).await?;

    // Create User table if not exists
    let create_user_table = r#"
    CREATE TABLE IF NOT EXISTS "User" (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        email TEXT UNIQUE NOT NULL,
        password TEXT NOT NULL,
        role "Role" NOT NULL,
        "createdAt" TIMESTAMP NOT NULL DEFAULT NOW()
    );
    "#;

    sqlx::query(create_user_table).execute(pool).await?;

    // Create Document table if not exists
    let create_document_table = r#"
    CREATE TABLE IF NOT EXISTS "Document" (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        cid TEXT NOT NULL,
        iv TEXT NOT NULL,
        "mimeType" TEXT NOT NULL,
        size INTEGER NOT NULL,
        "createdAt" TIMESTAMP NOT NULL DEFAULT NOW(),
        "userId" TEXT NOT NULL,

        "blockchainTxHash" VARCHAR(66),
        "blockchainVerified" BOOLEAN DEFAULT FALSE,
        status "DocumentStatus" DEFAULT 'SUBMITTED',
        "reviewedBy" TEXT,
        "reviewedAt" TIMESTAMP,
        "approvedBy" TEXT,
        "approvedAt" TIMESTAMP,
        FOREIGN KEY ("userId") REFERENCES "User"(id)
    );
    "#;

    sqlx::query(create_document_table).execute(pool).await?;

    // Add exporterId column if not exists
    let add_exporter_id = r#"
    ALTER TABLE "Document" ADD COLUMN IF NOT EXISTS "exporterId" TEXT;
    "#;
    sqlx::query(add_exporter_id).execute(pool).await?;

    // Seed Default Users
    // Importer Bank
    let importer_bank_pass = hash("password123", DEFAULT_COST).unwrap_or("password123".to_string());
    let seed_importer_bank = r#"
    INSERT INTO "User" (id, name, email, password, role)
    VALUES ($1, $2, $3, $4, 'IMPORTER_BANK'::"Role")
    ON CONFLICT (email) DO NOTHING;
    "#;
    sqlx::query(seed_importer_bank)
        .bind(uuid::Uuid::new_v4().to_string())
        .bind("State bank of India")
        .bind("Importerbank@sbi.in")
        .bind(&importer_bank_pass)
        .execute(pool)
        .await?;

    // Exporter Bank
    let exporter_bank_pass =
        hash("passwordpassword", DEFAULT_COST).unwrap_or("passwordpassword".to_string());
    let seed_exporter_bank = r#"
    INSERT INTO "User" (id, name, email, password, role)
    VALUES ($1, $2, $3, $4, 'EXPORTER_BANK'::"Role")
    ON CONFLICT (email) DO NOTHING;
    "#;
    sqlx::query(seed_exporter_bank)
        .bind(uuid::Uuid::new_v4().to_string())
        .bind("World Bank")
        .bind("Exporterbank@worldbank.in")
        .bind(&exporter_bank_pass)
        .execute(pool)
        .await?;

    Ok(())
}
