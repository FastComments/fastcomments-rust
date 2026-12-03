//! Unit tests for FastComments SSO functionality

mod common;

use base64::{prelude::BASE64_STANDARD, Engine};
use fastcomments_sdk::{
    FastCommentsSSO, SecureSSOPayload, SecureSSOUserData, SimpleSSOUserData,
};
use common::{TestEnv, TestUserData};

#[test]
fn test_create_secure_sso() {
    let env = TestEnv::from_env().expect("Test environment not configured");
    let test_data = TestUserData::new();

    let user = SecureSSOUserData::new(
        test_data.user_id.clone(),
        test_data.email.clone(),
        test_data.username.clone(),
        test_data.avatar.clone(),
    );

    let sso = FastCommentsSSO::new_secure(env.api_key.clone(), &user);
    assert!(sso.is_ok());

    let sso = sso.unwrap();
    assert!(sso.get_secure_sso_payload().is_some());
    assert!(sso.get_simple_sso_payload().is_none());
}

#[test]
fn test_secure_sso_token_creation() {
    let env = TestEnv::from_env().expect("Test environment not configured");
    let test_data = TestUserData::new();

    let user = SecureSSOUserData::new(
        test_data.user_id.clone(),
        test_data.email.clone(),
        test_data.username.clone(),
        test_data.avatar.clone(),
    );

    let sso = FastCommentsSSO::new_secure(env.api_key.clone(), &user)
        .expect("Failed to create secure SSO");

    let token = sso.create_token();
    assert!(token.is_some());

    let token = token.unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&token).expect("Failed to parse JSON");
    let keys: Vec<&String> = parsed.as_object().unwrap().keys().collect();
    assert_eq!(keys, ["timestamp", "userDataJSONBase64", "verificationHash"]);

    let user_data_json = BASE64_STANDARD
        .decode(parsed["userDataJSONBase64"].as_str().unwrap())
        .unwrap();
    let user_data: serde_json::Value = serde_json::from_slice(&user_data_json).unwrap();
    assert_eq!(
        user_data,
        serde_json::json!({
            "id": test_data.user_id,
            "email": test_data.email,
            "username": test_data.username,
            "avatar": test_data.avatar,
        })
    );
}

#[test]
fn test_secure_sso_optional_fields_are_camel_case() {
    let test_data = TestUserData::new();

    let mut user = SecureSSOUserData::new(
        test_data.user_id.clone(),
        test_data.email.clone(),
        test_data.username.clone(),
        test_data.avatar.clone(),
    );
    user.opted_in_notifications = Some(true);
    user.display_label = Some("VIP".to_string());
    user.display_name = Some("Test User".to_string());
    user.website_url = Some("https://example.com".to_string());
    user.group_ids = Some(vec!["g1".to_string()]);
    user.is_admin = Some(true);
    user.is_moderator = Some(false);
    user.is_profile_activity_private = Some(false);

    let parsed: serde_json::Value =
        serde_json::from_slice(&BASE64_STANDARD.decode(user.as_json_base64()).unwrap()).unwrap();
    assert_eq!(
        parsed,
        serde_json::json!({
            "id": test_data.user_id,
            "email": test_data.email,
            "username": test_data.username,
            "avatar": test_data.avatar,
            "optedInNotifications": true,
            "displayLabel": "VIP",
            "displayName": "Test User",
            "websiteUrl": "https://example.com",
            "groupIds": ["g1"],
            "isAdmin": true,
            "isModerator": false,
            "isProfileActivityPrivate": false,
        })
    );
}

#[test]
fn test_snake_case_json_still_deserializes() {
    let user: SecureSSOUserData = serde_json::from_str(
        r#"{"id":"1","email":"a@example.com","username":"u","avatar":"","is_admin":true,"group_ids":["g"]}"#,
    )
    .unwrap();
    assert_eq!(user.is_admin, Some(true));
    assert_eq!(user.group_ids, Some(vec!["g".to_string()]));

    let simple: SimpleSSOUserData = serde_json::from_str(
        r#"{"email":"a@example.com","username":"u","avatar":"","display_name":"d"}"#,
    )
    .unwrap();
    assert_eq!(simple.display_name.as_deref(), Some("d"));

    let payload: SecureSSOPayload = serde_json::from_str(
        r#"{"user_data_json_base64":"b","verification_hash":"h","timestamp":1}"#,
    )
    .unwrap();
    assert_eq!(payload.user_data_json_base64, "b");
    assert_eq!(payload.verification_hash, "h");
}

