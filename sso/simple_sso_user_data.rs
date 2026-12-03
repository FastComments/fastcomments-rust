use serde::{Deserialize, Serialize};

#[serde_with::skip_serializing_none]
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SimpleSSOUserData {
    /// If you don't set id, it defaults to their email.
    pub id: Option<String>,
    /// Their locale, for email notifications etc, in the format "en_us".
    pub locale: Option<String>,
    /// Set a non-unique name (since username must be unique within your tenant).
    #[serde(alias = "display_name")]
    pub display_name: Option<String>,
    /// Show a nice label with their comments, like "VIP User".
    #[serde(alias = "display_label")]
    pub display_label: Option<String>,
    /// Defaults to true when null.
    #[serde(alias = "is_profile_activity_private")]
    pub is_profile_activity_private: Option<bool>,
    /// This must be unique when paired with an email.
    pub username: String,
    /// The user's email.
    pub email: String,
    /// The user's avatar.
    pub avatar: String,
    /// The user's website, blog, or personal account page to show with their comments.
    #[serde(alias = "website_url")]
    pub website_url: Option<String>,
}

impl SimpleSSOUserData {
    pub fn new(
        username: String,
        email: String,
        avatar: String,
    ) -> SimpleSSOUserData {
        SimpleSSOUserData {
            username,
            email,
            avatar,
            ..Default::default()
        }
    }
}