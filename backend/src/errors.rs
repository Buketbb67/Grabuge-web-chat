use std::fmt;

#[derive(Debug)]
pub enum ServiceError {
    DatabaseError,
    InvalidChannelName,
    ChannelNotFound,
    UserNotFound,
    ServerNotFound,
    MessageNotFound,
    Unauthorized,
    AlreadyExists,
    InvalidServerName,
    InvalidPassword,
    PasswordTooShort,
    PasswordNeedsSpecialChar,
    HashError,
    AlreadyMember,
    NotMember,
    NotOwner,
    OwnerMustTransferOwnership,
    NotServerMember,
    InvalidRole,
    Forbidden,
    NotChannelMember,
    InvalidMessageContent,
    InvalidCredentials,
    JwtError,
    InvalidInviteCode, 
}

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ServiceError::DatabaseError => write!(f, "Database error"),
            ServiceError::InvalidChannelName => write!(f, "Invalid channel name"),
            ServiceError::ChannelNotFound => write!(f, "Channel not found"),
            ServiceError::UserNotFound => write!(f, "User not found"),
            ServiceError::ServerNotFound => write!(f, "Server not found"),
            ServiceError::MessageNotFound => write!(f, "Message not found"),
            ServiceError::Unauthorized => write!(f, "Unauthorized"),
            ServiceError::AlreadyExists => write!(f, "Already exists"),
            ServiceError::InvalidServerName => write!(f, "Invalid server name"),
            ServiceError::InvalidPassword => write!(f, "Invalid password"),
            ServiceError::PasswordTooShort => write!(f, "Password too short (min 12 chars)"),
            ServiceError::PasswordNeedsSpecialChar => write!(f, "Password needs special character"),
            ServiceError::HashError => write!(f, "Hash error"),
            ServiceError::AlreadyMember => write!(f, "Already member"),
            ServiceError::NotMember => write!(f, "Not a member"),
            ServiceError::NotOwner => write!(f, "Not owner"),
            ServiceError::OwnerMustTransferOwnership => write!(f, "Owner must transfer ownership"),
            ServiceError::NotServerMember => write!(f, "Not a server member"),
            ServiceError::InvalidRole => write!(f, "Invalid role"),
            ServiceError::Forbidden => write!(f, "Forbidden"),
            ServiceError::NotChannelMember => write!(f, "Not a channel member"),
            ServiceError::InvalidMessageContent => write!(f, "Invalid message content"),
            ServiceError::InvalidCredentials => write!(f, "Invalid email or password"),
            ServiceError::JwtError => write!(f, "Token generation error"),
            ServiceError::InvalidInviteCode => write!(f, "Invalid or expired invite code"),
        }
    }
}