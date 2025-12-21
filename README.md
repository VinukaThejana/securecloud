# Axum Template

This is a template for building REST APIs using [Axum](https://github.com/tokio-rs/axum), a web application framework for Rust. It comes with a pre-configured structure for error handling, configuration, and logging.

## Getting Started

### 1. Clone the repository

```bash
git clone https://github.com/VinukaThejana/axum_tmpl.git
```

### 2. Rename the project

Rename the project to the desired name. You should change the project name is the below given files:

- The directory name `axum_tmpl`
- `Cargo.toml`
- Any instance of `axum_tmpl` in the codebase

## Project Structure

```
.
├── Cargo.toml
├── src
│   ├── main.rs         # Application entry point
│   ├── error.rs        # Error handling
│   ├── lib.rs          # Library entry point
│   ├── config          # Configuration
│   │   ├── env.rs      # Environment variable management
│   │   └── log.rs      # Logging setup
│   ├── handler         # API handlers (controllers)
│   ├── middleware      # Custom middleware
│   ├── schemas         # API request/response schemas
│   └── util            # Utility functions
└── .env.example        # Example environment file
```

## Customization

### Error Handling

The `src/error.rs` file contains the `AppError` enum, which defines the possible errors in the application. To add a new error, you can add a new variant to the enum.

**Example:**

```rust
// src/error.rs

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    // ... existing errors

    #[error("{user_message}")]
    CustomError {
        user_message: String,
        #[source]
        source: Option<anyhow::Error>,
    },
}
```

You can then use this new error in your handlers:

```rust
// src/handler/mod.rs

use crate::error::AppError;

pub async fn my_handler() -> Result<(), AppError> {
    Err(AppError::CustomError {
        user_message: "This is a custom error".to_string(),
        source: None,
    })
}
```

### Configuration

The application uses a `.env` file for configuration. You can copy the `.env.example` file to `.env` and modify the values as needed. The environment variables are loaded in `src/config/env.rs`.

To add a new environment variable, you can add a new field to the `Env` struct in `src/config/env.rs`.

**Example:**

```rust
// src/config/env.rs

#[derive(Debug, Deserialize)]
pub struct Env {
    // ... existing variables
    pub my_new_variable: String,
}
```

### Adding Routes

API handlers are located in the `src/handler` directory. You can add new handlers and then register them in `src/main.rs`.

**Example:**

1.  **Create a new handler:**

    ```rust
    // src/handler/mod.rs

    use axum::Json;
    use serde_json::{Value, json};

    pub async fn my_new_route() -> Json<Value> {
        Json(json!({ "message": "This is a new route" }))
    }
    ```

2.  **Register the route in `src/main.rs`:**

    ```rust
    // src/main.rs

    use axum::{Router, routing::get};
    use crate::handler;

    // ...

    let app = Router::new()
        .route("/health", get(handler::health))
        .route("/my-new-route", get(handler::my_new_route)) // Add the new route here
        // ...
    ```

## Running the Project

### 1. Install dependencies

```bash
cargo build
```

### 2. Run the application

```bash
cargo run
```

The application will be available at `http://localhost:8080`.

## Contributing

Contributions are welcome! Please feel free to submit a pull request.
