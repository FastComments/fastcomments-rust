# FastComments Rust SDK

The official Rust SDK for FastComments, a fast and developer-friendly commenting platform. This SDK provides typed API clients and utilities for integrating FastComments into your Rust applications.

## AI coding agents

[![skills.sh](https://skills.sh/b/fastcomments/skills)](https://skills.sh/fastcomments/skills)

Give your coding agent the FastComments context it needs - widgets, configuration, Secure SSO, the REST API, and the SDKs:

```bash
npx skills add fastcomments/skills
```

Works with Claude Code, Codex, Cursor, Copilot, Gemini, and every other agent the [skills CLI](https://github.com/vercel-labs/skills) supports.

## Installation

```bash
cargo add fastcomments-sdk
```

The SDK requires Rust 2021 edition or later.

## Library Contents

The FastComments Rust SDK consists of several modules:

- **Client Module** - API client for FastComments REST APIs
  - Complete type definitions for all API models
  - Three API clients covering all FastComments methods:
    - `default_api` (**DefaultApi**) - API-key-authenticated methods for server-side use
    - `public_api` (**PublicApi**) - public, no-API-key methods that are safe to call from browsers and mobile apps
    - `moderation_api` (**ModerationApi**) - an extensive suite of live and fast moderation APIs. Every Moderation method accepts an `sso` parameter and can authenticate via SSO or a FastComments.com session cookie.
  - Full async/await support with tokio
  - See [client/README.md](client/README.md) for detailed API documentation

- **SSO Module** - Server-side Single Sign-On utilities
  - Secure token generation for user authentication
  - Support for both simple and secure SSO modes
  - HMAC-SHA256 based token signing

- **Core Types** - Shared type definitions and utilities
  - Comment models and metadata structures
  - User and tenant configurations
  - Helper functions for common operations

## Quick Start

### Using the Public API

```rust,no_run
use fastcomments_sdk::client::apis::configuration::Configuration;
use fastcomments_sdk::client::apis::public_api;

#[tokio::main]
async fn main() {
    // Create API configuration
    let config = Configuration::new();

    // Fetch comments for a page
    let result = public_api::get_comments_public(
        &config,
        public_api::GetCommentsPublicParams {
            tenant_id: "your-tenant-id".to_string(),
            url_id: "page-url-id".to_string(),
            page: None,
            direction: None,
            sso: None, // pass an SSO token to fetch as that user
            skip: None,
            skip_children: None,
            limit: None,
            limit_children: None,
            count_children: None,
            fetch_page_for_comment_id: None,
            include_config: None,
            count_all: None,
            includei10n: None,
            locale: None,
            modules: None,
            is_crawler: None,
            include_notification_count: None,
            as_tree: None,
            max_tree_depth: None,
            use_full_translation_ids: None,
            parent_id: None,
            search_text: None,
            hash_tags: None,
            user_id: None,
            custom_config_str: None,
            after_comment_id: None,
            before_comment_id: None,
            question_id: None,
            question_value: None,
        },
    )
    .await;

    match result {
        Ok(response) => {
            println!("Found {} comments", response.comments.len());
            for comment in response.comments {
                println!("Comment: {:?}", comment);
            }
        }
        Err(e) => eprintln!("Error fetching comments: {:?}", e),
    }
}
```

### Using the Authenticated API

```rust,no_run
use fastcomments_sdk::client::apis::configuration::{ApiKey, Configuration};
use fastcomments_sdk::client::apis::default_api;

#[tokio::main]
async fn main() {
    // Create configuration with API key
    let mut config = Configuration::new();
    config.api_key = Some(ApiKey {
        prefix: None,
        key: "your-api-key".to_string(),
    });

    // Fetch comments using authenticated API
    let result = default_api::get_comments(
        &config,
        default_api::GetCommentsParams {
            tenant_id: "your-tenant-id".to_string(),
            url_id: Some("page-url-id".to_string()),
            page: None,
            limit: None,
            skip: None,
            as_tree: None,
            skip_children: None,
            limit_children: None,
            max_tree_depth: None,
            user_id: None,
            anon_user_id: None,
            context_user_id: None,
            hash_tag: None,
            parent_id: None,
            direction: None,
            from_date: None,
            to_date: None,
        },
    )
    .await;

    match result {
        Ok(response) => {
            println!("Found {} comments", response.comments.len());
            for comment in response.comments {
                println!("Comment ID: {}, Text: {}", comment.id, comment.comment);
            }
        }
        Err(e) => eprintln!("Error: {:?}", e),
    }
}
```

### Using the Moderation API

The moderation methods back the moderator dashboard. They act as a moderator rather than with an API key, so pass that moderator's SSO token (see [Using SSO for Authentication](#using-sso-for-authentication)).

```rust,no_run
use fastcomments_sdk::client::apis::configuration::Configuration;
use fastcomments_sdk::client::apis::moderation_api;

#[tokio::main]
async fn main() {
    let config = Configuration::new();
    let sso_token = "the-moderators-sso-token".to_string();

    // Count comments waiting in the moderation queue
    let result = moderation_api::get_count(
        &config,
        moderation_api::GetCountParams {
            tenant_id: "your-tenant-id".to_string(),
            text_search: None,
            by_ip_from_comment: None,
            filter: None,
            search_filters: None,
            demo: None,
            sso: Some(sso_token),
        },
    )
    .await;

    match result {
        Ok(response) => println!("Comments to moderate: {}", response.count),
        Err(e) => eprintln!("Error: {:?}", e),
    }
}
```

### Using SSO for Authentication

```rust
use fastcomments_sdk::sso::{
    fastcomments_sso::FastCommentsSSO,
    secure_sso_user_data::SecureSSOUserData,
};

fn main() {
    let api_key = "your-api-key".to_string();

    // Create secure SSO user data (server-side only!)
    let user_data = SecureSSOUserData::new(
        "user-123".to_string(),           // User ID
        "user@example.com".to_string(),   // Email
        "John Doe".to_string(),            // Username
        "https://example.com/avatar.jpg".to_string(), // Avatar URL
    );

    // Generate SSO token
    let sso = FastCommentsSSO::new_secure(api_key, &user_data).unwrap();
    let token = sso.create_token().unwrap();

    println!("SSO Token: {}", token);
    // Pass this token to your frontend for authentication
}
```

## Common Issues

### 401 Unauthorized Errors

If you're getting 401 errors when using the authenticated API:

1. **Check your API key**: Ensure you're using the correct API key from your FastComments dashboard
2. **Verify the tenant ID**: Make sure the tenant ID matches your account
3. **API key format**: The API key should be passed in the Configuration:

```rust
use fastcomments_sdk::client::apis::configuration::{ApiKey, Configuration};

let mut config = Configuration::new();
config.api_key = Some(ApiKey {
    prefix: None,
    key: "YOUR_API_KEY".to_string(),
});
```

### SSO Token Issues

If SSO tokens aren't working:

1. **Use secure mode for production**: Always use `FastCommentsSSO::new_secure()` with your API key for production
2. **Server-side only**: Generate SSO tokens on your server, never expose your API key to clients
3. **Check user data**: Ensure all required fields (id, email, username) are provided

### Async Runtime Errors

The SDK uses tokio for async operations. Make sure to:

1. Add tokio to your dependencies:
```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

2. Use the tokio runtime:
```rust
#[tokio::main]
async fn main() {
    // Your async code here
}
```

## Notes

### Broadcast IDs

You'll see you're supposed to pass a `broadcastId` in some API calls. When you receive events, you'll get this ID back, so you know to ignore the event if you plan to optimistically apply changes on the client
(which you'll probably want to do since it offers the best experience). Pass a UUID here. The ID should be unique enough to not occur twice in a browser session.

## Support

For issues, questions, or feature requests:

- GitHub Issues: [https://github.com/fastcomments/fastcomments-rust](https://github.com/fastcomments/fastcomments-rust)
- Documentation: [https://docs.fastcomments.com](https://docs.fastcomments.com)
- Support: support@fastcomments.com

## License

MIT - See [LICENSE](LICENSE) file for details.
