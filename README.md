# Rust Utilities Playground

This project is a collection of reusable utilities and helpers for Rust development. Utilities are organized in the `src/packages` directory, making it easy to add, maintain, and use common functionality across your codebase.

## Structure
- `src/packages/`: Contains utility modules and helper functions.
- Each utility should be placed in its own file and declared in `src/packages/mod.rs`.
- Current packages:
	- `formatter_numbering`: Number formatting and reset logic for database records.
- You can add more utility modules as your project grows.

## Getting Started
1. Clone the repository and set up your environment.
2. Add your own utility modules in `src/packages`.
3. Declare new modules in `src/packages/mod.rs`.
4. Use them in your main code:

### Example: Using formatter_numbering

```rust
mod packages;
use packages::formatter_numbering::{FormatterNumberingService, FormatterNumbering};
// ...existing code...
let service = FormatterNumberingService::new(pool);
let formatted = service.generate_number("invoice", "INV").await?;
println!("Generated number: {}", formatted);
```


## Database Connection Example
This project includes an example of connecting to a MySQL database using `sqlx` and `dotenv`.

```rust
mod packages;
use dotenv::dotenv;
use sqlx::MySqlPool;
use std::env;

#[tokio::main]
async fn main() -> Result<(), sqlx::Error> {
	dotenv().ok();
	let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
	let pool = MySqlPool::connect(&database_url).await?;
	println!("Connected to database successfully!");
	Ok(())
}
```

---

Feel free to expand the utilities and helpers as your project grows!