#[test]
fn test_create_simple_sso() {
    let test_data = TestUserData::new();

    let user = SimpleSSOUserData::new(
        test_data.username.clone(),
        test_data.email.clone(),
        test_data.avatar.clone(),
    );

    let sso = FastCommentsSSO::new_simple(user);
    assert!(sso.get_simple_sso_payload().is_some());
    assert!(sso.get_secure_sso_payload().is_none());
}

#[test]
fn test_simple_sso_token_creation() {
    let test_data = TestUserData::new();

    let user = SimpleSSOUserData::new(
        test_data.username.clone(),
        test_data.email.clone(),
        test_data.avatar.clone(),
    );

    let sso = FastCommentsSSO::new_simple(user);
    let token = sso.create_token();
    assert!(token.is_some());

    let token = token.unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&token).expect("Failed to parse JSON");

    assert_eq!(
        parsed,
        serde_json::json!({
            "simpleSSOUser": {
                "username": test_data.username,
                "email": test_data.email,
                "avatar": test_data.avatar,
            }
        })
    );
}

#[test]
fn test_secure_sso_with_urls() {
    let env = TestEnv::from_env().expect("Test environment not configured");
    let test_data = TestUserData::new();

    let user = SecureSSOUserData::new(
        test_data.user_id.clone(),
        test_data.email.clone(),
        test_data.username.clone(),
        test_data.avatar.clone(),
    );

    let sso_result = FastCommentsSSO::new_secure(env.api_key.clone(), &user);
    assert!(sso_result.is_ok());

    let sso = sso_result.unwrap();

    // Just verify that the secure payload exists
    assert!(sso.get_secure_sso_payload().is_some());
    // Note: can't test new_secure_with_urls without Clone trait on SecureSSOPayload
}

#[test]
fn test_token_caching() {
    let test_data = TestUserData::new();

    let user = SimpleSSOUserData::new(
        test_data.username.clone(),
        test_data.email.clone(),
        test_data.avatar.clone(),
    );

    let mut sso = FastCommentsSSO::new_simple(user);
    let token1 = sso.prepare_to_send().clone();
    let token2 = sso.prepare_to_send().clone();

    assert_eq!(token1, token2);
}

#[test]
fn test_reset_token() {
    let test_data = TestUserData::new();

    let user = SimpleSSOUserData::new(
        test_data.username.clone(),
        test_data.email.clone(),
        test_data.avatar.clone(),
    );

    let mut sso = FastCommentsSSO::new_simple(user);
    let _token1 = sso.prepare_to_send();

    sso.reset_token();
    assert!(sso.prepare_to_send().is_some());
}

#[test]
fn test_set_secure_sso_payload() {
    let env = TestEnv::from_env().expect("Test environment not configured");
    let test_data = TestUserData::new();

    let simple_user = SimpleSSOUserData::new(
        test_data.username.clone(),
        test_data.email.clone(),
        test_data.avatar.clone(),
    );

    let mut sso = FastCommentsSSO::new_simple(simple_user);

    // Switch to secure
    let secure_user = SecureSSOUserData::new(
        test_data.user_id.clone(),
        test_data.email.clone(),
        test_data.username.clone(),
        test_data.avatar.clone(),
    );

    let secure_sso = FastCommentsSSO::new_secure(env.api_key.clone(), &secure_user)
        .expect("Failed to create secure SSO");
    let payload = secure_sso.get_secure_sso_payload().clone();

    sso.set_secure_sso_payload(payload);

    assert!(sso.get_secure_sso_payload().is_some());
    assert!(sso.get_simple_sso_payload().is_none());
}

#[test]
fn test_set_simple_sso_user_data() {
    let env = TestEnv::from_env().expect("Test environment not configured");
    let test_data = TestUserData::new();

    let secure_user = SecureSSOUserData::new(
        test_data.user_id.clone(),
        test_data.email.clone(),
        test_data.username.clone(),
        test_data.avatar.clone(),
    );

    let mut sso = FastCommentsSSO::new_secure(env.api_key.clone(), &secure_user)
        .expect("Failed to create secure SSO");

    // Switch to simple
    let simple_user = SimpleSSOUserData::new(
        test_data.username.clone(),
        test_data.email.clone(),
        test_data.avatar.clone(),
    );

    sso.set_simple_sso_payload(Some(simple_user));

    assert!(sso.get_simple_sso_payload().is_some());
    assert!(sso.get_secure_sso_payload().is_none());
}
