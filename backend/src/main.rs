use actix_web::{web, App, HttpServer};
use actix_cors::Cors;
use dotenv::dotenv;
use std::env;

mod auth;
mod db;
mod models;
mod crypto;
mod ipfs;
mod documents;
mod schema;
mod blockchain;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    //loads the environment variables from a .env file
    dotenv().ok();

    //Starts the logging system so we can see output in the terminal.
    env_logger::init();

    //Initializes the database connection pool.
    let pool = db::init_db().await;

    // Initialize schema
    if let Err(e) = schema::init_schema(&pool).await {
        eprintln!("Failed to initialize database schema: {:?}", e);
        std::process::exit(1);
    }

    // Initialize blockchain
    let blockchain = match blockchain::BlockchainClient::new().await {
        Ok(client) => {
            println!("Blockchain client initialized successfully");
            Some(client)
        }
        Err(e) => {
            eprintln!("Failed to initialize blockchain client: {:?}", e);
            None
        }
    };

    //Stores the database connection pool in a web::Data struct 
    let pool_data = web::Data::new(pool);
    // We need to wrap the Option<BlockchainClient> in web::Data so we can access it in handlers
    // But web::Data requires the type to be Clone. Our BlockchainClient is Clone.
    // However, we want to share the same instance.
    
    // Let's use a simpler approach:
    // We'll create a struct AppState that holds both pool and blockchain
    // But to minimize changes, let's just pass another app_data.
    
    let port = env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let address = format!("127.0.0.1:{}", port);

    //Starts the HTTP server and binds it to the specified address.
    HttpServer::new(move || {
        //allows the ui port 3000 to comunicate with backend port 8080
        let cors = Cors::permissive(); 
        
        App::new()
            .wrap(cors)
            .app_data(pool_data.clone())
            .app_data(web::Data::new(blockchain.clone())) // Pass blockchain client
            .service(
                web::scope("/api")
                    .service(auth::auth_routes())
                    .service(auth::user_routes())
                    .service(documents::document_routes())
                    .route("/upload", web::post().to(documents::upload_document)) 
            )
    })
    .bind(address)?
    .run()
    .await
}
