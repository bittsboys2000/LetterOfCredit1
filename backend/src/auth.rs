use crate::db::DbPool;
use crate::models::{Role, User};
use actix_web::{web, HttpResponse, Responder, Scope};
use bcrypt::{hash, verify, DEFAULT_COST};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
    pub role: Role,
}

#[derive(Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct UserResponse {
    pub id: String,
    pub name: String,
    pub email: String,
    pub role: Role,
}

pub async fn register(pool: web::Data<DbPool>, item: web::Json<RegisterRequest>) -> impl Responder {
    let hashed_password = match hash(&item.password, DEFAULT_COST) {
        Ok(h) => h,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Password hashing failed"
            }))
        }
    };

    let id = Uuid::new_v4().to_string();

    // Convert role to string for database
    let role_str = match item.role {
        Role::Importer => "IMPORTER",
        Role::ImporterBank => "IMPORTER_BANK",
        Role::Exporter => "EXPORTER",
        Role::ExporterBank => "EXPORTER_BANK",
    };

    let result = sqlx::query(
        r#"INSERT INTO "User" (id, name, email, password, role, "createdAt") VALUES ($1, $2, $3, $4, $5::"Role", $6)"#
    )
    .bind(&id)
    .bind(&item.name)
    .bind(&item.email)
    .bind(&hashed_password)
    .bind(role_str)
    .bind(chrono::Local::now().naive_local())
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(_) => HttpResponse::Ok().json(UserResponse {
            id,
            name: item.name.clone(),
            email: item.email.clone(),
            role: item.role.clone(),
        }),
        Err(e) => {
            eprintln!("Registration error: {:?}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Registration failed: {}", e)
            }))
        }
    }
}

pub async fn login(pool: web::Data<DbPool>, item: web::Json<LoginRequest>) -> impl Responder {
    let user = sqlx::query_as::<_, User>("SELECT * FROM \"User\" WHERE email = $1")
        .bind(&item.email)
        .fetch_optional(pool.get_ref())
        .await;

    match user {
        Ok(Some(user)) => {
            let valid = verify(&item.password, &user.password).unwrap_or(false);
            if valid {
                HttpResponse::Ok().json(UserResponse {
                    id: user.id,
                    name: user.name,
                    email: user.email,
                    role: user.role,
                })
            } else {
                HttpResponse::Unauthorized().json(serde_json::json!({
                    "error": "Invalid credentials"
                }))
            }
        }
        Ok(None) => HttpResponse::Unauthorized().json(serde_json::json!({
            "error": "User not found"
        })),
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Login failed: {}", e)
        })),
    }
}

//get all the customers for ui
pub async fn get_customers(pool: web::Data<DbPool>) -> impl Responder {
    let users = sqlx::query_as::<_, User>("SELECT * FROM \"User\" WHERE role = 'CUSTOMER'")
        .fetch_all(pool.get_ref())
        .await;

    match users {
        Ok(users) => {
            let response: Vec<UserResponse> = users
                .into_iter()
                .map(|u| UserResponse {
                    id: u.id,
                    name: u.name,
                    email: u.email,
                    role: u.role,
                })
                .collect();
            HttpResponse::Ok().json(response)
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to fetch customers: {}", e)
        })),
    }
}

pub async fn get_exporters(pool: web::Data<DbPool>) -> impl Responder {
    let users =
        sqlx::query_as::<_, User>("SELECT * FROM \"User\" WHERE role = 'EXPORTER'::\"Role\"")
            .fetch_all(pool.get_ref())
            .await;

    match users {
        Ok(users) => {
            let response: Vec<UserResponse> = users
                .into_iter()
                .map(|u| UserResponse {
                    id: u.id,
                    name: u.name,
                    email: u.email,
                    role: u.role,
                })
                .collect();
            HttpResponse::Ok().json(response)
        }
        Err(e) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": format!("Failed to fetch exporters: {}", e)
        })),
    }
}

pub fn auth_routes() -> Scope {
    web::scope("/auth")
        .route("/register", web::post().to(register))
        .route("/login", web::post().to(login))
}

pub fn user_routes() -> Scope {
    web::scope("/users")
        .route("/customers", web::get().to(get_customers))
        .route("/exporters", web::get().to(get_exporters))
}
