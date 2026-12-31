//! The emails about removing a manager of a space, or giving them a lower role.

use laravel::lang;
use laravel::mail::Mailable;
use serde::{Deserialize, Serialize};

use crate::models::ManagerChange;

/// What became of a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    /// By the manager it is about.
    Accepted,
    /// By the manager it is about: a superadmin then decides.
    Refused,
    /// By a superadmin.
    Approved,
    /// By a superadmin.
    Rejected,
}

/// To the manager that the request is about.
#[derive(Mailable)]
#[mail(subject = Self::subject)]
pub struct ManagerAgreement {
    pub space: String,
    pub asker: String,
    pub change: ManagerChange,
    pub url: String,
}

impl ManagerAgreement {
    pub fn new(
        space: impl Into<String>,
        asker: impl Into<String>,
        change: ManagerChange,
        url: impl Into<String>,
    ) -> Self {
        Self {
            space: space.into(),
            asker: asker.into(),
            change,
            url: url.into(),
        }
    }

    fn subject(&self) -> String {
        lang::get!("“:space”: your agreement is needed", space = self.space)
    }
}

/// To the manager, or the visitor, who asked.
#[derive(Mailable)]
#[mail(subject = Self::subject)]
pub struct ManagerRequestAnswered {
    pub space: String,
    pub name: String,
    pub change: ManagerChange,
    pub answer: Answer,
}

impl ManagerRequestAnswered {
    pub fn new(space: impl Into<String>, name: impl Into<String>, change: ManagerChange, answer: Answer) -> Self {
        Self {
            space: space.into(),
            name: name.into(),
            change,
            answer,
        }
    }

    fn subject(&self) -> String {
        lang::get!("“:space”: an answer about :name", space = self.space, name = self.name)
    }
}

/// To the manager that the request was about, once it is accepted, or decided by a superadmin.
#[derive(Mailable)]
#[mail(subject = Self::subject)]
pub struct ManagerRequestDecided {
    pub space: String,
    pub asker: String,
    pub change: ManagerChange,
    pub answer: Answer,
}

impl ManagerRequestDecided {
    pub fn new(space: impl Into<String>, asker: impl Into<String>, change: ManagerChange, answer: Answer) -> Self {
        Self {
            space: space.into(),
            asker: asker.into(),
            change,
            answer,
        }
    }

    fn subject(&self) -> String {
        lang::get!("“:space”: the decision about you", space = self.space)
    }
}
