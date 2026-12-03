//! Real records often lack optional fields, so these check that they parse.
//!
//! Run with: FASTCOMMENTS_API_KEY=... FASTCOMMENTS_TENANT_ID=... cargo test

mod common;

use common::TestEnv;
use fastcomments_sdk::client::apis::configuration::{ApiKey, Configuration};
use fastcomments_sdk::client::apis::default_api::{
    get_notifications, get_sso_users, get_tenant_packages, get_tenant_users,
    get_user_badge_progress_list, GetNotificationsParams, GetSsoUsersParams,
    GetTenantPackagesParams, GetTenantUsersParams, GetUserBadgeProgressListParams,
};

fn setup() -> (Configuration, String) {
    let env = TestEnv::from_env().expect("Failed to load test environment");
    let mut config = Configuration::new();
    config.base_path = env.base_url.clone();
    config.api_key = Some(ApiKey {
        prefix: None,
        key: env.api_key.clone(),
    });
    (config, env.tenant_id)
}

#[tokio::test]
async fn sso_users_parse() {
    let (config, tenant_id) = setup();
    let params = GetSsoUsersParams { tenant_id, skip: None };
    let users = get_sso_users(&config, params).await.unwrap().users;
    assert!(!users.is_empty());
    assert!(users.iter().all(|user| !user.id.is_empty()));
}

#[tokio::test]
async fn badge_progress_parses() {
    let (config, tenant_id) = setup();
    let params = GetUserBadgeProgressListParams {
        tenant_id,
        user_id: None,
        limit: None,
        skip: None,
    };
    let progresses = get_user_badge_progress_list(&config, params)
        .await
        .unwrap()
        .user_badge_progresses;
    assert!(!progresses.is_empty());
    assert!(progresses.iter().all(|progress| !progress.id.is_empty()));
}

#[tokio::test]
async fn tenant_users_packages_and_notifications_parse() {
    let (config, tenant_id) = setup();

    let params = GetTenantUsersParams { tenant_id: tenant_id.clone(), skip: None };
    let users = get_tenant_users(&config, params).await.unwrap().tenant_users;
    assert!(users.iter().all(|user| !user.id.is_empty()));

    let params = GetTenantPackagesParams { tenant_id: tenant_id.clone(), skip: None };
    let packages = get_tenant_packages(&config, params).await.unwrap().tenant_packages;
    assert!(packages.iter().all(|package| !package.id.is_empty()));

    let params = GetNotificationsParams {
        tenant_id,
        user_id: None,
        url_id: None,
        from_comment_id: None,
        viewed: None,
        r#type: None,
        skip: None,
    };
    let notifications = get_notifications(&config, params).await.unwrap().notifications;
    assert!(notifications.iter().all(|notification| !notification.id.is_empty()));
}
