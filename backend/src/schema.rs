use sqlx::postgres::PgPool;

pub async fn init_schema(pool: &PgPool) -> Result<(), sqlx::Error> {
   
    // Drop old types and tables to recreate with new schema
    // Drop old types and tables to recreate with new schema
    sqlx::query(r#"DROP TABLE IF EXISTS "Document" CASCADE"#).execute(pool).await?;
    sqlx::query(r#"DROP TABLE IF EXISTS "User" CASCADE"#).execute(pool).await?;
    sqlx::query(r#"DROP TYPE IF EXISTS "Role" CASCADE"#).execute(pool).await?;
    sqlx::query(r#"DROP TYPE IF EXISTS "DocumentStatus" CASCADE"#).execute(pool).await?;
    
    // Create new Role type with 4 roles
    let create_role_type = r#"
    CREATE TYPE "Role" AS ENUM ('IMPORTER', 'IMPORTER_BANK', 'EXPORTER', 'EXPORTER_BANK');
    "#;
    
    sqlx::query(create_role_type).execute(pool).await?;
    
    // Create DocumentStatus type
    let create_status_type = r#"
    CREATE TYPE "DocumentStatus" AS ENUM ('SUBMITTED', 'REVIEWED', 'APPROVED', 'REJECTED');
    "#;
    
    sqlx::query(create_status_type).execute(pool).await?;

    // Create User table
    let create_user_table = r#"
    CREATE TABLE "User" (
        id TEXT PRIMARY KEY,
        name TEXT NOT NULL,
        email TEXT UNIQUE NOT NULL,
        password TEXT NOT NULL,
        role "Role" NOT NULL,
        "createdAt" TIMESTAMP NOT NULL DEFAULT NOW()
    );
    "#;

    sqlx::query(create_user_table).execute(pool).await?;

    // Create Document table with status fields
    let create_document_table = r#"
    CREATE TABLE "Document" (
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

    Ok(())
}
