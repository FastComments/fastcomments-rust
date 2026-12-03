use base64::{prelude::BASE64_STANDARD, Engine};
use serde::{Deserialize, Serialize};

#[serde_with::skip_serializing_none]
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SecureSSOUserData {
    pub id: String,
    pub email: String,
    pub username: String,
    pub avatar: String,
    #[serde(alias = "opted_in_notifications")]
    pub opted_in_notifications: Option<bool>,
    #[serde(alias = "display_label")]
    pub display_label: Option<String>,
    #[serde(alias = "display_name")]
    pub display_name: Option<String>,
    #[serde(alias = "website_url")]
    pub website_url: Option<String>,
    #[serde(alias = "group_ids")]
    pub group_ids: Option<Vec<String>>,
    #[serde(alias = "is_admin")]
    pub is_admin: Option<bool>,
    #[serde(alias = "is_moderator")]
    pub is_moderator: Option<bool>,
    #[serde(alias = "is_profile_activity_private")]
    pub is_profile_activity_private: Option<bool>,
}

impl SecureSSOUserData {
    pub fn new(id: String, email: String, username: String, avatar: String) -> SecureSSOUserData {
        SecureSSOUserData {
            id,
            email,
            username,
            avatar,
            opted_in_notifications: None,
            display_label: None,
            display_name: None,
            website_url: None,
            group_ids: None,
            is_admin: None,
            is_moderator: None,
            is_profile_activity_private: None,
        }
    }

    pub fn as_json_base64(&self) -> String {

        let json = serde_json::to_string(self).unwrap();
        
        BASE64_STANDARD.encode(&json)
    }
}