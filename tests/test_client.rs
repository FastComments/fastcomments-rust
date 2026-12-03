//! Unit tests for the generated client (no network)

use fastcomments_sdk::client::apis::urlencode;
use fastcomments_sdk::client::models::{
    ApiAuditLog, ApiPage, ApiTenantDailyUsage, ApissoUser,
};
use serde_json::json;

#[test]
fn path_parameters_encode_spaces_as_percent_20() {
    assert_eq!(urlencode("a b+c/d"), "a%20b%2Bc%2Fd");
}

// The API omits fields that were never set, and returns null for some that were cleared.
#[test]
fn sso_user_without_optional_fields_deserializes() {
    let user: ApissoUser = serde_json::from_value(json!({"id": "u", "username": "name"})).unwrap();
    assert_eq!(user.id, "u");

    serde_json::from_value::<ApissoUser>(json!({
        "id": "u", "username": "name", "email": null, "websiteUrl": null, "displayName": null,
        "displayLabel": null, "avatarSrc": null, "optedInNotifications": null, "isAdminAdmin": null
    }))
    .unwrap();
}

#[test]
fn page_with_null_title_deserializes() {
    serde_json::from_value::<ApiPage>(json!({
        "id": "p", "urlId": "p", "title": null, "createdAt": "2026-01-01T00:00:00.000Z",
        "commentCount": 1, "rootCommentCount": 1
    }))
    .unwrap();
}

#[test]
fn daily_usage_without_counters_deserializes() {
    serde_json::from_value::<ApiTenantDailyUsage>(json!({
        "id": "d", "yearNumber": 2026, "monthNumber": 1, "dayNumber": 1,
        "createdAt": "2026-01-01T00:00:00.000Z"
    }))
    .unwrap();
}

#[test]
fn audit_log_id_deserializes() {
    let log: ApiAuditLog =
        serde_json::from_value(json!({"id": "a", "resourceName": "User", "crudType": "c"})).unwrap();
    assert_eq!(log.id, "a");
}
