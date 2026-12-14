

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Login,
    Card,
    Note,
    TwoFa,
    Identity,
}

impl Default for Category {
    fn default() -> Self {
        Category::Login
    }
}

impl Category {
    pub fn as_str(&self) -> &'static str {
        match self {
            Category::Login => "login",
            Category::Card => "card",
            Category::Note => "note",
            Category::TwoFa => "2fa",
            Category::Identity => "identity",
        }
    }
    pub fn from_str(s: &str) -> Self {
        match s {
            "card" => Category::Card,
            "note" => Category::Note,
            "2fa" | "twofa" => Category::TwoFa,
            "identity" => Category::Identity,
            _ => Category::Login,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Domain {
    pub id: String,
    pub name: String,
    pub url: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CustomField {
    pub name: String,
    pub value: String,
    pub hidden: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub domain_id: Option<String>,
    pub title: String,
    pub category: Category,
    
    pub username: String,
    
    pub password: String,
    
    pub notes: String,
    
    pub totp_secret: String,
    
    pub custom_fields: String,
    pub favorite: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DecryptedEntry {
    pub id: String,
    pub domain_id: Option<String>,
    pub title: String,
    pub category: Category,
    pub username: String,
    pub password: String,
    pub notes: String,
    pub totp_secret: String,
    pub custom_fields: Vec<CustomField>,
    pub favorite: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct EntryInput {
    pub domain_id: Option<String>,
    pub title: String,
    pub category: Category,
    pub username: String,
    pub password: String,
    pub notes: String,
    pub totp_secret: String,
    pub custom_fields: Vec<CustomField>,
    pub favorite: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct DomainInput {
    pub name: String,
    pub url: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SortKey {
    Title,
    Domain,
    Category,
    CreatedAt,
    UpdatedAt,
    Favorite,
}

impl Default for SortKey {
    fn default() -> Self {
        SortKey::UpdatedAt
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SortDir {
    Asc,
    Desc,
}

impl Default for SortDir {
    fn default() -> Self {
        SortDir::Desc
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct VaultStats {
    pub total_entries: usize,
    pub total_domains: usize,
    pub by_category: std::collections::HashMap<String, usize>,
    pub favorites: usize,
    pub two_fa_count: usize,
    pub weak_passwords: usize,
}
