use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use anyhow::Result;
use chrono::{DateTime, Utc, Duration};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthManager {
    pub current_user: Option<User>,
    pub users: HashMap<String, User>,
    pub sessions: HashMap<String, Session>,
    pub auth_config: AuthConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    pub display_name: String,
    pub password_hash: String,
    pub profile: UserProfile,
    pub permissions: Vec<Permission>,
    pub created_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
    pub is_active: bool,
    pub settings: UserSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserProfile {
    pub first_name: String,
    pub last_name: String,
    pub avatar_url: Option<String>,
    pub department: Option<String>,
    pub job_title: Option<String>,
    pub phone: Option<String>,
    pub language: String,
    pub timezone: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserSettings {
    pub theme: Theme,
    pub notifications_enabled: bool,
    pub auto_save_interval: u32,
    pub default_save_format: String,
    pub privacy_settings: PrivacySettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
    Auto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrivacySettings {
    pub share_usage_data: bool,
    pub allow_third_party_integrations: bool,
    pub profile_visibility: ProfileVisibility,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ProfileVisibility {
    Public,
    Internal,
    Private,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Permission {
    pub id: String,
    pub name: String,
    pub description: String,
    pub resource: String,
    pub action: Action,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Action {
    Read,
    Write,
    Delete,
    Execute,
    Admin,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub ip_address: String,
    pub user_agent: String,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub session_timeout: Duration,
    pub max_login_attempts: u32,
    pub password_requirements: PasswordRequirements,
    pub two_factor_required: bool,
    pub single_sign_on_enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordRequirements {
    pub min_length: u32,
    pub require_uppercase: bool,
    pub require_lowercase: bool,
    pub require_numbers: bool,
    pub require_special_chars: bool,
    pub history_size: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginCredentials {
    pub username: String,
    pub password: String,
    pub remember_me: bool,
    pub two_factor_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResult {
    pub success: bool,
    pub session_id: Option<String>,
    pub user: Option<User>,
    pub error_message: Option<String>,
    pub requires_two_factor: bool,
}

impl AuthManager {
    pub fn new() -> Self {
        let mut auth_manager = Self {
            current_user: None,
            users: HashMap::new(),
            sessions: HashMap::new(),
            auth_config: AuthConfig::default(),
        };

        auth_manager.create_default_admin_user();
        auth_manager
    }

    fn create_default_admin_user(&mut self) {
        let admin_user = User {
            id: Uuid::new_v4().to_string(),
            username: "admin".to_string(),
            email: "admin@bing365.local".to_string(),
            display_name: "Administrator".to_string(),
            password_hash: self.hash_password("admin123"),
            profile: UserProfile {
                first_name: "System".to_string(),
                last_name: "Administrator".to_string(),
                avatar_url: None,
                department: Some("IT".to_string()),
                job_title: Some("System Administrator".to_string()),
                phone: None,
                language: "en-US".to_string(),
                timezone: "UTC".to_string(),
            },
            permissions: vec![
                Permission {
                    id: Uuid::new_v4().to_string(),
                    name: "Full Admin".to_string(),
                    description: "Complete system administration rights".to_string(),
                    resource: "*".to_string(),
                    action: Action::Admin,
                }
            ],
            created_at: Utc::now(),
            last_login: None,
            is_active: true,
            settings: UserSettings::default(),
        };

        self.users.insert(admin_user.username.clone(), admin_user);
    }

    pub fn login(&mut self, credentials: LoginCredentials) -> Result<LoginResult> {
        let username = credentials.username.clone();
        
        if let Some(user) = self.users.get(&username).cloned() {
            if !user.is_active {
                return Ok(LoginResult {
                    success: false,
                    session_id: None,
                    user: None,
                    error_message: Some("Account is disabled".to_string()),
                    requires_two_factor: false,
                });
            }

            if self.verify_password(&credentials.password, &user.password_hash) {
                if self.auth_config.two_factor_required && credentials.two_factor_code.is_none() {
                    return Ok(LoginResult {
                        success: false,
                        session_id: None,
                        user: None,
                        error_message: None,
                        requires_two_factor: true,
                    });
                }

                let session = self.create_session(&user.id, "127.0.0.1", "Bing365 Desktop")?;
                self.current_user = Some(user.clone());
                
                let mut updated_user = user.clone();
                updated_user.last_login = Some(Utc::now());
                self.users.insert(username, updated_user.clone());

                return Ok(LoginResult {
                    success: true,
                    session_id: Some(session.id),
                    user: Some(updated_user),
                    error_message: None,
                    requires_two_factor: false,
                });
            }
        }

        Ok(LoginResult {
            success: false,
            session_id: None,
            user: None,
            error_message: Some("Invalid username or password".to_string()),
            requires_two_factor: false,
        })
    }

    pub fn logout(&mut self, session_id: &str) -> Result<()> {
        if let Some(session) = self.sessions.get_mut(session_id) {
            session.is_active = false;
        }
        self.current_user = None;
        Ok(())
    }

    pub fn create_user(&mut self, user_data: CreateUserRequest) -> Result<String> {
        if self.users.contains_key(&user_data.username) {
            return Err(anyhow::anyhow!("Username already exists"));
        }

        if !self.validate_password(&user_data.password) {
            return Err(anyhow::anyhow!("Password does not meet requirements"));
        }

        let user_id = Uuid::new_v4().to_string();
        let user = User {
            id: user_id.clone(),
            username: user_data.username.clone(),
            email: user_data.email,
            display_name: user_data.display_name,
            password_hash: self.hash_password(&user_data.password),
            profile: user_data.profile,
            permissions: user_data.permissions.unwrap_or_default(),
            created_at: Utc::now(),
            last_login: None,
            is_active: true,
            settings: UserSettings::default(),
        };

        self.users.insert(user_data.username, user);
        Ok(user_id)
    }

    pub fn update_user(&mut self, username: &str, updates: UserUpdateRequest) -> Result<()> {
        if let Some(user) = self.users.get_mut(username) {
            if let Some(email) = updates.email {
                user.email = email;
            }
            if let Some(display_name) = updates.display_name {
                user.display_name = display_name;
            }
            if let Some(profile) = updates.profile {
                user.profile = profile;
            }
            if let Some(settings) = updates.settings {
                user.settings = settings;
            }
            if let Some(is_active) = updates.is_active {
                user.is_active = is_active;
            }
        }
        Ok(())
    }

    pub fn change_password(&mut self, username: &str, old_password: &str, new_password: &str) -> Result<()> {
        let old_hash = self.users.get(username).map(|u| u.password_hash.clone());
        
        if let Some(old_hash) = old_hash {
            if !self.verify_password(old_password, &old_hash) {
                return Err(anyhow::anyhow!("Current password is incorrect"));
            }

            if !self.validate_password(new_password) {
                return Err(anyhow::anyhow!("New password does not meet requirements"));
            }

            let new_hash = self.hash_password(new_password);
            if let Some(user) = self.users.get_mut(username) {
                user.password_hash = new_hash;
            }
        }
        Ok(())
    }

    pub fn validate_session(&self, session_id: &str) -> bool {
        if let Some(session) = self.sessions.get(session_id) {
            session.is_active && session.expires_at > Utc::now()
        } else {
            false
        }
    }

    pub fn get_user_permissions(&self, username: &str) -> Vec<Permission> {
        if let Some(user) = self.users.get(username) {
            user.permissions.clone()
        } else {
            Vec::new()
        }
    }

    pub fn has_permission(&self, username: &str, resource: &str, action: Action) -> bool {
        if let Some(user) = self.users.get(username) {
            for permission in &user.permissions {
                if (permission.resource == "*" || permission.resource == resource) &&
                   (permission.action == Action::Admin || permission.action == action) {
                    return true;
                }
            }
        }
        false
    }

    fn create_session(&mut self, user_id: &str, ip_address: &str, user_agent: &str) -> Result<Session> {
        let session_id = Uuid::new_v4().to_string();
        let session = Session {
            id: session_id.clone(),
            user_id: user_id.to_string(),
            created_at: Utc::now(),
            expires_at: Utc::now() + self.auth_config.session_timeout,
            ip_address: ip_address.to_string(),
            user_agent: user_agent.to_string(),
            is_active: true,
        };

        self.sessions.insert(session_id, session.clone());
        Ok(session)
    }

    fn hash_password(&self, password: &str) -> String {
        format!("hashed_{}", password)
    }

    fn verify_password(&self, password: &str, hash: &str) -> bool {
        hash == &format!("hashed_{}", password)
    }

    fn validate_password(&self, password: &str) -> bool {
        let requirements = &self.auth_config.password_requirements;
        
        if password.len() < requirements.min_length as usize {
            return false;
        }

        if requirements.require_uppercase && !password.chars().any(|c| c.is_uppercase()) {
            return false;
        }

        if requirements.require_lowercase && !password.chars().any(|c| c.is_lowercase()) {
            return false;
        }

        if requirements.require_numbers && !password.chars().any(|c| c.is_numeric()) {
            return false;
        }

        if requirements.require_special_chars && !password.chars().any(|c| !c.is_alphanumeric()) {
            return false;
        }

        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub display_name: String,
    pub profile: UserProfile,
    pub permissions: Option<Vec<Permission>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserUpdateRequest {
    pub email: Option<String>,
    pub display_name: Option<String>,
    pub profile: Option<UserProfile>,
    pub settings: Option<UserSettings>,
    pub is_active: Option<bool>,
}

impl Default for AuthConfig {
    fn default() -> Self {
        Self {
            session_timeout: Duration::hours(8),
            max_login_attempts: 5,
            password_requirements: PasswordRequirements {
                min_length: 8,
                require_uppercase: true,
                require_lowercase: true,
                require_numbers: true,
                require_special_chars: false,
                history_size: 5,
            },
            two_factor_required: false,
            single_sign_on_enabled: false,
        }
    }
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            theme: Theme::Light,
            notifications_enabled: true,
            auto_save_interval: 300,
            default_save_format: "docx".to_string(),
            privacy_settings: PrivacySettings {
                share_usage_data: false,
                allow_third_party_integrations: true,
                profile_visibility: ProfileVisibility::Internal,
            },
        }
    }
}

impl PartialEq for Action {
    fn eq(&self, other: &Self) -> bool {
        matches!(
            (self, other),
            (Action::Read, Action::Read) |
            (Action::Write, Action::Write) |
            (Action::Delete, Action::Delete) |
            (Action::Execute, Action::Execute) |
            (Action::Admin, Action::Admin)
        )
    }
}