use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use chrono::NaiveDateTime;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "Role", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Importer,
    ImporterBank,
    Exporter,
    ExporterBank,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, sqlx::Type)]
#[sqlx(type_name = "DocumentStatus", rename_all = "SCREAMING_SNAKE_CASE")]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DocumentStatus {
    Submitted,
    Reviewed,
    Approved,
    Rejected,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub password: String,
    pub role: Role,
    #[sqlx(rename = "createdAt")]
    pub created_at: NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: String,
    pub name: String,
    pub cid: String,
    pub iv: String,
    #[sqlx(rename = "mimeType")]
    pub mime_type: String,
    pub size: i32,
    #[sqlx(rename = "createdAt")]
    pub created_at: NaiveDateTime,
    #[sqlx(rename = "userId")]
    pub user_id: String,

    #[sqlx(rename = "blockchainTxHash")]
    pub blockchain_tx_hash: Option<String>,
    #[sqlx(rename = "blockchainVerified")]
    pub blockchain_verified: bool,
    pub status: DocumentStatus,
    #[sqlx(rename = "reviewedBy")]
    pub reviewed_by: Option<String>,
    #[sqlx(rename = "reviewedAt")]
    pub reviewed_at: Option<NaiveDateTime>,
    #[sqlx(rename = "approvedBy")]
    pub approved_by: Option<String>,
    #[sqlx(rename = "approvedAt")]
    pub approved_at: Option<NaiveDateTime>,
}

