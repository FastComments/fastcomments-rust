//! Integration tests for FastComments SSO with real API calls
//!
//! These tests require a running FastComments server or valid API credentials.
//! Run with: FASTCOMMENTS_API_KEY=... FASTCOMMENTS_TENANT_ID=... cargo test

mod common;

use common::TestEnv;
use fastcomments_sdk::client::apis::configuration::Configuration;
use fastcomments_sdk::client::apis::public_api::{
    create_comment_public, get_comments_public, CreateCommentPublicParams, GetCommentsPublicParams,
};
use fastcomments_sdk::client::models::CommentData;
use fastcomments_sdk::{FastCommentsSSO, SecureSSOUserData, SimpleSSOUserData};

fn now_millis() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64
}

fn configuration(env: &TestEnv) -> Configuration {
    let mut config = Configuration::new();
    config.base_path = env.base_url.clone();
    config
}

fn get_params(env: &TestEnv, sso: Option<String>) -> GetCommentsPublicParams {
    GetCommentsPublicParams {
        tenant_id: env.tenant_id.clone(),
        url_id: "sdk-test-page-rust".to_string(),
        sso,
        page: None,
        direction: None,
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
    }
}

/// The username the server authenticated the token as, which is only set when it recognized the token.
async fn authenticated_username(env: &TestEnv, token: String) -> Option<String> {
    let response = get_comments_public(&configuration(env), get_params(env, Some(token)))
        .await
        .expect("get_comments_public failed");
    response.user.and_then(|user| user.username)
}

async fn create_comment(env: &TestEnv, token: String, username: &str) -> Option<String> {
    let timestamp = now_millis();
    let mut comment_data = CommentData::new(
        username.to_string(),
        "Test comment from Rust SDK".to_string(),
        "https://example.com/test-page".to_string(),
        "sdk-test-page-rust".to_string(),
    );
    comment_data.date = Some(timestamp);

    let response = create_comment_public(
        &configuration(env),
        CreateCommentPublicParams {
            tenant_id: env.tenant_id.clone(),
            url_id: "sdk-test-page-rust".to_string(),
            broadcast_id: format!("test-{}", timestamp),
            comment_data,
            session_id: None,
            sso: Some(token),
            locale: None,
        },
    )
    .await
    .expect("create_comment_public failed");
    response.user.and_then(|user| user.username)
}

#[tokio::test]
async fn test_secure_sso_api_integration() {
    let env = TestEnv::from_env().expect("Test environment not configured");
    let timestamp = now_millis();
    let username = format!("testuser{}", timestamp);

    let user = SecureSSOUserData::new(
        format!("test-user-{}", timestamp),
        format!("test-{}@example.com", timestamp),
        username.clone(),
        "https://example.com/avatar.jpg".to_string(),
    );

    let token = FastCommentsSSO::new_secure(env.api_key.clone(), &user)
        .expect("Failed to create secure SSO")
        .create_token()
        .expect("Failed to create token");

    assert_eq!(authenticated_username(&env, token.clone()).await.as_ref(), Some(&username));
    assert_eq!(create_comment(&env, token, &username).await.as_ref(), Some(&username));
}

#[tokio::test]
async fn test_simple_sso_api_integration() {
    let env = TestEnv::from_env().expect("Test environment not configured");
    let timestamp = now_millis();
    let username = format!("simpleuser{}", timestamp);

    let user = SimpleSSOUserData::new(
        username.clone(),
        format!("simple-{}@example.com", timestamp),
        "https://example.com/simple-avatar.jpg".to_string(),
    );

    let token = FastCommentsSSO::new_simple(user)
        .create_token()
        .expect("Failed to create token");

    assert_eq!(authenticated_username(&env, token.clone()).await.as_ref(), Some(&username));
    assert_eq!(create_comment(&env, token, &username).await.as_ref(), Some(&username));
}

#[tokio::test]
async fn test_tampered_secure_sso_token_is_rejected() {
    let env = TestEnv::from_env().expect("Test environment not configured");

    let user = SecureSSOUserData::new(
        "test-user-tampered".to_string(),
        "test-tampered@example.com".to_string(),
        "testusertampered".to_string(),
        "https://example.com/avatar.jpg".to_string(),
    );

    let token = FastCommentsSSO::new_secure("not-the-api-key".to_string(), &user)
        .expect("Failed to create secure SSO")
        .create_token()
        .expect("Failed to create token");

    assert!(get_comments_public(&configuration(&env), get_params(&env, Some(token)))
        .await
        .is_err());
}

#[test]
fn test_env_variables_present() {
    // This test just verifies that environment variables are set correctly
    let result = TestEnv::from_env();
    assert!(
        result.is_ok(),
        "Environment variables not set. Set FASTCOMMENTS_API_KEY and FASTCOMMENTS_TENANT_ID"
    );

    let env = result.unwrap();
    assert!(!env.api_key.is_empty(), "API key should not be empty");
    assert!(!env.tenant_id.is_empty(), "Tenant ID should not be empty");
    assert!(!env.base_url.is_empty(), "Base URL should not be empty");
}
