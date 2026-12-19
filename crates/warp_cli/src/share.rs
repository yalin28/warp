use std::fmt;
use std::str::FromStr;

use clap::ValueEnum;

/// An individual sharing request, identifying who to share with and their permission level.
#[derive(Debug, Clone)]
pub struct ShareRequest {
    pub subject: ShareSubject,
    pub access_level: ShareAccessLevel,
}

impl fmt::Display for ShareRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.subject {
            ShareSubject::Team => write!(f, "team:{}", self.access_level)?,
            ShareSubject::Public => write!(f, "public:{}", self.access_level)?,
            ShareSubject::User { email } => write!(f, "{email}:{}", self.access_level)?,
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
#[value(rename_all = "kebab-case")]
pub enum ShareAccessLevel {
    View,
    Edit,
}

impl fmt::Display for ShareAccessLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShareAccessLevel::View => write!(f, "view"),
            ShareAccessLevel::Edit => write!(f, "edit"),
        }
    }
}

#[derive(Debug, Clone)]
pub enum ShareSubject {
    /// Share with everyone on the caller's current team.
    Team,
    /// Share with anyone who has the link.
    Public,
    /// Share with an individual user by email.
    User { email: String },
}

impl FromStr for ShareSubject {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "team" => Ok(ShareSubject::Team),
            "public" => Ok(ShareSubject::Public),
            email if email.contains('@') => Ok(ShareSubject::User {
                email: email.to_string(),
            }),
            other => Err(format!(
                "Cannot share with '{other}'. Expected 'team', 'public', or an email address"
            )),
        }
    }
}
