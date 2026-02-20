mod packages;
use dotenv::dotenv;
use sqlx::MySqlPool;
use std::env;

#[tokio::main] 
async fn main() -> Result<(), sqlx::Error> {
    dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    
    // Now you can safely use .await!
    let pool = MySqlPool::connect(&database_url).await?;

    println!("Connected to database successfully!");
    
    Ok(())
}